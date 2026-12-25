use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Leader {
    pub alias: String,
    pub name: Option<String>,
    pub value: f64,
}

/// Borrowed input only. The native process key cannot be serialized.
pub struct Candidate<'a> {
    pub instance: &'a str,
    pub name: &'a str,
    pub cpu: Option<f64>,
    pub bytes: Option<usize>,
}

#[derive(Default)]
pub struct Aliases(HashMap<String, String>);

impl Aliases {
    pub fn rank<'a>(
        &mut self,
        rows: impl Iterator<Item = Candidate<'a>>,
        names: bool,
    ) -> [Vec<Leader>; 2] {
        let mut seen = HashSet::new();
        let mut ranked: [Vec<Leader>; 2] = Default::default();
        for row in rows {
            seen.insert(row.instance);
            for (list, value) in ranked
                .iter_mut()
                .zip([row.cpu, row.bytes.map(|b| b as f64)])
            {
                let Some(value) = value else { continue };
                let pos = list.partition_point(|l| l.value >= value);
                if pos >= 5 {
                    continue;
                }
                let alias = self
                    .0
                    .entry(row.instance.to_owned())
                    .or_insert_with(|| Uuid::new_v4().to_string());
                let name = names.then(|| {
                    row.name
                        .rsplit(['/', '\\'])
                        .next()
                        .unwrap_or_default()
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(260)
                        .collect()
                });
                list.insert(
                    pos,
                    Leader {
                        alias: alias.clone(),
                        name,
                        value,
                    },
                );
                list.truncate(5);
            }
        }
        self.0.retain(|key, _| seen.contains(key.as_str()));
        ranked
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub min: f64,
    pub peak: f64,
    pub peak_ms: i64,
    pub mean: f64,
    pub valid_ms: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leaders: Vec<Leader>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bucket {
    pub start_ms: i64,
    pub end_ms: i64,
    pub resolution_ms: i64,
    pub metrics: [Option<Metric>; 6],
    pub quality: [String; 6],
    pub gap: Option<String>,
}

pub const FIELDS: [&str; 6] = [
    "cpu_percent",
    "memory_percent",
    "disk_read_Bps",
    "disk_write_Bps",
    "received_Bps",
    "sent_Bps",
];

impl Bucket {
    pub fn sample(at: i64, values: [(Option<f64>, String); 6], leaders: [Vec<Leader>; 2]) -> Self {
        let mut groups = leaders.into_iter();
        Self {
            start_ms: at,
            end_ms: at + 1,
            resolution_ms: 0,
            gap: None,
            quality: std::array::from_fn(|i| values[i].1.clone()),
            metrics: values.map(|(v, _)| {
                let leaders = groups.next().unwrap_or_default();
                v.map(|x| Metric {
                    min: x,
                    mean: x,
                    peak: x,
                    peak_ms: at,
                    valid_ms: 1,
                    leaders,
                })
            }),
        }
    }

    pub fn redact(&mut self) {
        for metric in self.metrics.iter_mut().flatten() {
            for leader in &mut metric.leaders {
                leader.name = None;
            }
        }
    }

    pub fn extend_raw(&mut self, end: i64) {
        self.end_ms = end;
        for metric in self.metrics.iter_mut().flatten() {
            metric.valid_ms = end - self.start_ms;
        }
    }

    /// Split raw observations at UTC boundaries. Summary buckets always
    /// divide the next tier exactly, so a summary never needs interpolation.
    pub fn summarize(rows: &[Self], width: i64) -> Vec<Self> {
        let mut output: Vec<Self> = vec![];
        for row in rows {
            let mut start = row.start_ms;
            while start < row.end_ms {
                let base = start.div_euclid(width) * width;
                let end = row.end_ms.min(base + width);
                if output.last().is_none_or(|prev| prev.start_ms != base) {
                    output.push(Self {
                        start_ms: base,
                        end_ms: base + width,
                        resolution_ms: width,
                        metrics: Default::default(),
                        quality: row.quality.clone(),
                        gap: None,
                    });
                }
                let bucket = output.last_mut().unwrap();
                if row.gap.is_some() {
                    bucket.gap.clone_from(&row.gap);
                }
                for (i, src) in row.metrics.iter().enumerate() {
                    let Some(src) = src else { continue };
                    let duration = if row.resolution_ms == 0 {
                        end - start
                    } else {
                        src.valid_ms
                    };
                    let peak_time = src.peak_ms.max(start);
                    let dst = &mut bucket.metrics[i];
                    if let Some(dst) = dst {
                        let total = dst.valid_ms + duration;
                        dst.mean = (dst.mean * dst.valid_ms as f64 + src.mean * duration as f64)
                            / total as f64;
                        dst.valid_ms = total;
                        dst.min = dst.min.min(src.min);
                        if src.peak > dst.peak || (src.peak == dst.peak && peak_time < dst.peak_ms)
                        {
                            dst.peak = src.peak;
                            dst.peak_ms = peak_time;
                            dst.leaders = src.leaders.iter().take(3).cloned().collect();
                        }
                    } else {
                        let mut m = src.clone();
                        m.valid_ms = duration;
                        m.peak_ms = peak_time;
                        m.leaders.truncate(3);
                        *dst = Some(m);
                    }
                }
                start = end;
            }
        }
        for b in &mut output {
            for (i, m) in b.metrics.iter().enumerate() {
                if let Some(m) = m {
                    b.quality[i] = if m.valid_ms == width { "ok" } else { "partial" }.into();
                }
            }
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aliases_are_ephemeral_and_metric_specific() {
        let mut ids = Aliases::default();
        let rows = || {
            [
                Candidate {
                    instance: "secret-key",
                    name: "private.exe",
                    cpu: Some(98.),
                    bytes: Some(1),
                },
                Candidate {
                    instance: "second",
                    name: "other.exe",
                    cpu: None,
                    bytes: Some(999),
                },
            ]
            .into_iter()
        };
        let first = ids.rank(rows(), false);
        assert_ne!(first[0][0].alias, first[1][0].alias);
        assert_eq!(first[0].len(), 1);
        let text = serde_json::to_string(&first).unwrap();
        assert!(!text.contains("secret-key") && !text.contains(".exe"));
        assert_eq!(first, ids.rank(rows(), false));
        ids.rank(std::iter::empty(), false);
        assert_ne!(first, ids.rank(rows(), false));
    }

    #[test]
    fn split_durations_and_ignore_missing_metrics() {
        let mut a = Bucket::sample(
            9500,
            std::array::from_fn(|_| (Some(20.), "ok".into())),
            Default::default(),
        );
        a.extend_raw(10500);
        let mut b = Bucket::sample(
            10500,
            std::array::from_fn(|_| (Some(80.), "ok".into())),
            Default::default(),
        );
        b.metrics[1] = None;
        b.extend_raw(12000);
        let out = Bucket::summarize(&[a, b], 10000);
        assert_eq!(out[0].metrics[0].as_ref().unwrap().valid_ms, 500);
        assert_eq!(out[1].metrics[0].as_ref().unwrap().mean, 65.);
        assert_eq!(out[1].metrics[1].as_ref().unwrap().valid_ms, 500);
    }
}
