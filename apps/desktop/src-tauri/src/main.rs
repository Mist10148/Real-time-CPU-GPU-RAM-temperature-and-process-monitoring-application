#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod incidents;
mod recording;
use incidents::Incidents;
use recording::{Action, Control, Job, Recorder, RecordingState};
use sentinel_core::{Snapshot, pressure::Incident};
use sentinel_store::{History, Options};
use sentinel_windows::{
    Sampler,
    processes::{Process, ProcessSampler},
};
use serde::Serialize;
use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tauri::Manager;

#[derive(Default)]
struct Monitor {
    recorder: Recorder,
    viewing_processes: bool,
    sampler: Option<Sampler>,
    incidents: Incidents,
    processes: Option<ProcessSampler>,
    rows: Option<Arc<Vec<Process>>>,
    process_error: bool,
    latest: Option<Arc<Snapshot>>,
}

impl Monitor {
    fn set_paused(&mut self, paused: bool) {
        if paused {
            self.incidents.interrupt();
            self.recorder.pause();
            self.sampler = None;
            self.processes = None;
        } else if self.sampler.is_none() {
            self.sampler = Some(Sampler::default());
            self.latest = None;
            self.rows = None;
            self.process_error = false;
        }
    }

    fn tick(&mut self) {
        if let Some(sampler) = &mut self.sampler {
            let sample = sampler.sample();
            self.incidents.observe(&sample);
            if self.recorder.enabled() || self.viewing_processes {
                self.processes.get_or_insert_with(ProcessSampler::default);
            } else {
                self.rows = None;
                self.processes = None;
            }
            if let Some(processes) = self.processes.as_mut() {
                let result = processes.sample();
                self.process_error = result.is_err();
                self.rows = result.ok().map(Arc::new);
            }
            self.recorder.capture(
                &sample,
                self.rows.as_deref().map(Vec::as_slice),
                &self.incidents,
            );
            self.latest = Some(Arc::new(sample));
        }
    }
}

type Shared = Arc<Mutex<Monitor>>;

#[derive(Serialize)]
struct Frame {
    recording: RecordingState,
    paused: bool,
    incidents: Vec<Incident>,
    rows: Option<Arc<Vec<Process>>>,
    process_error: bool,
    latest: Option<Arc<Snapshot>>,
}

#[tauri::command]
async fn get_snapshot(
    state: tauri::State<'_, Shared>,
    include_processes: bool,
) -> Result<Frame, ()> {
    let mut monitor = state.lock().map_err(|_| ())?;
    monitor.viewing_processes = include_processes;
    Ok(Frame {
        incidents: monitor.incidents.list(),
        recording: monitor.recorder.state.clone(),
        rows: if include_processes {
            monitor.rows.clone()
        } else {
            None
        },
        process_error: monitor.process_error,
        paused: monitor.sampler.is_none(),
        latest: monitor.latest.clone(),
    })
}

#[tauri::command]
async fn set_paused(state: tauri::State<'_, Shared>, paused: bool) -> Result<(), ()> {
    state.lock().map_err(|_| ())?.set_paused(paused);
    Ok(())
}

#[tauri::command]
async fn change_history(
    control: tauri::State<'_, Control>,
    options: Options,
    action: Action,
) -> Result<(), ()> {
    if ![128, 256, 512].contains(&options.budget)
        || (options.names && !options.recording)
        || (matches!(action, Action::Clear) && options.recording)
        || (matches!(action, Action::Forget) && options.names)
    {
        return Err(());
    }
    let (tx, rx) = std::sync::mpsc::channel();
    control
        .send(Job::Change(options, action, tx))
        .map_err(|_| ())?;
    match tauri::async_runtime::spawn_blocking(move || rx.recv()).await {
        Ok(Ok(true)) => Ok(()),
        _ => Err(()),
    }
}

#[tauri::command]
async fn query_history(
    state: tauri::State<'_, Shared>,
    from: i64,
    to: i64,
    revision: u64,
) -> Result<Option<History>, ()> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let path = sentinel_store::history_path().ok_or(())?;
        if !path.try_exists().map_err(|_| ())? {
            return Ok(None);
        }
        let data = sentinel_store::query(&path, from, to, true).map_err(|_| ())?;
        let monitor = shared.lock().map_err(|_| ())?;
        let current = &monitor.recorder.state;
        if !current.ready || revision != current.revision {
            return Err(());
        }
        Ok(Some(data))
    })
    .await
    .map_err(|_| ())?
}

fn main() {
    let state = Shared::default();
    state.lock().unwrap().set_paused(false);
    let (control, rx) = std::sync::mpsc::channel::<Job>();
    let worker = state.clone();
    let writer = state.clone();
    let setup = move || {
        thread::spawn(move || recording::start(writer, rx));
        thread::spawn(move || {
            let mut deadline = Instant::now();
            while let Ok(mut monitor) = worker.lock() {
                monitor.tick();
                drop(monitor);
                deadline += Duration::from_secs(1);
                if deadline <= Instant::now() {
                    deadline = Instant::now() + Duration::from_secs(1);
                }
                thread::sleep(deadline.saturating_duration_since(Instant::now()));
            }
        });
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .setup(move |_| {
            setup();
            Ok(())
        })
        .manage(state)
        .manage(control.clone())
        .on_window_event(move |window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && control
                    .send(Job::Close(window.app_handle().clone()))
                    .is_ok()
            {
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            set_paused,
            change_history,
            query_history
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Sentinel");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_stops_sampling_and_resume_restarts_baseline() {
        let mut monitor = Monitor::default();
        monitor.set_paused(false);
        monitor.tick();
        let first = monitor.latest.clone().unwrap();
        monitor.set_paused(true);
        monitor.tick();
        assert!(Arc::ptr_eq(&first, monitor.latest.as_ref().unwrap()));
        monitor.set_paused(false);
        monitor.tick();
        let next = monitor.latest.unwrap();
        assert_ne!(next.session, first.session);
        assert_eq!(next.sequence, 1);
        assert_eq!(next.cpu.value, None);
    }
}
