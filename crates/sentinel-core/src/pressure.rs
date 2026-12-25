//! Continuous pressure rules. Wall time is for display only.
use serde::Serialize;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Active,
    Recovering,
    Interrupted,
    Resolved,
}

#[derive(Clone, Debug, Serialize)]
pub struct Incident {
    pub resource: &'static str,
    pub state: State,
    pub started_at: String,
    pub last_at: String,
    pub peak_at: String,
    pub peak: f64,
    pub duration_seconds: f64,
}

struct Run {
    start: Duration,
    recovery: Option<Duration>,
    triggered: bool,
    evidence: Incident,
}

pub struct Rule {
    resource: &'static str,
    trigger_seconds: u64,
    recover_below: f64,
    recovery_seconds: u64,
    run: Option<Run>,
}

impl Rule {
    pub fn cpu() -> Self {
        Self {
            resource: "CPU",
            trigger_seconds: 15,
            recover_below: 80.0,
            recovery_seconds: 10,
            run: None,
        }
    }

    pub fn memory() -> Self {
        Self {
            resource: "Memory",
            trigger_seconds: 30,
            recover_below: 85.0,
            recovery_seconds: 15,
            run: None,
        }
    }

    pub fn current(&self) -> Option<&Incident> {
        self.run
            .as_ref()
            .filter(|r| r.triggered)
            .map(|r| &r.evidence)
    }

    pub fn interrupt(&mut self) -> Option<Incident> {
        let mut run = self.run.take().filter(|r| r.triggered)?;
        run.evidence.state = State::Interrupted;
        Some(run.evidence)
    }

    /// Caller interrupts first on missed observations and session changes.
    pub fn observe(&mut self, now: Duration, utc: &str, value: Option<f64>) -> Option<Incident> {
        let Some(value) = value else {
            return self.interrupt();
        };
        if value < 90.0 && self.current().is_none() {
            self.run = None;
            return None;
        }
        let run = self.run.get_or_insert_with(|| Run {
            start: now,
            recovery: None,
            triggered: false,
            evidence: Incident {
                resource: self.resource,
                state: State::Active,
                started_at: utc.into(),
                last_at: utc.into(),
                peak_at: utc.into(),
                peak: value,
                duration_seconds: 0.0,
            },
        });
        let elapsed = now.saturating_sub(run.start);
        let info = &mut run.evidence;
        info.last_at = utc.into();
        info.duration_seconds = elapsed.as_secs_f64();
        if value > info.peak {
            info.peak = value;
            info.peak_at = utc.into();
        }
        if elapsed.as_secs() < self.trigger_seconds {
            return None;
        }
        run.triggered = true;
        if value < self.recover_below {
            info.state = State::Recovering;
            let start = run.recovery.get_or_insert(now);
            if now.saturating_sub(*start).as_secs() >= self.recovery_seconds {
                info.state = State::Resolved;
                return self.run.take().map(|r| r.evidence);
            }
        } else {
            info.state = State::Active;
            run.recovery = None;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tick(rule: &mut Rule, seconds: u64, value: f64) -> Option<Incident> {
        rule.observe(
            Duration::from_secs(seconds),
            &seconds.to_string(),
            Some(value),
        )
    }

    #[test]
    fn cpu_keeps_pending_peak_and_confirms_recovery_at_26() {
        let mut rule = Rule::cpu();
        for t in 0..15 {
            tick(&mut rule, t, if t == 3 { 98.0 } else { 90.0 });
        }
        assert!(rule.current().is_none());
        tick(&mut rule, 15, 90.0);
        assert_eq!(rule.current().unwrap().peak_at, "3");
        for t in 16..26 {
            assert!(tick(&mut rule, t, 79.0).is_none());
        }
        let resolved = tick(&mut rule, 26, 79.0).unwrap();
        assert_eq!(resolved.state, State::Resolved);
        assert_eq!(resolved.duration_seconds, 26.0);
        assert!(rule.current().is_none());
    }

    #[test]
    fn gaps_break_pending_and_end_active_at_last_observation() {
        let mut rule = Rule::cpu();
        for t in 0..15 {
            tick(&mut rule, t, 95.0);
        }
        rule.observe(Duration::from_secs(15), "15", None);
        for t in 16..31 {
            tick(&mut rule, t, 95.0);
        }
        assert!(rule.current().is_none());
        tick(&mut rule, 31, 95.0);
        let event = rule.interrupt().unwrap();
        assert_eq!(event.state, State::Interrupted);
        assert_eq!(event.last_at, "31");
    }

    #[test]
    fn memory_requires_strict_recovery() {
        let mut rule = Rule::memory();
        for t in 0..=30 {
            tick(&mut rule, t, 90.0);
        }
        for t in 31..=50 {
            tick(&mut rule, t, 85.0);
        }
        assert_eq!(rule.current().unwrap().state, State::Active);
        for t in 51..66 {
            assert!(tick(&mut rule, t, 84.0).is_none());
        }
        assert_eq!(tick(&mut rule, 66, 84.0).unwrap().state, State::Resolved);
    }
}
