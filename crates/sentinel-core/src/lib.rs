//! Shared wire format and platform-independent counter arithmetic.
pub mod pressure;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Ok,
    WarmingUp,
    Unsupported,
    Denied,
    Stale,
    Error,
}

#[derive(Clone, Debug, Serialize)]
pub struct Reading<T> {
    pub value: Option<T>,
    pub quality: Quality,
    pub source: &'static str,
    pub unit: &'static str,
}

impl<T> Reading<T> {
    pub fn new(result: Result<T, Quality>, source: &'static str, unit: &'static str) -> Self {
        let (value, quality) = match result {
            Ok(value) => (Some(value), Quality::Ok),
            Err(reason) => (None, reason),
        };
        Self {
            value,
            quality,
            source,
            unit,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Volume {
    pub drive: char,
    pub total: Reading<u64>,
    pub free: Reading<u64>,
}

#[derive(Debug, Serialize)]
pub struct Activity {
    pub disk_read: Reading<f64>,
    pub disk_write: Reading<f64>,
    pub received: Reading<f64>,
    pub sent: Reading<f64>,
    pub volumes: Reading<Vec<Volume>>,
    pub volumes_observed_at: String,
}

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub activity: Activity,
    pub schema_version: u8,
    pub kind: &'static str,
    pub session: String,
    pub sequence: u64,
    pub gap_before: bool,
    pub observed_at: String,
    pub cpu: Reading<f64>,
    pub memory: Reading<f64>,
    pub total: Reading<u64>,
    pub available: Reading<u64>,
    pub used: Reading<u64>,
}

#[derive(Debug, Clone, Copy)]
pub struct CpuTimes {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

impl CpuTimes {
    pub fn percent(self, previous: Self) -> Result<f64, Quality> {
        let reset = Quality::WarmingUp;
        let kernel = self.kernel.checked_sub(previous.kernel).ok_or(reset)?;
        let user = self.user.checked_sub(previous.user).ok_or(reset)?;
        let idle = self.idle.checked_sub(previous.idle).ok_or(reset)?;
        let busy_kernel = kernel.checked_sub(idle).ok_or(reset)?;
        let total = kernel.checked_add(user).filter(|&v| v > 0).ok_or(reset)?;
        Ok(100.0 * (busy_kernel + user) as f64 / total as f64)
    }
}

pub fn physical_memory(total: u64, available: u64) -> Result<(u64, f64), Quality> {
    let used = total
        .checked_sub(available)
        .filter(|_| total > 0)
        .ok_or(Quality::Error)?;
    Ok((used, 100.0 * used as f64 / total as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_is_part_of_kernel_time() {
        let start = CpuTimes {
            idle: 0,
            kernel: 0,
            user: 0,
        };
        let end = CpuTimes {
            idle: 7,
            kernel: 7,
            user: 1,
        };
        assert_eq!(end.percent(start), Ok(12.5));
        assert_eq!(start.percent(end), Err(Quality::WarmingUp));
        assert_eq!(start.percent(start), Err(Quality::WarmingUp));
    }

    #[test]
    fn rejects_invalid_memory() {
        assert_eq!(physical_memory(16, 4), Ok((12, 75.0)));
        assert_eq!(physical_memory(0, 0), Err(Quality::Error));
        assert_eq!(physical_memory(4, 5), Err(Quality::Error));
    }

    #[test]
    fn missing_is_null() {
        let reading = Reading::<f64>::new(Err(Quality::Denied), "fixture", "%");
        let json = serde_json::to_value(reading).unwrap();
        assert!(json["value"].is_null());
        assert_eq!(json["quality"], "denied");
    }
}
