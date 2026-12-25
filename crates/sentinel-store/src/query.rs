use crate::{Bucket, DAY, Event, FIELDS, Result, db::load, reader};
use rusqlite::params;
use serde::Serialize;
use std::{collections::HashMap, path::Path};

#[derive(Serialize, Debug)]
pub struct Gap {
    pub start_ms: i64,
    pub end_ms: i64,
    pub reason: String,
}

#[derive(Serialize, Debug)]
pub struct History {
    pub schema_version: u8,
    pub kind: &'static str,
    pub from_ms: i64,
    pub to_ms: i64,
    pub last_commit_ms: Option<i64>,
    pub fields: [&'static str; 6],
    pub coverage: [f64; 6],
    pub buckets: Vec<Bucket>,
    pub gaps: Vec<Gap>,
    pub incidents: Vec<Event>,
}

impl History {
    /// Give every report its own namespace, including when names are allowed.
    pub fn redact_for_report(&mut self, include_names: bool) {
        self.kind = "report";
        self.last_commit_ms = None;
        let mut aliases = HashMap::new();
        for bucket in &mut self.buckets {
            if !include_names {
                bucket.redact();
            }
            for m in bucket.metrics.iter_mut().flatten() {
                for leader in &mut m.leaders {
                    leader.alias = aliases
                        .entry(leader.alias.clone())
                        .or_insert_with(|| uuid::Uuid::new_v4().to_string())
                        .clone();
                }
            }
        }
    }
}

pub fn valid_range(from: i64, to: i64) -> bool {
    from >= 0 && to > from && to - from <= 7 * DAY && to < 253402300800000
}

/// Read a consistent selection. Summaries that straddle the boundary have
/// no reconstructable distribution inside the selection, so exclude them.
pub fn query(path: &Path, from: i64, to: i64, plot: bool) -> Result<History> {
    if !valid_range(from, to) {
        return Err("Invalid time range".into());
    }
    let mut db = reader(path)?;
    let tx = db.transaction()?;
    let committed = tx.query_row("SELECT committed FROM preferences WHERE id=1", [], |r| {
        r.get(0)
    })?;
    let rows = load(
        &tx,
        "SELECT payload FROM buckets WHERE start>=?1 AND start<?2 AND finish<=?2 ORDER BY start",
        params![from, to],
    )?;
    let incidents = {
        let mut stmt=tx.prepare("SELECT resource,start,finish,state FROM incidents WHERE finish>=?1 AND start<?2 ORDER BY start DESC")?;
        stmt.query_map(params![from, to], |r| {
            let start: i64 = r.get(1)?;
            let end: i64 = r.get(2)?;
            Ok(Event {
                resource: r.get(0)?,
                start_ms: start.max(from),
                end_ms: end.min(to - 1),
                state: if start < from || end >= to {
                    "partial".into()
                } else {
                    r.get(3)?
                },
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?
    };
    tx.commit()?;
    let mut cursor = from;
    let mut gaps = vec![];
    let mut valid = [0_i64; 6];
    for b in &rows {
        if b.start_ms < cursor || b.end_ms > to {
            return Err("Inconsistent history boundaries".into());
        }
        if b.start_ms > cursor {
            gaps.push(Gap {
                start_ms: cursor,
                end_ms: b.start_ms,
                reason: b.gap.clone().unwrap_or_else(|| "unobserved".into()),
            });
        }
        for (sum, metric) in valid.iter_mut().zip(&b.metrics) {
            if let Some(m) = metric {
                if !(b.start_ms..b.end_ms).contains(&m.peak_ms)
                    || !(1..=b.end_ms - b.start_ms).contains(&m.valid_ms)
                {
                    return Err("Inconsistent history metric".into());
                }
                *sum += m.valid_ms;
            }
        }
        cursor = b.end_ms;
    }
    if cursor < to {
        gaps.push(Gap {
            start_ms: cursor,
            end_ms: to,
            reason: "unobserved".into(),
        })
    }
    let buckets = if plot && rows.len() > 2000 {
        let span = to - from;
        let tier = rows
            .iter()
            .map(|r| r.resolution_ms)
            .max()
            .unwrap_or(0)
            .max(1000);
        let width = ((span + 1998 * tier - 1) / (1998 * tier)) * tier;
        let mut result = Bucket::summarize(&rows, width);
        for b in &mut result {
            b.start_ms = b.start_ms.max(from);
            b.end_ms = b.end_ms.min(to);
        }
        result
    } else {
        rows
    };
    Ok(History {
        schema_version: 1,
        kind: "history",
        from_ms: from,
        to_ms: to,
        last_commit_ms: committed,
        fields: FIELDS,
        coverage: valid.map(|v| v as f64 / (to - from) as f64),
        buckets,
        gaps,
        incidents,
    })
}
