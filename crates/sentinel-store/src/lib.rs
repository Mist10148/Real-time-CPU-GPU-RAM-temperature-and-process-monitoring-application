//! Local history and read-only range queries.
mod query;
pub use query::*;
mod db;
pub use db::*;
mod model;
pub use model::*;
use std::path::PathBuf;

pub fn history_path() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    root.is_absolute()
        .then(|| root.join("Sentinel").join("history.sqlite3"))
}

pub fn now_ms() -> i64 {
    (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}

#[cfg(test)]
mod tests;
