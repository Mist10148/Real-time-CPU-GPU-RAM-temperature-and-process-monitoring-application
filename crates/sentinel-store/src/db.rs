use crate::{Bucket, now_ms};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    time::Duration,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub const HOUR: i64 = 3_600_000;
pub const DAY: i64 = 24 * HOUR;

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
pub struct Options {
    pub recording: bool,
    pub names: bool,
    pub budget: u32,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            recording: false,
            names: false,
            budget: 512,
        }
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct Event {
    pub resource: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub state: String,
}

pub struct Writer {
    pub(crate) db: Connection,
    path: PathBuf,
    _lock: File,
}

fn check_version(db: &Connection) -> Result<()> {
    let v: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if v != 1 {
        return Err("Unsupported history schema".into());
    }
    Ok(())
}

pub fn reader(path: &Path) -> Result<Connection> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(Duration::from_secs(2))?;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;")?;
    check_version(&db)?;
    Ok(db)
}

pub fn options(db: &Connection) -> Result<Options> {
    Ok(db.query_row(
        "SELECT recording,names,budget FROM preferences WHERE id=1",
        [],
        |r| {
            Ok(Options {
                recording: r.get(0)?,
                names: r.get(1)?,
                budget: r.get(2)?,
            })
        },
    )?)
}

pub fn usage(path: &Path) -> u64 {
    ["", "-journal", "-wal", "-shm"]
        .iter()
        .map(|suffix| {
            let mut p = path.as_os_str().to_owned();
            p.push(suffix);
            fs::metadata(p).map_or(0, |m| m.len())
        })
        .sum()
}

pub(crate) fn load(
    db: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
) -> Result<Vec<Bucket>> {
    let mut stmt = db.prepare(sql)?;
    let mut rows = stmt.query(params)?;
    let mut result = vec![];
    while let Some(row) = rows.next()? {
        let data: String = row.get(0)?;
        let bucket: Bucket = serde_json::from_str(&data)?;
        if bucket.end_ms <= bucket.start_ms {
            return Err("Invalid history interval".into());
        }
        result.push(bucket);
    }
    Ok(result)
}

fn save(db: &Connection, b: &Bucket) -> Result<()> {
    db.prepare_cached("INSERT OR REPLACE INTO buckets VALUES(?1,?2,?3,?4)")?
        .execute(params![
            b.start_ms,
            b.end_ms,
            b.resolution_ms,
            serde_json::to_string(b)?
        ])?;
    Ok(())
}

impl Writer {
    pub fn open(path: &Path) -> Result<Self> {
        fs::create_dir_all(path.parent().ok_or("No data directory")?)?;
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))?;
        lock.try_lock()?;
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(2))?;
        db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA secure_delete=ON;")?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version == 0
            && db.query_row("SELECT count(*) FROM sqlite_schema", [], |r| {
                r.get::<_, i64>(0)
            })? == 0
        {
            db.execute_batch("PRAGMA auto_vacuum=FULL;")?;
            let tx = db.transaction()?;
            tx.execute_batch(include_str!("schema.sql"))?;
            tx.commit()?;
        }
        check_version(&db)?;
        // The previous owner stopped without a recovery confirmation.
        db.execute(
            "UPDATE incidents SET state='interrupted' WHERE state IN ('active','recovering')",
            [],
        )?;
        Ok(Self {
            db,
            path: path.to_owned(),
            _lock: lock,
        })
    }

    pub fn status(&self) -> Result<Status> {
        Ok(Status {
            options: options(&self.db)?,
            oldest_ms: self
                .db
                .query_row("SELECT min(start) FROM buckets", [], |r| r.get(0))?,
            committed_ms: self
                .db
                .query_row("SELECT committed FROM preferences", [], |r| r.get(0))?,
            bytes: usage(&self.path),
        })
    }

    pub fn interrupt(&self) -> Result<()> {
        self.db.execute(
            "UPDATE incidents SET state='interrupted' WHERE state IN ('active','recovering')",
            [],
        )?;
        Ok(())
    }

    pub fn configure(&mut self, opts: Options, forget_names: bool, clear: bool) -> Result<()> {
        if (opts.names && (!opts.recording || forget_names)) || (clear && opts.recording) {
            return Err("Inconsistent recording preferences".into());
        }
        let tx = self.db.transaction()?;
        tx.execute(
            "UPDATE preferences SET recording=?1,names=?2,budget=?3 WHERE id=1",
            params![opts.recording, opts.names, opts.budget],
        )?;
        if clear {
            tx.execute_batch("DELETE FROM buckets; DELETE FROM incidents; UPDATE preferences SET committed=NULL;")?;
        } else if forget_names {
            let mut after = i64::MIN;
            loop {
                let page = load(
                    &tx,
                    "SELECT payload FROM buckets WHERE start>? ORDER BY start LIMIT 128",
                    [after],
                )?;
                if page.is_empty() {
                    break;
                }
                for mut b in page {
                    after = b.start_ms;
                    b.redact();
                    save(&tx, &b)?;
                }
            }
        }
        tx.commit()?;
        if clear || forget_names {
            let check = reader(&self.path)?;
            let sql = if clear {
                "SELECT EXISTS(SELECT 1 FROM buckets) OR EXISTS(SELECT 1 FROM incidents)"
            } else {
                "SELECT EXISTS(SELECT 1 FROM buckets,json_tree(payload) WHERE key='name' AND type!='null')"
            };
            if check.query_row(sql, [], |r| r.get::<_, bool>(0))? {
                return Err("Deletion verification failed".into());
            }
        }
        Ok(())
    }

    pub fn append(&mut self, rows: &[Bucket], events: &[Event]) -> Result<()> {
        let opts = options(&self.db)?;
        if !opts.recording {
            return Err("Recording disabled".into());
        }
        let budget = u64::from(opts.budget) * 1024 * 1024;
        if usage(&self.path) >= budget * 85 / 100 {
            self.evict(budget)?;
        }
        let tx = self.db.transaction()?;
        let mut previous = load(
            &tx,
            "SELECT payload FROM buckets ORDER BY start DESC LIMIT 1",
            [],
        )?
        .pop();
        for raw in rows {
            let mut row = raw.clone();
            if !opts.names {
                row.redact();
            }
            if let Some(prev) = previous.as_mut() {
                if row.start_ms <= prev.start_ms {
                    return Err("Clock overlap".into());
                }
                if prev.resolution_ms == 0
                    && row.gap.is_none()
                    && row.start_ms - prev.start_ms <= 2000
                {
                    prev.extend_raw(row.start_ms);
                    save(&tx, prev)?;
                } else if row.gap.is_none() {
                    row.gap = Some("offline".into());
                }
            }
            save(&tx, &row)?;
            previous = Some(row);
        }
        for event in events {
            tx.execute(
                "INSERT OR REPLACE INTO incidents VALUES(?1,?2,?3,?4)",
                params![event.resource, event.start_ms, event.end_ms, event.state],
            )?;
        }
        tx.execute("UPDATE preferences SET committed=?", [now_ms()])?;
        tx.commit()?;
        if usage(&self.path) >= budget * 85 / 100 {
            self.evict(budget)?;
        }
        Ok(())
    }

    fn evict(&mut self, budget: u64) -> Result<()> {
        while usage(&self.path) > budget * 75 / 100 {
            let tx = self.db.transaction()?;
            let n=tx.execute("DELETE FROM buckets WHERE start IN (SELECT start FROM buckets ORDER BY start LIMIT 256)",[])?;
            tx.execute("DELETE FROM incidents WHERE finish<coalesce((SELECT min(start) FROM buckets),9223372036854775807)",[])?;
            tx.commit()?;
            if n == 0 {
                return Err("Storage full".into());
            }
        }
        Ok(())
    }

    pub fn maintain(&mut self, now: i64) -> Result<()> {
        let cutoff = now - 7 * DAY;
        self.db
            .execute("DELETE FROM buckets WHERE finish<=?", [cutoff])?;
        self.db
            .execute("DELETE FROM incidents WHERE finish<?", [cutoff])?;
        for (source, width, age) in [(0, 10000, HOUR), (10000, 60000, DAY)] {
            let limit = (now - age).div_euclid(width) * width;
            loop {
                let first:Option<i64>=self.db.query_row("SELECT start FROM buckets WHERE width=? AND start<? ORDER BY start LIMIT 1",
                    params![source,limit],|r|r.get(0)).optional()?;
                let Some(first) = first else { break };
                let end = (first.div_euclid(width) * width + 60 * width).min(limit);
                let tx = self.db.transaction()?;
                let mut rows = load(
                    &tx,
                    "SELECT payload FROM buckets WHERE width=? AND start<? ORDER BY start",
                    params![source, end],
                )?;
                tx.execute(
                    "DELETE FROM buckets WHERE width=? AND start<?",
                    params![source, end],
                )?;
                if let Some(last) = rows.last_mut().filter(|r| r.end_ms > end) {
                    let mut tail = last.clone();
                    tail.start_ms = end;
                    tail.gap = None;
                    tail.extend_raw(tail.end_ms);
                    for m in tail.metrics.iter_mut().flatten() {
                        m.peak_ms = end;
                    }
                    save(&tx, &tail)?;
                    last.extend_raw(end);
                }
                for summary in Bucket::summarize(&rows, width) {
                    save(&tx, &summary)?;
                }
                tx.commit()?;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct Status {
    pub options: Options,
    pub oldest_ms: Option<i64>,
    pub committed_ms: Option<i64>,
    pub bytes: u64,
}
