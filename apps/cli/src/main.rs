use clap::{Parser, Subcommand, error::ErrorKind};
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
    /// Sample CPU and physical memory over one second
    Status,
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
