mod io;
pub mod processes;
mod sampler;
pub use sampler::Sampler;
use sentinel_core::{CpuTimes, Quality};
use windows_sys::Win32::{
    Foundation::FILETIME,
    System::Threading::{GetActiveProcessorCount, GetSystemTimes},
};

fn ticks(t: FILETIME) -> u64 {
    u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime)
}

fn cpu_times() -> Result<CpuTimes, Quality> {
    // SAFETY: ALL_PROCESSOR_GROUPS is the documented aggregate selector.
    let count = unsafe { GetActiveProcessorCount(u16::MAX) };
    if count == 0 || count > 64 {
        return Err(Quality::Unsupported);
    }
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: Three distinct, writable FILETIME values live through the call.
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return Err(Quality::Error);
    }
    Ok(CpuTimes {
        idle: ticks(idle),
        kernel: ticks(kernel),
        user: ticks(user),
    })
}

#[derive(Default)]
pub struct CpuSampler {
    previous: Option<CpuTimes>,
}

impl CpuSampler {
    pub fn read(&mut self) -> Result<f64, Quality> {
        let previous = self.previous.take();
        let current = cpu_times()?;
        self.previous = Some(current);
        current.percent(previous.ok_or(Quality::WarmingUp)?)
    }
}
