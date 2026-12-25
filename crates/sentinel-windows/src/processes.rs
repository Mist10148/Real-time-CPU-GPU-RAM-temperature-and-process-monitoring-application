//! Read-only enumeration. Process names never enter persistent storage.
use super::ticks;
use sentinel_core::{Quality, Reading};
use serde::Serialize;
use std::{collections::HashMap, time::Instant};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_ACCESS_DENIED, ERROR_NO_MORE_FILES, FILETIME, GetLastError, HANDLE,
        INVALID_HANDLE_VALUE,
    },
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        Threading::{
            GetActiveProcessorCount, GetProcessTimes, OpenProcess,
            PROCESS_QUERY_LIMITED_INFORMATION,
        },
    },
};

struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: Only successful, independently owned handles enter Owned.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

#[derive(Serialize, Debug)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    pub instance: Option<String>,
    pub cpu: Reading<f64>,
    pub working_set: Reading<usize>,
}

fn failure() -> Quality {
    // SAFETY: Read the calling thread's error immediately after the failed API.
    if unsafe { GetLastError() } == ERROR_ACCESS_DENIED {
        Quality::Denied
    } else {
        Quality::Error
    }
}

fn times(handle: &Owned) -> Result<(u64, u64), Quality> {
    let mut created = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: The process handle is alive and all four outputs are distinct.
    if unsafe { GetProcessTimes(handle.0, &mut created, &mut exit, &mut kernel, &mut user) } == 0 {
        return Err(failure());
    }
    Ok((ticks(created), ticks(kernel) + ticks(user)))
}

fn resident(handle: &Owned) -> Result<usize, Quality> {
    let mut info = PROCESS_MEMORY_COUNTERS::default();
    // SAFETY: The writable structure matches the byte count.
    if unsafe {
        K32GetProcessMemoryInfo(
            handle.0,
            &mut info,
            size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        )
    } == 0
    {
        return Err(failure());
    }
    Ok(info.WorkingSetSize)
}

type Instance = (u32, u64);
type Counters = HashMap<Instance, (Instant, u64)>;

fn utilization(
    previous: &Counters,
    id: Instance,
    now: Instant,
    cpu: u64,
    logical: u32,
) -> Result<f64, Quality> {
    let &(then, prior) = previous.get(&id).ok_or(Quality::WarmingUp)?;
    let elapsed = now.duration_since(then).as_secs_f64();
    if elapsed == 0.0 || elapsed > 2.0 || logical == 0 {
        return Err(Quality::WarmingUp);
    }
    let delta = cpu.checked_sub(prior).ok_or(Quality::WarmingUp)?;
    Ok(delta as f64 / (100_000.0 * elapsed * f64::from(logical)))
}

#[derive(Default)]
pub struct ProcessSampler {
    previous: Counters,
}

impl ProcessSampler {
    pub fn sample(&mut self) -> Result<Vec<Process>, Quality> {
        let previous = std::mem::take(&mut self.previous);
        let mut rows = Vec::new();
        // SAFETY: Read the total count over all processor groups.
        let logical = unsafe { GetActiveProcessorCount(u16::MAX) };
        let mut cutoff = FILETIME::default();
        // SAFETY: The output points to a writable FILETIME.
        unsafe {
            windows_sys::Win32::System::SystemInformation::GetSystemTimeAsFileTime(&mut cutoff)
        };
        // SAFETY: No PID is needed for a process enumeration.
        let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if raw == INVALID_HANDLE_VALUE {
            return Err(failure());
        }
        let snapshot = Owned(raw);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        // SAFETY: Valid snapshot and sized entry buffer, retained until enumeration ends.
        let mut ok = unsafe { Process32FirstW(snapshot.0, &mut entry) };
        while ok != 0 {
            let pid = entry.th32ProcessID;
            if pid != 0 {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                // SAFETY: Request limited read access without inheritance.
                let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
                let handle = if raw.is_null() {
                    Err(failure())
                } else {
                    Ok(Owned(raw))
                };
                let handle = handle.as_ref().map_err(|q| *q);
                // A PID may have changed owners since ToolHelp captured its name.
                let counters = handle.and_then(times).and_then(|v| {
                    if v.0 > ticks(cutoff) {
                        Err(Quality::Stale)
                    } else {
                        Ok(v)
                    }
                });
                let handle = if counters == Err(Quality::Stale) {
                    Err(Quality::Stale)
                } else {
                    handle
                };
                let now = Instant::now();
                let cpu = counters.and_then(|(birth, cpu)| {
                    let id = (pid, birth);
                    self.previous.insert(id, (now, cpu));
                    utilization(&previous, id, now, cpu, logical)
                });
                rows.push(Process {
                    pid,
                    name,
                    instance: counters.ok().map(|(birth, _)| format!("{pid}-{birth}")),
                    cpu: Reading::new(cpu, "GetProcessTimes", "%"),
                    working_set: Reading::new(
                        handle.and_then(resident),
                        "GetProcessMemoryInfo",
                        "B",
                    ),
                });
            }
            // SAFETY: Reuse the initialized entry with the same owned snapshot.
            ok = unsafe { Process32NextW(snapshot.0, &mut entry) };
        }
        // SAFETY: Process32NextW reports the end through thread-local last error.
        if unsafe { GetLastError() } != ERROR_NO_MORE_FILES {
            self.previous.clear();
            return Err(failure());
        }
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn normalizes_once_and_never_reuses_a_pid_baseline() {
        let start = Instant::now();
        let counters = HashMap::from([((812, 1), (start, 0))]);
        let now = start + Duration::from_secs(2);
        assert_eq!(
            utilization(&counters, (812, 1), now, 40_000_000, 8),
            Ok(25.0)
        );
        assert_eq!(
            utilization(&counters, (812, 2), now, 40_000_000, 8),
            Err(Quality::WarmingUp)
        );
    }
    #[test]
    fn can_read_own_working_set() {
        let rows = ProcessSampler::default().sample().unwrap();
        let this = rows
            .iter()
            .find(|row| row.pid == std::process::id())
            .unwrap();
        assert!(this.working_set.value.is_some_and(|bytes| bytes > 0));
        assert!(this.instance.is_some());
    }
}
