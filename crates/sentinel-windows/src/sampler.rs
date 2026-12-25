use super::CpuSampler;
use sentinel_core::{Quality, Reading, Snapshot, physical_memory};
use std::time::{Duration, Instant};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

fn memory() -> Result<MEMORYSTATUSEX, Quality> {
    let mut state = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: Size matches the initialized writable structure.
    if unsafe { GlobalMemoryStatusEx(&mut state) } == 0 {
        return Err(Quality::Error);
    }
    Ok(state)
}

pub struct Sampler {
    session: String,
    sequence: u64,
    cpu: CpuSampler,
    io: super::io::IoSampler,
    last: Option<(Instant, OffsetDateTime)>,
}

impl Default for Sampler {
    fn default() -> Self {
        Self {
            session: uuid::Uuid::new_v4().to_string(),
            sequence: 0,
            cpu: CpuSampler::default(),
            io: super::io::IoSampler::default(),
            last: None,
        }
    }
}

fn interrupted(previous: (Instant, OffsetDateTime), now: (Instant, OffsetDateTime)) -> bool {
    now.1 < previous.1
        || now.0.duration_since(previous.0) > Duration::from_secs(2)
        || now.1 - previous.1 > time::Duration::seconds(2)
}

impl Sampler {
    pub fn sample(&mut self) -> Snapshot {
        let now = (Instant::now(), OffsetDateTime::now_utc());
        let gap_before = self
            .last
            .replace(now)
            .is_some_and(|prev| interrupted(prev, now));
        if gap_before {
            self.cpu = CpuSampler::default();
        }
        self.sequence += 1;
        let cpu = self.cpu.read();
        let ram = memory().map(|m| (m.ullTotalPhys, m.ullAvailPhys));
        let usage = ram.and_then(|(total, available)| physical_memory(total, available));
        const SOURCE: &str = "GlobalMemoryStatusEx";
        Snapshot {
            activity: self.io.sample(now.1, gap_before),
            schema_version: 1,
            kind: "status",
            session: self.session.clone(),
            sequence: self.sequence,
            gap_before,
            observed_at: now
                .1
                .format(&Rfc3339)
                .expect("current UTC is representable"),
            cpu: Reading::new(cpu, "GetSystemTimes", "%"),
            memory: Reading::new(usage.map(|v| v.1), SOURCE, "%"),
            total: Reading::new(ram.map(|v| v.0), SOURCE, "B"),
            available: Reading::new(ram.map(|v| v.1), SOURCE, "B"),
            used: Reading::new(usage.map(|v| v.0), SOURCE, "B"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resets_on_sleep_or_clock_reversal() {
        let start = (Instant::now(), OffsetDateTime::UNIX_EPOCH);
        let next = (
            start.0 + Duration::from_secs(1),
            start.1 + time::Duration::SECOND,
        );
        assert!(!interrupted(start, next));
        assert!(interrupted(next, (next.0, start.1)));
        assert!(interrupted(
            start,
            (next.0, start.1 + time::Duration::seconds(5))
        ));
    }
}
