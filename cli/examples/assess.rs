use anyhow::{Context, Result, bail};
use centimane::{
    OutputMode, assessment_failure_code, ensure_add_base, parse_assessment_request,
    write_add_report, write_assessment_report, write_complete_report, write_start_report,
};
use serde_json::Value;
use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

fn read_request() -> Result<(Value, bool)> {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        bail!("usage: assess <request-file> [--dry-run]");
    };
    let dry_run = match args.next() {
        None => false,
        Some(option) if option == "--dry-run" && args.next().is_none() => true,
        _ => bail!("usage: assess <request-file> [--dry-run]"),
    };
    let path = PathBuf::from(path);
    let bytes = fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let request = parse_assessment_request(&bytes)?;
    let add = request["operation"] == "add";
    let write = matches!(
        request["operation"].as_str(),
        Some("add" | "start" | "complete")
    );
    if dry_run && !write {
        bail!("--dry-run is only available for add, start and complete");
    }
    if add {
        ensure_add_base(&request, dry_run)?;
    } else if write && !dry_run && request["input"].get("base").is_none() {
        bail!(
            "plan {} apply requires a checked write base",
            request["operation"].as_str().unwrap_or_default()
        );
    }
    Ok((request, dry_run))
}

fn main() -> ExitCode {
    let (request, dry_run) = match read_request() {
        Ok(request) => request,
        Err(error) => {
            eprintln!("assess: {error:#}");
            return ExitCode::from(2);
        }
    };
    let result = env::current_dir()
        .context("cannot resolve invocation directory")
        .and_then(|cwd| {
            let mut stdout = io::stdout().lock();
            match request["operation"].as_str() {
                Some("add") => write_add_report(&cwd, &request, dry_run, true, &mut stdout),
                Some("start") => write_start_report(&cwd, &request, dry_run, true, &mut stdout),
                Some("complete") => {
                    write_complete_report(&cwd, &request, dry_run, true, &mut stdout)
                }
                _ => write_assessment_report(&cwd, &request, OutputMode::Json, &mut stdout)
                    .map(|()| 0),
            }
        });
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("assess: {error:#}");
            ExitCode::from(assessment_failure_code(&error))
        }
    }
}
