use crate::error;
use sentinel_store::{HOUR, history_path, now_ms, query, valid_range};
use serde_json::json;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[derive(clap::Args)]
pub struct Range {
    /// Positive duration such as 15m, 1h or 7d
    #[arg(long, conflicts_with_all=["from","to"])]
    last: Option<String>,
    /// Inclusive RFC 3339 timestamp with offset
    #[arg(long, requires = "to")]
    from: Option<String>,
    /// Exclusive RFC 3339 timestamp with offset
    #[arg(long, requires = "from")]
    to: Option<String>,
}

fn timestamp(text: &str) -> Option<i64> {
    let ns = OffsetDateTime::parse(text, &Rfc3339)
        .ok()?
        .unix_timestamp_nanos();
    if ns % 1_000_000 != 0 {
        return None;
    }
    i64::try_from(ns / 1_000_000).ok()
}

impl Range {
    fn bounds(&self) -> Option<(i64, i64)> {
        let now = now_ms();
        let (start, end) = match (&self.last, &self.from, &self.to) {
            (None, Some(from), Some(to)) => (timestamp(from)?, timestamp(to)?),
            (None, None, None) => (now - HOUR, now),
            (Some(last), None, None) => {
                let unit = match last.chars().last()? {
                    's' => 1000,
                    'm' => 60000,
                    'h' => HOUR,
                    'd' => 24 * HOUR,
                    _ => return None,
                };
                let digits = &last[..last.len() - 1];
                if !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                let ms = digits.parse::<i64>().ok()?.checked_mul(unit)?;
                (now.checked_sub(ms)?, now)
            }
            _ => return None,
        };
        valid_range(start, end).then_some((start, end))
    }
}

fn save_new(path: &Path, data: &serde_json::Value) -> std::io::Result<()> {
    let temp = path.with_file_name(format!(".sentinel-{}.tmp", uuid::Uuid::new_v4()));
    let mut file = fs::File::create_new(&temp)?;
    let result = (|| {
        let mut out = std::io::BufWriter::new(&mut file);
        serde_json::to_writer(&mut out, data)?;
        out.flush()?;
        drop(out);
        file.sync_all()?;
        drop(file);
        fs::hard_link(&temp, path)
    })();
    fs::remove_file(&temp)?;
    result
}

pub fn run(
    range: Range,
    machine: bool,
    incidents: bool,
    output: Option<(PathBuf, bool)>,
) -> ExitCode {
    let Some((from, to)) = range.bounds() else {
        return error(
            machine,
            2,
            "Invalid range",
            "Use a positive duration up to seven days or two RFC 3339 timestamps with millisecond precision",
        );
    };
    let Some(path) = history_path() else {
        return error(
            machine,
            3,
            "Local profile unavailable",
            "Check LOCALAPPDATA",
        );
    };
    if matches!(path.try_exists(), Ok(false)) {
        return error(
            machine,
            4,
            "No recorded history",
            "Enable recording in Sentinel settings",
        );
    }
    let Ok(mut data) = query(&path, from, to, false) else {
        return error(
            machine,
            5,
            "History unavailable",
            "Check the database version and retry",
        );
    };
    if data.buckets.is_empty() {
        return error(
            machine,
            4,
            "No coverage in range",
            "Select a wider recorded interval",
        );
    }
    if let Some((file, names)) = output {
        data.redact_for_report(names);
        let mut doc = json!(data);
        doc["created_ms"] = json!(now_ms());
        doc["version"] = json!(env!("CARGO_PKG_VERSION"));
        doc["names_requested"] = json!(names);
        doc["names_included"] = json!(
            data.buckets
                .iter()
                .flat_map(|b| b.metrics.iter().flatten())
                .flat_map(|m| &m.leaders)
                .any(|l| l.name.is_some())
        );
        if save_new(&file, &doc).is_err() {
            return error(
                machine,
                5,
                "Cannot save report",
                "Use a new filename in a writable local NTFS directory",
            );
        }
        if machine {
            println!(
                "{}",
                json!({"schema_version":1,"kind":"receipt","names_included":doc["names_included"],"from_ms":from,"to_ms":to})
            );
        } else {
            println!("Report saved. Names included: {}", doc["names_included"]);
        }
    } else if machine {
        if incidents {
            data.kind = "incidents";
            data.buckets.clear();
        }
        println!("{}", json!(data));
    } else {
        println!(
            "Last commit (UTC ms): {:?}   CPU coverage: {:.1}%   Memory: {:.1}%",
            data.last_commit_ms,
            100. * data.coverage[0],
            100. * data.coverage[1]
        );
        if incidents {
            for event in data.incidents {
                println!(
                    "{}–{}  {}  {}",
                    event.start_ms, event.end_ms, event.resource, event.state
                );
            }
        } else {
            println!("Start UTC ms    Width ms    CPU peak    Memory peak");
            for b in data.buckets {
                let peak = |i: usize| {
                    b.metrics[i]
                        .as_ref()
                        .map_or("—".to_owned(), |v| format!("{:.1}%", v.peak))
                };
                println!(
                    "{}    {}    {}    {}",
                    b.start_ms,
                    b.end_ms - b.start_ms,
                    peak(0),
                    peak(1)
                );
            }
        }
        for gap in data.gaps {
            println!("Gap {}–{}  {}", gap.start_ms, gap.end_ms, gap.reason);
        }
    }
    ExitCode::SUCCESS
}
