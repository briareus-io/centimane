//! Implementation of the `centimane` command-line tool.
//!
//! This library exists to serve the `centimane` binary and its examples. Its items are internal
//! and carry no stability guarantee.

mod git;
mod guidance;
mod plan_add;
mod plan_available;
mod plan_check;
mod plan_complete;
mod plan_context;
mod plan_depend;
mod plan_exchange;
mod plan_parallel;
mod plan_prepare;
mod plan_publish;
mod plan_read;
mod plan_retirement;
mod plan_start;

use anyhow::{Context, Result};
use plan_exchange::{
    AddRequest, CompleteRequest, DependRequest, ParallelRequest, RetirementRequest, StartRequest,
};
use plan_publish::{WriteOutcome, WriteStatus};
use serde_json::Value;
use std::io::Write;
use std::path::Path;

pub use guidance::run as run_guidance;
pub use plan_context::TextPresentation;
pub use plan_exchange::OutputMode;
pub use plan_exchange::{
    ensure_add_base, parse_add, parse_assessment_request, parse_available, parse_complete,
    parse_context, parse_context_request, parse_depend, parse_parallel, parse_prepare,
    parse_retirement, parse_scope, parse_start, parse_structure,
};

/// The command delivered its report, and any requested change was recorded or previewed.
pub const EXIT_SUCCESS: u8 = 0;
/// The command could not establish or deliver its result.
pub const EXIT_FAILURE: u8 = 1;
/// The invocation or request was unusable, or the requested change was rejected.
pub const EXIT_USAGE: u8 = 2;

/// A request that is well formed but unusable as given, such as an invalid write base.
#[derive(Debug)]
pub(crate) struct UsageError(pub(crate) &'static str);

impl std::fmt::Display for UsageError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for UsageError {}

pub fn assessment_failure_code(error: &anyhow::Error) -> u8 {
    if error.is::<UsageError>() {
        EXIT_USAGE
    } else {
        EXIT_FAILURE
    }
}

fn presentation(mode: OutputMode) -> TextPresentation {
    match mode {
        OutputMode::FullText => TextPresentation::Full,
        OutputMode::Json | OutputMode::Text => TextPresentation::Bounded,
    }
}

pub fn write_context_report(
    cwd: &Path,
    request: &Value,
    mode: OutputMode,
    output: &mut dyn Write,
) -> Result<()> {
    let acquired = plan_read::read_context(cwd, &request["input"]["record"])?;
    let report = plan_context::compile_context(acquired)?;
    plan_exchange::write_report(
        &report,
        mode.json(),
        |report| plan_context::format_context(report, presentation(mode)),
        output,
    )
}

/// Write a read-only Planning report. Only Context and Prepare Dispatch distinguish
/// `OutputMode::FullText`; the other operations render it as ordinary text.
pub fn write_assessment_report(
    cwd: &Path,
    request: &Value,
    mode: OutputMode,
    output: &mut dyn Write,
) -> Result<()> {
    let json = mode.json();
    match request["operation"].as_str() {
        Some("context") => write_context_report(cwd, request, mode, output),
        Some("available-work") => {
            let report = plan_available::assess_request(cwd, request)?;
            plan_exchange::write_report(&report, json, plan_available::format_available, output)
        }
        Some("plan-structure") => {
            let report = plan_check::assess_request(cwd, request)?;
            plan_exchange::write_report(&report, json, plan_check::format_structure, output)
        }
        Some("parallel-work") => {
            let request = ParallelRequest::from_normalized(request)?;
            let report = plan_parallel::assess(cwd, &request)?;
            plan_exchange::write_report(&report, json, plan_parallel::format_parallel, output)
        }
        Some("prepare-dispatch") => {
            let report = plan_prepare::assess_request(cwd, request)?;
            plan_exchange::write_report(
                &report,
                json,
                |report| plan_prepare::format_prepare(report, presentation(mode)),
                output,
            )
        }
        Some("attributed-scope") => {
            let report = plan_read::scope::assess_request(cwd, request)?;
            plan_exchange::write_report(&report, json, plan_read::scope::format_scope, output)
        }
        Some("retirement-preflight") => {
            let request = RetirementRequest::from_normalized(request)?;
            let report = plan_retirement::assess(cwd, &request)?;
            plan_exchange::write_report(&report, json, plan_retirement::format_retirement, output)
        }
        _ => anyhow::bail!("unsupported assessment operation"),
    }
}

pub fn write_start_report(
    cwd: &Path,
    request: &Value,
    dry_run: bool,
    json: bool,
    output: &mut dyn Write,
) -> Result<u8> {
    let outcome = plan_start::assess(cwd, &StartRequest::from_normalized(request)?, dry_run)?;
    deliver_write(
        &outcome,
        json,
        plan_start::format_start,
        "Native Start committed. Inspect the recorded effect before retrying",
        output,
    )
}

pub fn write_complete_report(
    cwd: &Path,
    request: &Value,
    dry_run: bool,
    json: bool,
    output: &mut dyn Write,
) -> Result<u8> {
    let outcome = plan_complete::assess(cwd, &CompleteRequest::from_normalized(request)?, dry_run)?;
    deliver_write(
        &outcome,
        json,
        plan_complete::format_complete,
        "Native Complete committed. Inspect the recorded effect before retrying",
        output,
    )
}

pub fn write_add_report(
    cwd: &Path,
    request: &Value,
    dry_run: bool,
    json: bool,
    output: &mut dyn Write,
) -> Result<u8> {
    let outcome = plan_add::assess(cwd, &AddRequest::from_normalized(request)?, dry_run)?;
    deliver_write(
        &outcome,
        json,
        plan_add::format_add,
        "Native Add committed. Inspect the record and reservation before retrying",
        output,
    )
}

/// Inspect a record's prerequisites and dependents, or preview or apply one change to its
/// `depends_on`. Inspection is read-only and exits successfully once its report is delivered.
pub fn write_depend_report(
    cwd: &Path,
    request: &Value,
    dry_run: bool,
    json: bool,
    output: &mut dyn Write,
) -> Result<u8> {
    let request = DependRequest::from_normalized(request)?;
    if request.inspects() {
        let report = plan_depend::inspect(cwd, &request)?;
        plan_exchange::write_report(&report, json, plan_depend::format_depend, output)?;
        return Ok(EXIT_SUCCESS);
    }
    let outcome = plan_depend::assess(cwd, &request, dry_run)?;
    deliver_write(
        &outcome,
        json,
        plan_depend::format_depend,
        "Native Depend committed. Inspect the record's depends_on before retrying",
        output,
    )
}

/// Deliver a guarded write's report and return its exit status. When the change committed, a
/// delivery failure carries `committed` so the caller inspects the effect before retrying.
fn deliver_write(
    outcome: &WriteOutcome,
    json: bool,
    format: fn(&Value) -> Result<String>,
    committed: &'static str,
    output: &mut dyn Write,
) -> Result<u8> {
    let delivered = plan_exchange::write_report(&outcome.report, json, format, output);
    if outcome.status == WriteStatus::Committed {
        delivered.context(committed)?;
    } else {
        delivered?;
    }
    Ok(if outcome.status == WriteStatus::Rejected {
        EXIT_USAGE
    } else {
        EXIT_SUCCESS
    })
}
