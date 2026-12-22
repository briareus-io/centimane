use anyhow::{Context, Result, bail, ensure};
use centimane::{
    EXIT_FAILURE, EXIT_SUCCESS, EXIT_USAGE, OutputMode, assessment_failure_code, parse_add,
    parse_available, parse_complete, parse_context, parse_depend, parse_parallel, parse_prepare,
    parse_retirement, parse_scope, parse_start, parse_structure, write_add_report,
    write_assessment_report, write_complete_report, write_depend_report, write_start_report,
};
use std::env;
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

const GLOBAL_HELP: &str = "Usage: centimane [--help | --version] <command>

Commands:
  guidance      Check or list project guidance for an explicit target repository
  plan          Read Planning records and record observed lifecycle changes

Global options:
  --help        Show this help
  --version     Show the release version
";
const PLAN_HELP: &str = "Usage: centimane plan <subcommand>

Subcommands:
  available     Explain recorded prerequisites for Planned WorkItems
  check         Find structural conflicts and compare selected declared write scopes
  add           Preview or create a Planned WorkItem or Increment and reserve its ID
  complete      Record an established WorkItem or Increment outcome
  context       Return a WorkItem brief and its declared readings
  depend        Inspect or change a WorkItem or Increment's recorded prerequisites
  parallel      Suggest compatible batches using observed execution evidence
  prepare-dispatch  Assess a selected handoff and compile ready WorkItem contexts
  retirement-preflight  Check incoming references and recoverable final Git evidence
  scope         Trace attributed relationships between Planning and Product
  start         Record observed starts and applicable owning Increment transitions

Options:
  --help        Show this help
";
const CONTEXT_HELP: &str =
    "Usage: centimane plan context --bundle-id <bundle> --record <work-item> [--json | --full]
       centimane plan context --request <file|-> [--json | --full]

The text report keeps each WorkItem context near 24000 characters. It shows passages of up to
8192 bytes while the report fits and defers the rest with a native command that reads them. JSON
carries every passage.

Options:
  --bundle-id <bundle>   Registered Planning bundle (use --bundle-id=<id> if it starts with --)
  --record <work-item>   Planning ID or exact concept path beginning with /
  --request <file|->     Read a JSON request from a file or standard input
  --json                 Write the report as JSON
  --full                 Show every resolved passage in the text report
  --help                 Show this help
";

const AVAILABLE_HELP: &str =
    "Usage: centimane plan available --bundle-id <bundle> [--increment <record>] [--compact] [--json]
       centimane plan available --bundle-id <bundle> --record <work-item> [--json]
       centimane plan available --request <file|-> [--json]

Options:
  --bundle-id <bundle>   Registered Planning bundle (use --bundle-id=<id> if it starts with --)
  --increment <record>   Increment Planning ID or exact concept path beginning with /
  --compact             Report prerequisite dispositions and advisory planning estimates for placeholders
  --record <work-item>   Explain one Planned WorkItem selected by Planning ID or exact concept path
  --request <file|->     Read a JSON request from a file or standard input
  --json                Write the report as JSON
  --help                Show this help
";

const CHECK_HELP: &str =
    "Usage: centimane plan check --bundle-id <bundle> [--increment <record>]
                      [--repository <path>] [--json]
       centimane plan check --request <file|-> [--json]

Options:
  --bundle-id <bundle>   Registered Planning bundle (use --bundle-id=<id> if it starts with --)
  --increment <record>   Increment Planning ID or exact concept path beginning with /
  --repository <path>    Common root for declared write paths (relative to the invocation directory
                         or absolute). Omitting it leaves the comparison repository unknown.
  --request <file|->     Read a JSON request, including optional write-scope pairs and classifications
  --json                Write the report as JSON
  --help                Show this help
";

const PARALLEL_HELP: &str =
    "Usage: centimane plan parallel --bundle-id <bundle> --builders <positive-int>
                         [--increment <record>] [--alternatives <nonnegative-int>]
                         [--repository <path>] [--execution-file <file>] [--json]
       centimane plan parallel --request <file|-> [--json]

Options:
  --bundle-id <bundle>    Registered Planning bundle (use --bundle-id=<id> if it starts with --)
  --builders <count>      Number of free builder slots (at least one)
  --increment <record>    Increment Planning ID or exact concept path beginning with /
  --alternatives <count>  Maximum alternatives per group (default one)
  --repository <path>    Common root for declared write paths (relative to the invocation directory
                         or absolute). Defaults to the Git root owning Planning, when available.
  --execution-file <file> Read current execution observations as a JSON object
  --request <file|->      Read a compound JSON request from a file or standard input
  --json                  Write the report as JSON
  --help                  Show this help
";

const PREPARE_HELP: &str =
    "Usage: centimane plan prepare-dispatch --bundle-id <bundle> --record <work-item>
                                  [--record <work-item>]... [--execution-file <file>]
                                  [--json | --full]
       centimane plan prepare-dispatch --request <file|-> [--json | --full]

The text report bounds each ready item's context as plan context does. JSON carries every passage.

Options:
  --bundle-id <bundle>    Registered Planning bundle (use --bundle-id=<id> if it starts with --)
  --record <work-item>    Planning ID or exact concept path beginning with /, repeatable
  --execution-file <file> Read current execution observations as a JSON object
  --request <file|->      Read a compound JSON request from a file or standard input
  --json                  Write the report as JSON
  --full                  Show every resolved passage in the text report
  --help                  Show this help
";

const SCOPE_HELP: &str =
    "Usage: centimane plan scope --bundle-id <bundle> --direction <direction> --root <record> [--json]
       centimane plan scope --request <file|-> [--json]

Options:
  --bundle-id <bundle>    Registered Planning bundle (use --bundle-id=<id> if it starts with --)
  --direction <direction> work-item-to-product or design-to-planning
  --root <record>         WorkItem Planning ID or exact /path for work-item-to-product
                          Exact okf://<bundle>/<concept> for design-to-planning
  --request <file|->      Read a JSON request from a file or standard input
  --json                  Write the report as JSON
  --help                  Show this help
";

const RETIREMENT_HELP: &str =
    "Usage: centimane plan retirement-preflight --bundle-id <bundle> --record <record>
                                     --repository <directory> --final-file <path>
                                     [--revision <commit> --baseline-path <path>] [--json]
       centimane plan retirement-preflight --request <file|-> [--json]

Options:
  --bundle-id <bundle>      Registered Planning bundle for the incoming-reference check
  --record <record>         Issued Planning ID or exact concept path beginning with /
  --repository <directory>  Owning Git worktree root
  --final-file <path>       Repository-relative path of the designated final file
  --revision <commit>       Full local commit ID of the recovery baseline
  --baseline-path <path>    File path relative to the repository root at that commit
  --request <file|->        Read a JSON request from a file or standard input
  --json                    Write the report as JSON
  --help                    Show this help

Use --option=value when a value starts with --.
";

const START_HELP: &str =
    "Usage: centimane plan start --bundle-id <bundle> --record <record> --started-by <identity>
                       --evidence <locator> --progress-file <file> [--expect <base>] [--dry-run] [--json]
       centimane plan start --bundle-id <bundle> --starts-file <file> [--expect <base>] [--dry-run] [--json]
       centimane plan start --request <file|-> [--dry-run] [--json]

Options:
  --bundle-id <bundle>   Registered Planning bundle (use --bundle-id=<id> if it starts with --)
  --record <record>      Planning ID or exact concept path beginning with /
  --started-by <id>      Actual actor who confirmed the start
  --evidence <locator>   Recoverable evidence of the start
  --progress-file <file> UTF-8 Markdown describing the observed start
  --starts-file <file>   JSON array of per-record start observations
  --expect <base>        Checked Planning write base, required when applying from flags
  --request <file|->     JSON request from a file or standard input, with input.base when applying
  --dry-run              Preview the transitions and report their checked base
  --json                 Write the report as JSON
  --help                 Show this help
";

const COMPLETE_HELP: &str =
    "Usage: centimane plan complete --bundle-id <bundle> --record <record> --outcome-file <file>
                          --evidence <locator> [--evidence <locator>]... [--expect <base>]
                          [--dry-run] [--json]
       centimane plan complete --request <file|-> [--dry-run] [--json]

Options:
  --bundle-id <bundle>   Registered Planning bundle (use --bundle-id=<id> if it starts with --)
  --record <record>      Planning ID or exact concept path beginning with /
  --outcome-file <file>  UTF-8 Markdown describing the checked outcome
  --evidence <locator>   File relative to the Git root owning Planning, or a qualified record
                         in the selected Planning bundle (repeatable)
  --expect <base>        Checked Planning write base, required when applying from flags
  --request <file|->     JSON request from a file or standard input, with input.base when applying
  --dry-run              Preview the transition and report its checked base
  --json                 Write the report as JSON
  --help                 Show this help
";

const ADD_HELP: &str =
    "Usage: centimane plan add --bundle-id <bundle> --kind <work-item|increment> --title <title>
       --slug <slug> --body-file <file> [--parent <increment>] [--planning-id <id>]
       [--specification <qualified-ref>]... [--depends-on <record>]... [--wave <positive-int>]
       [--write-resource <resource>]... [--read-only] [--reading-file <file>]
       [--outcome <text> --integration-check <text>] [--expect <base>] [--dry-run] [--json]
       centimane plan add --request <file|-> [--dry-run] [--json]

Options:
  --bundle-id <bundle>       Registered Planning bundle
  --parent <increment>       Owning Increment ID or exact concept path (required for WorkItem)
  --planning-id <id>         Required for Increment preview and all applies
  --specification <ref>      Qualified OKF Specification reference (repeatable)
  --depends-on <record>      Prerequisite ID or exact concept path (repeatable)
  --wave <positive-int>      WorkItem wave for coordination within its owner
  --write-resource <resource>  Assessed WorkItem write resource (repeatable)
  --read-only                Declare assessed WorkItem writes as empty
  --reading-file <file>      JSON array of ordered WorkItem reading declarations
  --outcome <text>           Intended combined outcome for an Increment
  --integration-check <text> Check for the Increment outcome
  --expect <base>            Checked base from preview (required to apply)
  --dry-run                  Preview the proposed record and ID without publishing
  --request <file|->         Read the JSON request from a file or standard input
  --json                     Write the report as JSON
  --help                     Show this help
";

const DEPEND_HELP: &str =
    "Usage: centimane plan depend --bundle-id <bundle> --record <record> [--json]
       centimane plan depend --bundle-id <bundle> --record <record> [--add <record>]...
                            [--remove <record>]... [--expect <base>] [--dry-run] [--json]
       centimane plan depend --request <file|-> [--dry-run] [--json]

Without --add or --remove, report the record's own and inherited prerequisites and the records
that wait on it. Otherwise change its depends_on in one guarded edit.

Options:
  --bundle-id <bundle>   Registered Planning bundle (use --bundle-id=<id> if it starts with --)
  --record <record>      WorkItem or Increment Planning ID or exact concept path beginning with /
  --add <record>         Prerequisite to add, by Planning ID or exact concept path (repeatable)
  --remove <record>      Prerequisite to remove, by Planning ID or exact concept path (repeatable)
  --expect <base>        Checked base from preview (required to apply a change)
  --dry-run              Preview the change and report its checked base
  --request <file|->     Read the JSON request from a file or standard input
  --json                 Write the report as JSON
  --help                 Show this help
";

#[derive(Clone, Copy)]
enum PlanOperation {
    Add,
    Context,
    Depend,
    Available,
    Check,
    Complete,
    Parallel,
    PrepareDispatch,
    RetirementPreflight,
    Scope,
    Start,
}

impl PlanOperation {
    fn help(self) -> &'static str {
        match self {
            Self::Add => ADD_HELP,
            Self::Context => CONTEXT_HELP,
            Self::Depend => DEPEND_HELP,
            Self::Available => AVAILABLE_HELP,
            Self::Check => CHECK_HELP,
            Self::Complete => COMPLETE_HELP,
            Self::Parallel => PARALLEL_HELP,
            Self::PrepareDispatch => PREPARE_HELP,
            Self::RetirementPreflight => RETIREMENT_HELP,
            Self::Scope => SCOPE_HELP,
            Self::Start => START_HELP,
        }
    }

    fn command(self) -> &'static str {
        match self {
            Self::Add => "plan add",
            Self::Context => "plan context",
            Self::Depend => "plan depend",
            Self::Available => "plan available",
            Self::Check => "plan check",
            Self::Complete => "plan complete",
            Self::Parallel => "plan parallel",
            Self::PrepareDispatch => "plan prepare-dispatch",
            Self::RetirementPreflight => "plan retirement-preflight",
            Self::Scope => "plan scope",
            Self::Start => "plan start",
        }
    }

    fn parse(self, args: &[OsString], stdin: &mut dyn Read, cwd: &Path) -> Result<PlanRequest> {
        let mode = |json| {
            if json {
                OutputMode::Json
            } else {
                OutputMode::Text
            }
        };
        let write = |(request, json, dry_run)| PlanRequest {
            request,
            mode: mode(json),
            dry_run,
        };
        let assessment = |(request, json)| PlanRequest {
            request,
            mode: mode(json),
            dry_run: false,
        };
        let presented = |(request, mode)| PlanRequest {
            request,
            mode,
            dry_run: false,
        };
        match self {
            Self::Add => parse_add(args, stdin, cwd).map(write),
            Self::Complete => parse_complete(args, stdin, cwd).map(write),
            Self::Start => parse_start(args, stdin, cwd).map(write),
            Self::Depend => parse_depend(args, stdin, cwd).map(write),
            Self::Context => parse_context(args, stdin, cwd).map(presented),
            Self::Available => parse_available(args, stdin, cwd).map(assessment),
            Self::Check => parse_structure(args, stdin, cwd).map(assessment),
            Self::Parallel => parse_parallel(args, stdin, cwd).map(assessment),
            Self::PrepareDispatch => parse_prepare(args, stdin, cwd).map(presented),
            Self::RetirementPreflight => parse_retirement(args, stdin, cwd).map(assessment),
            Self::Scope => parse_scope(args, stdin, cwd).map(assessment),
        }
    }
}

/// A normalized plan request and its output options. Only Add, Complete, Depend and Start
/// preview, and only Context and Prepare Dispatch accept `--full`.
struct PlanRequest {
    request: serde_json::Value,
    mode: OutputMode,
    dry_run: bool,
}

enum Invocation {
    Help,
    PlanHelp,
    PlanOperationHelp(PlanOperation),
    Version,
    Guidance(Vec<OsString>),
    PlanOperation(PlanOperation, Vec<OsString>),
}

fn parse_invocation(mut args: impl Iterator<Item = OsString>) -> Result<Invocation> {
    let Some(command) = args.next() else {
        bail!("missing command\n\n{GLOBAL_HELP}");
    };
    let invocation = match command.to_str() {
        Some("--help") => Invocation::Help,
        Some("--version") => Invocation::Version,
        Some("plan") => return parse_plan_args(args),
        Some("guidance") => return Ok(Invocation::Guidance(args.collect())),
        _ => bail!("unknown command or global option {command:?}"),
    };
    if let Some(extra) = args.next() {
        bail!("unexpected argument {extra:?} after {command:?}");
    }
    Ok(invocation)
}

fn parse_plan_args(mut args: impl Iterator<Item = OsString>) -> Result<Invocation> {
    match args.next() {
        Some(option) if option == "--help" => {
            ensure!(
                args.next().is_none(),
                "unexpected arguments after plan --help"
            );
            Ok(Invocation::PlanHelp)
        }
        Some(subcommand) => {
            let operation = match subcommand.to_str() {
                Some("add") => PlanOperation::Add,
                Some("context") => PlanOperation::Context,
                Some("depend") => PlanOperation::Depend,
                Some("available") => PlanOperation::Available,
                Some("check") => PlanOperation::Check,
                Some("complete") => PlanOperation::Complete,
                Some("parallel") => PlanOperation::Parallel,
                Some("prepare-dispatch") => PlanOperation::PrepareDispatch,
                Some("retirement-preflight") => PlanOperation::RetirementPreflight,
                Some("scope") => PlanOperation::Scope,
                Some("start") => PlanOperation::Start,
                _ => bail!("unknown plan subcommand or option {subcommand:?}"),
            };
            let args: Vec<_> = args.collect();
            if args.len() == 1 && args[0] == "--help" {
                Ok(Invocation::PlanOperationHelp(operation))
            } else {
                Ok(Invocation::PlanOperation(operation, args))
            }
        }
        None => bail!("missing plan subcommand\n\n{PLAN_HELP}"),
    }
}

fn report(error: anyhow::Error, exit: u8) -> ExitCode {
    eprintln!("centimane: {error:#}");
    ExitCode::from(exit)
}

fn stdout(text: &str) -> ExitCode {
    let mut output = io::stdout().lock();
    match output
        .write_all(text.as_bytes())
        .and_then(|()| output.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => report(
            anyhow::Error::new(error).context("cannot write standard output"),
            EXIT_FAILURE,
        ),
    }
}

fn run_plan(operation: PlanOperation, args: &[OsString]) -> ExitCode {
    let cwd = match env::current_dir().context("cannot resolve invocation directory") {
        Ok(cwd) => cwd,
        Err(error) => return report(error, EXIT_FAILURE),
    };
    let PlanRequest {
        request,
        mode,
        dry_run,
    } = match operation.parse(args, &mut io::stdin().lock(), &cwd) {
        Ok(parsed) => parsed,
        Err(error) => return report(error, EXIT_USAGE),
    };
    let json = mode.json();
    let mut output = io::stdout().lock();
    let delivered = match operation {
        PlanOperation::Add => write_add_report(&cwd, &request, dry_run, json, &mut output),
        PlanOperation::Start => write_start_report(&cwd, &request, dry_run, json, &mut output),
        PlanOperation::Complete => {
            write_complete_report(&cwd, &request, dry_run, json, &mut output)
        }
        PlanOperation::Depend => write_depend_report(&cwd, &request, dry_run, json, &mut output),
        PlanOperation::Context
        | PlanOperation::Available
        | PlanOperation::Check
        | PlanOperation::Parallel
        | PlanOperation::PrepareDispatch
        | PlanOperation::RetirementPreflight
        | PlanOperation::Scope => {
            write_assessment_report(&cwd, &request, mode, &mut output).map(|()| EXIT_SUCCESS)
        }
    };
    match delivered {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            let status = assessment_failure_code(&error);
            report(error.context(operation.command()), status)
        }
    }
}

fn main() -> ExitCode {
    match parse_invocation(env::args_os().skip(1)) {
        Ok(Invocation::Help) => stdout(GLOBAL_HELP),
        Ok(Invocation::PlanHelp) => stdout(PLAN_HELP),
        Ok(Invocation::PlanOperationHelp(operation)) => stdout(operation.help()),
        Ok(Invocation::Version) => stdout(concat!("centimane ", env!("CARGO_PKG_VERSION"), "\n")),
        Ok(Invocation::Guidance(args)) => {
            let mut output = io::stdout().lock();
            match centimane::run_guidance(&args, &mut output) {
                Ok(code) => ExitCode::from(code),
                Err(error) => report(error, EXIT_FAILURE),
            }
        }
        Ok(Invocation::PlanOperation(operation, args)) => run_plan(operation, &args),
        Err(error) => report(error, EXIT_USAGE),
    }
}
