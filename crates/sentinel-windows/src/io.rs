use sentinel_core::{Activity, Quality, Reading, Volume};
use std::{
    collections::BTreeMap,
    ptr::{null, null_mut},
    time::Instant,
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use windows_sys::Win32::{
    NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp},
    Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives},
    System::{Performance::*, WindowsProgramming::DRIVE_FIXED},
};

// Octet counts stay keyed by adapter until after differencing.
type Totals = BTreeMap<u64, [u64; 2]>;

fn network() -> Result<Totals, Quality> {
    let mut table = null_mut();
    // SAFETY: IP Helper writes one allocated table pointer on success.
    if unsafe { GetIfTable2(&mut table) } != 0 || table.is_null() {
        return Err(Quality::Error);
    }
    let mut result = Totals::new();
    // SAFETY: The variable-length allocation holds NumEntries rows starting
    // at Table. Read only scalar counters and release the table exactly once.
    unsafe {
        let rows = std::slice::from_raw_parts(
            std::ptr::addr_of!((*table).Table).cast::<MIB_IF_ROW2>(),
            (*table).NumEntries as usize,
        );
        for row in rows {
            let hardware = row.InterfaceAndOperStatusFlags._bitfield & 1 != 0;
            if hardware && row.OperStatus == IfOperStatusUp && row.Type != IF_TYPE_SOFTWARE_LOOPBACK
            {
                result.insert(row.InterfaceLuid.Value, [row.InOctets, row.OutOctets]);
            }
        }
        FreeMibTable(table.cast());
    }
    if result.is_empty() {
        Err(Quality::Unsupported)
    } else {
        Ok(result)
    }
}

struct Query(PDH_HQUERY);
impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: Only a successfully opened query is owned. Closing releases its counters.
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}

fn disk() -> Result<Totals, Quality> {
    let mut handle = null_mut();
    // SAFETY: Null data source selects the live computer. Output pointer is writable.
    if unsafe { PdhOpenQueryW(null(), 0, &mut handle) } != 0 {
        return Err(Quality::Error);
    }
    let query = Query(handle);
    let mut counters = [null_mut(); 2];
    for (counter, operation) in counters.iter_mut().zip(["Read", "Write"]) {
        let path: Vec<_> = format!(r"\PhysicalDisk(_Total)\Disk {operation} Bytes/sec")
            .encode_utf16()
            .chain([0])
            .collect();
        // SAFETY: The UTF-16 string is terminated and the query remains open.
        if unsafe { PdhAddEnglishCounterW(query.0, path.as_ptr(), 0, counter) } != 0 {
            return Err(Quality::Unsupported);
        }
    }
    // SAFETY: Both counters belong to this open query.
    if unsafe { PdhCollectQueryData(query.0) } != 0 {
        return Err(Quality::Error);
    }
    let mut bytes = [0; 2];
    for (slot, counter) in bytes.iter_mut().zip(counters) {
        let mut raw = PDH_RAW_COUNTER::default();
        // SAFETY: The output buffer matches PDH_RAW_COUNTER. The type output is optional.
        if unsafe { PdhGetRawCounterValue(counter, null_mut(), &mut raw) } != 0
            || !matches!(raw.CStatus, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA)
        {
            return Err(Quality::Unsupported);
        }
        *slot = raw.FirstValue.try_into().map_err(|_| Quality::Error)?;
    }
    Ok(BTreeMap::from([(0, bytes)]))
}

#[derive(Default)]
struct Rates(Option<(Instant, Totals)>);

impl Rates {
    fn update(
        &mut self,
        current: Result<Totals, Quality>,
        now: Instant,
    ) -> Result<[f64; 2], Quality> {
        let previous = self.0.take();
        let totals = current?;
        let current = &self.0.insert((now, totals)).1;
        let reset = Quality::WarmingUp;
        let (then, prior) = previous.ok_or(reset)?;
        let elapsed = now.duration_since(then).as_secs_f64();
        if elapsed == 0.0 || elapsed > 2.0 || current.keys().ne(prior.keys()) {
            return Err(reset);
        }
        let mut rates = [0.0; 2];
        for (key, pair) in current {
            for i in 0..2 {
                rates[i] += pair[i].checked_sub(prior[key][i]).ok_or(reset)? as f64 / elapsed;
            }
        }
        Ok(rates)
    }
}

fn volumes(mask: u32) -> Result<Vec<Volume>, Quality> {
    if mask == 0 {
        return Err(Quality::Error);
    }
    let mut result = vec![];
    for i in 0..26 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let drive = b'A' + i;
        let root = [u16::from(drive), 58, 92, 0];
        // SAFETY: The drive root is a null-terminated UTF-16 string.
        if unsafe { GetDriveTypeW(root.as_ptr()) } != DRIVE_FIXED {
            continue;
        }
        let (mut total, mut free) = (0, 0);
        // SAFETY: Outputs are distinct u64 values and the final output is optional.
        let ok =
            unsafe { GetDiskFreeSpaceExW(root.as_ptr(), &mut free, &mut total, null_mut()) } != 0;
        let bytes = |v| {
            Reading::new(
                ok.then_some(v).ok_or(Quality::Error),
                "GetDiskFreeSpaceExW",
                "B",
            )
        };
        result.push(Volume {
            drive: drive as char,
            total: bytes(total),
            free: bytes(free),
        });
    }
    Ok(result)
}

#[derive(Default)]
pub struct IoSampler {
    disk: Rates,
    network: Rates,
    capacity: Option<(u32, Instant, String, Reading<Vec<Volume>>)>,
}

impl IoSampler {
    pub fn sample(&mut self, utc: OffsetDateTime, gap: bool) -> Activity {
        if gap {
            *self = Self::default();
        }
        let disk = self.disk.update(disk(), Instant::now());
        let net = self.network.update(network(), Instant::now());
        // SAFETY: GetLogicalDrives takes no arguments and returns a drive bitmask.
        let mask = unsafe { GetLogicalDrives() };
        if self
            .capacity
            .as_ref()
            .is_none_or(|(old, at, _, _)| *old != mask || at.elapsed().as_secs() >= 30)
        {
            self.capacity = Some((
                mask,
                Instant::now(),
                utc.format(&Rfc3339).unwrap(),
                Reading::new(volumes(mask), "GetLogicalDrives", "volumes"),
            ));
        }
        let (_, _, at, values) = self.capacity.as_ref().unwrap();
        Activity {
            disk_read: Reading::new(disk.map(|v| v[0]), "PhysicalDisk", "B/s"),
            disk_write: Reading::new(disk.map(|v| v[1]), "PhysicalDisk", "B/s"),
            sent: Reading::new(net.map(|v| v[1]), "GetIfTable2", "B/s"),
            received: Reading::new(net.map(|v| v[0]), "GetIfTable2", "B/s"),
            volumes: values.clone(),
            volumes_observed_at: at.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn actual_interval_and_adapter_reset() {
        let mut rates = Rates::default();
        let start = Instant::now();
        let mut read = |id, bytes, ms| {
            rates.update(
                Ok(BTreeMap::from([(id, [bytes, 0])])),
                start + Duration::from_millis(ms),
            )
        };
        assert_eq!(read(1, 0, 0), Err(Quality::WarmingUp));
        assert_eq!(read(1, 6_291_456, 1500), Ok([4_194_304.0, 0.0]));
        assert_eq!(read(1, 1, 2500), Err(Quality::WarmingUp));
        assert_eq!(read(2, 100, 3500), Err(Quality::WarmingUp));
    }
}
