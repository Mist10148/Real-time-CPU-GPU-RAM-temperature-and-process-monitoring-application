//! Emit one warmup and sixty observations for the Windows reference check.
use sentinel_windows::Sampler;
use std::{
    thread,
    time::{Duration, Instant},
};

fn main() {
    let mut sampler = Sampler::default();
    let start = Instant::now();
    for i in 0..=60 {
        thread::sleep(Duration::from_secs(i).saturating_sub(start.elapsed()));
        println!("{}", serde_json::json!(sampler.sample()));
    }
}
