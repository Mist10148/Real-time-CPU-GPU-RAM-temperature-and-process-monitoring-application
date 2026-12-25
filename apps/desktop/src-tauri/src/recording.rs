//! Sampling never waits on SQLite. Only the writer thread opens for write.
use crate::{Shared, incidents::Incidents};
use sentinel_core::{Quality, Reading, Snapshot, pressure::State};
use sentinel_store::{
    Aliases, Bucket, Candidate, Event, Options, Status, Writer, history_path, now_ms,
};
use sentinel_windows::processes::Process;
use serde::Serialize;
use std::{collections::VecDeque, sync::mpsc, time::Duration};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[derive(Default, Clone, Serialize)]
pub struct RecordingState {
    pub ready: bool,
    pub configured: bool,
    pub failed: bool,
    pub revision: u64,
    pub status: Status,
}

#[derive(Default)]
pub struct Recorder {
    pub state: RecordingState,
    aliases: Aliases,
    pending: VecDeque<(Bucket, Vec<Event>)>,
    gap: Option<String>,
    since: Option<i64>,
    dropped: usize,
}

fn at(text: &str) -> i64 {
    let parsed = OffsetDateTime::parse(text, &Rfc3339).expect("sampler emits UTC");
    (parsed.unix_timestamp_nanos() / 1_000_000) as i64
}
fn metric(r: &Reading<f64>) -> (Option<f64>, String) {
    let quality = match r.quality {
        Quality::Ok => "ok",
        Quality::WarmingUp => "warming_up",
        Quality::Unsupported => "unsupported",
        Quality::Denied => "denied",
        Quality::Stale => "stale",
        Quality::Error => "error",
    };
    (r.value, quality.into())
}

impl Recorder {
    pub fn enabled(&self) -> bool {
        self.state.status.options.recording && !self.state.failed && self.state.ready
    }

    pub fn pause(&mut self) {
        self.gap = Some("pause".into());
        self.aliases = Aliases::default();
    }

    pub fn capture(&mut self, s: &Snapshot, processes: Option<&[Process]>, incidents: &Incidents) {
        if !self.enabled() {
            return;
        }
        let timestamp = at(&s.observed_at);
        let since = *self.since.get_or_insert(timestamp);
        let events = incidents
            .list()
            .into_iter()
            .filter(|e| at(&e.started_at) >= since && at(&e.last_at) == timestamp)
            .map(|e| Event {
                resource: e.resource.into(),
                start_ms: at(&e.started_at),
                end_ms: at(&e.last_at),
                state: match e.state {
                    State::Active => "active",
                    State::Recovering => "recovering",
                    State::Resolved => "resolved",
                    State::Interrupted => "interrupted",
                }
                .into(),
            })
            .collect();
        let ranked = self.aliases.rank(
            processes.unwrap_or_default().iter().filter_map(|row| {
                Some(Candidate {
                    instance: row.instance.as_deref()?,
                    name: &row.name,
                    cpu: row.cpu.value,
                    bytes: row.working_set.value,
                })
            }),
            self.state.status.options.names,
        );
        let io = &s.activity;
        let values = [
            &s.cpu,
            &s.memory,
            &io.disk_read,
            &io.disk_write,
            &io.received,
            &io.sent,
        ]
        .map(metric);
        let mut bucket = Bucket::sample(timestamp, values, ranked);
        bucket.gap = if s.gap_before {
            Some("sampling interrupted".into())
        } else {
            self.gap.take()
        };
        self.push(bucket, events);
    }

    fn push(&mut self, bucket: Bucket, events: Vec<Event>) {
        while self.pending.len() >= 30
            || self
                .pending
                .front()
                .is_some_and(|(b, _)| bucket.start_ms - b.start_ms >= 30000)
        {
            self.pending.pop_front();
            self.dropped += 1;
        }
        self.pending.push_back((bucket, events));
        if self.dropped > 0 {
            self.pending.front_mut().unwrap().0.gap =
                Some(format!("writer backlog ({} dropped)", self.dropped));
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Save,
    Forget,
    Clear,
}

pub enum Job {
    Change(Options, Action, mpsc::Sender<bool>),
    Close(tauri::AppHandle),
}

pub type Control = mpsc::Sender<Job>;

fn flush(db: &mut Writer, shared: &Shared) -> sentinel_store::Result<()> {
    let (pending, paused) = {
        let mut monitor = shared.lock().unwrap();
        monitor.recorder.dropped = 0;
        (
            std::mem::take(&mut monitor.recorder.pending),
            monitor.sampler.is_none(),
        )
    };
    if pending.is_empty() {
        return Ok(());
    }
    let mut samples = Vec::new();
    let mut events = Vec::new();
    for (sample, changes) in pending {
        if sample.gap.is_some() {
            if !samples.is_empty() {
                db.append(&samples, &events)?;
                samples.clear();
                events.clear();
            }
            db.interrupt()?;
        }
        samples.push(sample);
        events.extend(changes);
    }
    db.append(&samples, &events)?;
    if paused {
        db.interrupt()?;
    }
    let status = db.status()?;
    shared.lock().unwrap().recorder.state.status = status;
    Ok(())
}

fn change(
    db: &mut Writer,
    shared: &Shared,
    opts: Options,
    action: Action,
) -> sentinel_store::Result<()> {
    // A configuration change is a barrier in the sole writer's command stream.
    // Stop producing work before draining, then replace the entire identity map.
    {
        let mut monitor = shared.lock().unwrap();
        monitor.recorder.state.ready = false;
        monitor.recorder.state.revision += 1;
    }
    let clear = matches!(action, Action::Clear);
    if !clear {
        flush(db, shared)?;
    }
    db.interrupt()?;
    db.configure(opts, matches!(action, Action::Forget), clear)?;
    let status = db.status()?;
    let mut monitor = shared.lock().unwrap();
    let revision = monitor.recorder.state.revision;
    monitor.recorder = Recorder {
        state: RecordingState {
            ready: true,
            configured: true,
            failed: false,
            status,
            revision,
        },
        gap: Some("recording changed".into()),
        ..Default::default()
    };
    monitor.incidents = Incidents::default();
    monitor.processes = None;
    monitor.rows = None;
    if monitor.sampler.is_some() {
        monitor.sampler = Some(Default::default());
    }
    Ok(())
}

fn fail(shared: &Shared) {
    let mut monitor = shared.lock().unwrap();
    let revision = monitor.recorder.state.revision + 1;
    monitor.recorder = Recorder {
        state: RecordingState {
            ready: true,
            failed: true,
            revision,
            ..Default::default()
        },
        ..Default::default()
    };
}

/// Initialize only after single-instance negotiation succeeds.
pub fn start(shared: Shared, rx: mpsc::Receiver<Job>) {
    let mut db = None;
    let path = history_path();
    let open = || Writer::open(path.as_deref().ok_or("No profile")?);
    let init = || -> sentinel_store::Result<_> {
        if !path.as_deref().ok_or("No profile")?.try_exists()? {
            return Ok(None);
        }
        let mut writer = open()?;
        writer.maintain(now_ms())?;
        let status = writer.status()?;
        Ok(Some((writer, status)))
    };
    match init() {
        Ok(initial) => {
            let mut monitor = shared.lock().unwrap();
            let state = &mut monitor.recorder.state;
            if let Some((writer, status)) = initial {
                db = Some(writer);
                state.configured = true;
                state.status = status;
            }
            state.ready = true;
            monitor.recorder.gap = Some("recorder offline".into());
        }
        Err(_) => fail(&shared),
    }
    let mut maintenance = std::time::Instant::now();
    loop {
        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Job::Change(opts, action, reply)) => {
                let result = (|| {
                    if db.is_none() {
                        db = Some(open()?);
                    }
                    change(db.as_mut().unwrap(), &shared, opts, action)
                })();
                if result.is_err() {
                    fail(&shared);
                }
                let _ = reply.send(result.is_ok());
            }
            Ok(Job::Close(app)) => {
                shared.lock().unwrap().set_paused(true);
                if let Some(db) = db.as_mut()
                    && flush(db, &shared).and_then(|_| db.interrupt()).is_err()
                {
                    fail(&shared);
                    continue;
                }
                app.exit(0);
                break;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Some(db) = db.as_mut() {
                    let result = flush(db, &shared).and_then(|_| {
                        if maintenance.elapsed().as_secs() >= 60 {
                            db.maintain(now_ms())?;
                            maintenance = std::time::Instant::now();
                        }
                        Ok(())
                    });
                    if result.is_err() {
                        fail(&shared);
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oldest_samples_are_dropped_with_a_gap() {
        let mut r = Recorder::default();
        for i in 0..45 {
            r.push(
                Bucket::sample(i * 1000, Default::default(), Default::default()),
                vec![],
            );
        }
        assert_eq!(r.pending.len(), 30);
        assert_eq!(r.pending[0].0.start_ms, 15000);
        assert_eq!(
            r.pending[0].0.gap.as_deref(),
            Some("writer backlog (15 dropped)")
        );
    }
}
