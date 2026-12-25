#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use sentinel_core::Snapshot;
use sentinel_windows::Sampler;
use serde::Serialize;
use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
struct Monitor {
    sampler: Option<Sampler>,
    latest: Option<Arc<Snapshot>>,
}

impl Monitor {
    fn set_paused(&mut self, paused: bool) {
        if paused {
            self.sampler = None;
        } else if self.sampler.is_none() {
            self.sampler = Some(Sampler::default());
            self.latest = None;
        }
    }

    fn tick(&mut self) {
        if let Some(sampler) = &mut self.sampler {
            self.latest = Some(Arc::new(sampler.sample()));
        }
    }
}

type Shared = Arc<Mutex<Monitor>>;

#[derive(Serialize)]
struct Frame {
    paused: bool,
    latest: Option<Arc<Snapshot>>,
}

#[tauri::command]
fn get_snapshot(state: tauri::State<'_, Shared>) -> Result<Frame, ()> {
    let monitor = state.lock().map_err(|_| ())?;
    Ok(Frame {
        paused: monitor.sampler.is_none(),
        latest: monitor.latest.clone(),
    })
}

#[tauri::command]
fn set_paused(state: tauri::State<'_, Shared>, paused: bool) -> Result<(), ()> {
    state.lock().map_err(|_| ())?.set_paused(paused);
    Ok(())
}

fn main() {
    let state = Shared::default();
    state.lock().unwrap().set_paused(false);
    let worker = state.clone();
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
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![get_snapshot, set_paused])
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
