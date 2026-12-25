use super::*;
use rusqlite::Connection;
use std::path::PathBuf;

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("sentinel-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        Self(dir.join("fixture.sqlite"))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        let _ = std::fs::remove_file(self.0.with_extension("lock"));
        let _ = std::fs::remove_dir(self.0.parent().unwrap());
    }
}

fn sample(at: i64, cpu: f64, ram: f64) -> Bucket {
    let values = [cpu, ram, 0., 0., 0., 0.].map(|v| (Some(v), "ok".into()));
    let leader = |label: &str| Leader {
        alias: label.into(),
        name: Some("canary.exe".into()),
        value: 42.,
    };
    Bucket::sample(
        at,
        values,
        [
            vec![leader(if cpu > 90. { "compiler" } else { "other" })],
            vec![leader(if ram > 90. { "editor" } else { "other" })],
        ],
    )
}

fn enabled(names: bool) -> Options {
    Options {
        recording: true,
        names,
        budget: 128,
    }
}

#[test]
fn consent_lock_and_forget() {
    let path = Temp::new();
    assert!(reader(&path.0).is_err());
    assert!(!path.0.exists());
    let mut w = Writer::open(&path.0).unwrap();
    assert!(Writer::open(&path.0).is_err());
    let s = sample(1000, 96., 55.);
    assert!(w.append(std::slice::from_ref(&s), &[]).is_err());
    w.configure(enabled(false), false, false).unwrap();
    w.append(&[s], &[]).unwrap();
    let text = |db: &Connection| {
        db.query_row("SELECT group_concat(payload) FROM buckets", [], |r| {
            r.get::<_, String>(0)
        })
        .unwrap()
    };
    assert!(!text(&w.db).contains("canary"));
    w.configure(enabled(true), false, false).unwrap();
    w.append(&[sample(2000, 40., 98.)], &[]).unwrap();
    assert!(text(&w.db).contains("canary"));
    w.configure(enabled(false), true, false).unwrap();
    assert!(!text(&w.db).contains("canary"));
    w.configure(Options::default(), false, true).unwrap();
    drop(w);
    assert!(!options(&reader(&path.0).unwrap()).unwrap().recording);
}

#[test]
fn unsupported_and_interrupted_schema_are_never_reset() {
    let path = Temp::new();
    let mut db = Connection::open(&path.0).unwrap();
    {
        let tx = db.transaction().unwrap();
        tx.execute_batch(include_str!("schema.sql")).unwrap();
    }
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))
            .unwrap(),
        0
    );
    db.execute_batch("PRAGMA user_version=99; CREATE TABLE keep_me(id INTEGER);")
        .unwrap();
    drop(db);
    assert!(Writer::open(&path.0).is_err());
    let db = Connection::open(&path.0).unwrap();
    assert!(db.prepare("SELECT * FROM keep_me").is_ok());
}

#[test]
fn replay_distinct_exited_leaders_through_both_tiers() {
    let path = Temp::new();
    let mut w = Writer::open(&path.0).unwrap();
    w.configure(enabled(false), false, false).unwrap();
    w.append(
        &[
            sample(1000, 96., 40.),
            sample(2000, 12., 97.),
            sample(3000, 23., 54.),
        ],
        &[],
    )
    .unwrap();
    drop(w);
    for (now, width) in [(HOUR + 20_000, 10_000), (DAY + 61_000, 60_000)] {
        let mut w = Writer::open(&path.0).unwrap();
        w.maintain(now).unwrap();
        w.maintain(now).unwrap();
        let rows = db::load(&w.db, "SELECT payload FROM buckets", []).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].resolution_ms, width);
        for (i, peak, at, label) in [(0, 96., 1000, "compiler"), (1, 97., 2000, "editor")] {
            let m = rows[0].metrics[i].as_ref().unwrap();
            assert_eq!((m.peak, m.peak_ms, m.valid_ms), (peak, at, 2001));
            assert_eq!(m.leaders[0].alias, label);
        }
    }
    let mut w = Writer::open(&path.0).unwrap();
    w.maintain(8 * DAY).unwrap();
    assert!(
        db::load(&w.db, "SELECT payload FROM buckets", [])
            .unwrap()
            .is_empty()
    );
}

#[test]
fn selected_range_never_includes_outside_peak_or_original_alias() {
    let path = Temp::new();
    let mut w = Writer::open(&path.0).unwrap();
    w.configure(enabled(true), false, false).unwrap();
    w.append(
        &[
            sample(1000, 99., 20.),
            sample(2000, 10., 55.),
            sample(11000, 20., 30.),
        ],
        &[],
    )
    .unwrap();
    let mut data = query(&path.0, 2000, 12000, false).unwrap();
    assert_eq!(data.buckets.len(), 2);
    data.redact_for_report(false);
    let json = serde_json::to_string(&data).unwrap();
    for marker in ["compiler", "other", "canary"] {
        assert!(!json.contains(marker));
    }
    w.maintain(HOUR + 30000).unwrap();
    let clipped = query(&path.0, 2000, 20000, false).unwrap();
    assert_eq!(clipped.buckets.len(), 1);
    assert_eq!(clipped.gaps[0].end_ms, 10000);
    assert!(
        !serde_json::to_string(&clipped)
            .unwrap()
            .contains("compiler")
    );
    assert!(query(&path.0, 2, 1, false).is_err());
    assert!(query(&path.0, 0, 8 * DAY, false).is_err());
}
