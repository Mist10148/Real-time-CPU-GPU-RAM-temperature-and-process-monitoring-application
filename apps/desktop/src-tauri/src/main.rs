#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod incidents;
use incidents::Incidents;
use sentinel_core::{Snapshot, pressure::Incident};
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
            self.latest = Some(Arc::new(sample));
            if let Some(processes) = self.processes.as_mut() {
                let result = processes.sample();
                self.process_error = result.is_err();
                self.rows = result.ok().map(Arc::new);
            }
        }
    }
}

type Shared = Arc<Mutex<Monitor>>;

#[derive(Serialize)]
struct Frame {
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
    if !include_processes {
        monitor.processes = None;
        monitor.rows = None;
        monitor.process_error = false;
    } else if monitor.sampler.is_some() {
        monitor
            .processes
            .get_or_insert_with(ProcessSampler::default);
    }
    Ok(Frame {
        incidents: monitor.incidents.list(),
        rows: monitor.rows.clone(),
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
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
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
