use clap::{Parser, Subcommand, error::ErrorKind};
mod history;
use sentinel_core::Reading;
use sentinel_windows::Sampler;
use serde_json::json;
use std::{process::ExitCode, thread, time::Duration};

#[derive(Parser)]
#[command(
    name = "sentinel",
    version,
    about = "Inspect this computer without recording history"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// Emit a versioned JSON document
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Inspect committed samples in a selected interval
    History(history::Range),
    /// Show recorded pressure incidents overlapping the interval
    Incidents(history::Range),
    /// Write a new JSON report without replacing an existing file
    Report {
        #[command(flatten)]
        range: history::Range,
        #[arg(long)]
        output: std::path::PathBuf,
        #[arg(long)]
        include_names: bool,
    },
    /// Sample CPU and physical memory over one second
    Status,
    /// List current process basenames, CPU usage and working sets
    Processes {
        #[arg(long, value_enum, default_value = "cpu")]
        sort: Sort,
        #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u32).range(1..=1000))]
        limit: u32,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Sort {
    Cpu,
    Memory,
    Name,
    Pid,
}

fn error(json_mode: bool, code: u8, message: &str, hint: &str) -> ExitCode {
    if json_mode {
        eprintln!(
            "{}",
            json!({"schema_version":1,"kind":"error","code":code,"message":message,"hint":hint})
        );
    } else {
        eprintln!("{message} {hint}");
    }
    ExitCode::from(code)
}

fn percent(reading: &Reading<f64>) -> String {
    match reading.value {
        Some(value) => format!("{value:.1}%"),
        None => format!("Unavailable ({:?})", reading.quality),
    }
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            e.exit()
        }
        Err(_) if std::env::args_os().any(|v| v == "--json") => {
            return error(true, 2, "Invalid arguments", "Run sentinel --help");
        }
        Err(e) => e.exit(),
    };
    match cli.command {
        Command::History(range) => return history::run(range, cli.json, false, None),
        Command::Incidents(range) => return history::run(range, cli.json, true, None),
        Command::Report {
            range,
            output,
            include_names,
        } => return history::run(range, cli.json, false, Some((output, include_names))),
        Command::Processes { sort, limit } => {
            let mut sampler = sentinel_windows::processes::ProcessSampler::default();
            let _ = sampler.sample();
            thread::sleep(Duration::from_secs(1));
            let Ok(mut rows) = sampler.sample() else {
                return error(
                    cli.json,
                    3,
                    "Process list unavailable",
                    "Retry as the current user",
                );
            };
            rows.sort_by(|a, b| {
                match sort {
                    Sort::Cpu => b
                        .cpu
                        .value
                        .partial_cmp(&a.cpu.value)
                        .unwrap_or(std::cmp::Ordering::Equal),
                    Sort::Memory => b.working_set.value.cmp(&a.working_set.value),
                    Sort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    Sort::Pid => a.pid.cmp(&b.pid),
                }
                .then(a.pid.cmp(&b.pid))
            });
            rows.truncate(limit as usize);
            if cli.json {
                println!(
                    "{}",
                    json!({"schema_version":1,"kind":"processes","observed_at":time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap(),"processes":rows})
                );
            } else {
                println!("PID\tCPU\tWorking set\tName");
                for row in rows {
                    let memory = row.working_set.value.map_or_else(
                        || format!("{:?}", row.working_set.quality),
                        |v| format!("{:.1} MiB", v as f64 / 1048576.0),
                    );
                    println!(
                        "{}\t{}\t{}\t{}",
                        row.pid,
                        percent(&row.cpu),
                        memory,
                        row.name.escape_default()
                    );
                }
            }
        }
        Command::Status => {
            let mut sampler = Sampler::default();
            sampler.sample();
            thread::sleep(Duration::from_secs(1));
            let data = sampler.sample();
            if data.cpu.value.is_none() && data.memory.value.is_none() {
                return error(
                    cli.json,
                    3,
                    "Counters unavailable",
                    "Retry after Windows resumes",
                );
            }
            if cli.json {
                println!("{}", json!(data));
            } else {
                println!(
                    "{}\nCPU     {}\nMemory  {}",
                    data.observed_at,
                    percent(&data.cpu),
                    percent(&data.memory)
                );
            }
        }
    }
    ExitCode::SUCCESS
}
