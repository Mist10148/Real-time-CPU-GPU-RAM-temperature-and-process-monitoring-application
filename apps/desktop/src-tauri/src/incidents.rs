use sentinel_core::{
    Snapshot,
    pressure::{Incident, Rule},
};
use std::{collections::VecDeque, time::Instant};

pub struct Incidents {
    start: Instant,
    rules: [Rule; 2],
    past: VecDeque<Incident>,
}

impl Default for Incidents {
    fn default() -> Self {
        Self {
            start: Instant::now(),
            rules: [Rule::cpu(), Rule::memory()],
            past: VecDeque::new(),
        }
    }
}

impl Incidents {
    pub fn interrupt(&mut self) {
        for rule in &mut self.rules {
            if let Some(event) = rule.interrupt() {
                self.past.push_front(event);
            }
        }
        self.past.truncate(100);
    }

    pub fn observe(&mut self, sample: &Snapshot) {
        if sample.gap_before {
            self.interrupt();
        }
        let elapsed = self.start.elapsed();
        for (rule, value) in self
            .rules
            .iter_mut()
            .zip([sample.cpu.value, sample.memory.value])
        {
            if let Some(event) = rule.observe(elapsed, &sample.observed_at, value) {
                self.past.push_front(event);
            }
        }
        self.past.truncate(100);
    }

    pub fn list(&self) -> Vec<Incident> {
        let mut entries: Vec<_> = self
            .rules
            .iter()
            .filter_map(Rule::current)
            .chain(&self.past)
            .cloned()
            .collect();
        entries.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        entries
    }
}
