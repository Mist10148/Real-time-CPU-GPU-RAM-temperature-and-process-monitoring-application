use sentinel_store::{Bucket, Leader, Options, Writer, now_ms};
use std::{fs, process::Command};

#[test]
fn private_read_only_cli_and_non_overwriting_report() {
    let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let db = root.join("Sentinel/history.sqlite3");
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_sentinel"))
            .env("LOCALAPPDATA", &root)
            .args(args)
            .arg("--json")
            .output()
            .unwrap()
    };
    assert_eq!(invoke(&["history"]).status.code(), Some(4));
    assert!(!root.exists());
    for bad in ["0s", "8d", "50000000000000000000h", "1x", "-1h"] {
        assert_eq!(invoke(&["history", "--last", bad]).status.code(), Some(2));
    }
    assert_eq!(
        invoke(&["history", "--from", "2026-01-01T00:00:00Z"])
            .status
            .code(),
        Some(2)
    );
    let mut writer = Writer::open(&db).unwrap();
    writer
        .configure(
            Options {
                recording: true,
                names: true,
                budget: 128,
            },
            false,
            false,
        )
        .unwrap();
    let leader = Leader {
        alias: "private-id".into(),
        name: Some("canary.exe".into()),
        value: 43.,
    };
    let sample = Bucket::sample(
        now_ms() - 3000,
        std::array::from_fn(|_| (Some(48.), "ok".into())),
        [vec![leader], vec![]],
    );
    writer.append(&[sample], &[]).unwrap();
    for cmd in ["history", "incidents"] {
        let out = invoke(&[cmd, "--last", "15m"]);
        assert!(out.status.success());
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()["kind"],
            cmd
        );
    }
    let target = root.join("report.json");
    let args = ["report", "--output", target.to_str().unwrap()];
    assert!(invoke(&args).status.success());
    let text = fs::read_to_string(&target).unwrap();
    assert!(!text.contains("canary") && !text.contains("private-id"));
    assert_eq!(invoke(&args).status.code(), Some(5));
    assert_eq!(fs::read_to_string(&target).unwrap(), text);
    fs::remove_file(&target).unwrap();
    drop(writer);
    fs::remove_file(&db).unwrap();
    fs::remove_file(db.with_extension("lock")).unwrap();
    fs::remove_dir(root.join("Sentinel")).unwrap();
    fs::remove_dir(root).unwrap();
}
