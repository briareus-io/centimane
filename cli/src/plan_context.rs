use crate::plan_read::{GapCode, SelectionStatus};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::fmt::{Display, Formatter, Write};

#[derive(Deserialize)]
struct Scope<'a> {
    #[serde(borrow)]
    requested: Vec<Bundle<'a>>,
    #[serde(borrow)]
    examined: Vec<Bundle<'a>>,
    #[serde(borrow)]
    unavailable: Vec<UnavailableBundle<'a>>,
    complete: bool,
}

#[derive(Deserialize)]
struct Bundle<'a> {
    bundle: &'a str,
    working_tree: Option<bool>,
    revision: Option<&'a str>,
}

impl Bundle<'_> {
    fn version(&self) -> Option<&str> {
        match (self.working_tree, self.revision) {
            (Some(true), None) => Some("working tree"),
            (None, revision) => revision,
            _ => None,
        }
    }
}

#[derive(Deserialize)]
struct UnavailableBundle<'a> {
    #[serde(flatten, borrow)]
    source: Bundle<'a>,
    reason: &'a str,
}

#[derive(Deserialize)]
struct Identity<'a> {
    bundle: &'a str,
    id: &'a str,
}

impl Display for Identity<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "okf://{}{}", self.bundle, self.id)
    }
}

#[derive(Deserialize)]
struct Selection<'a> {
    #[serde(borrow)]
    selector: Selector<'a>,
    status: SelectionStatus,
    #[serde(borrow)]
    record: Option<Identity<'a>>,
    planning_id: Option<&'a str>,
    reason: Option<&'a str>,
    #[serde(default, borrow)]
    matches: Vec<Identity<'a>>,
}

#[derive(Deserialize)]
struct Selector<'a> {
    bundle: &'a str,
    planning_id: Option<&'a str>,
    id: Option<&'a str>,
}

#[derive(Deserialize)]
struct Brief<'a> {
    body: &'a str,
    #[serde(borrow)]
    specifications: Vec<Identity<'a>>,
    #[serde(borrow)]
    prerequisites: Vec<Prerequisite<'a>>,
    #[serde(borrow)]
    write_resources: Option<Vec<&'a str>>,
    #[serde(default, borrow)]
    findings: Vec<Finding<'a>>,
}

#[derive(Deserialize)]
struct Prerequisite<'a> {
    #[serde(borrow)]
    record: Identity<'a>,
    planning_id: Option<&'a str>,
    disposition: &'a str,
    reason: &'a str,
    #[serde(borrow)]
    inherited_from: Option<Identity<'a>>,
}

#[derive(Deserialize)]
struct Finding<'a> {
    code: &'a str,
    reason: &'a str,
    #[serde(borrow)]
    record: Option<Identity<'a>>,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
enum Passage<'a> {
    Delivered {
        #[serde(borrow)]
        source: PassageSource<'a>,
        text: &'a str,
    },
    Unavailable {
        code: &'a str,
        reason: &'a str,
    },
}

#[derive(Deserialize)]
struct PassageSource<'a> {
    #[serde(flatten, borrow)]
    bundle: Bundle<'a>,
    id: &'a str,
}

impl PassageSource<'_> {
    fn same_version(&self, other: &PassageSource<'_>) -> bool {
        self.bundle.bundle == other.bundle.bundle
            && self.id == other.id
            && self.bundle.working_tree == other.bundle.working_tree
            && self.bundle.revision == other.bundle.revision
    }
}

pub fn compile_context(mut acquired: Value) -> Result<Value> {
    let mut scope = acquired
        .get_mut("scope")
        .context("missing acquired scope")?
        .take();
    ensure!(scope.is_object(), "acquired scope must be an object");
    Scope::deserialize(&scope).context("invalid acquired context scope")?;
    let selection = acquired
        .get_mut("selection")
        .context("missing acquired selection")?
        .take();
    let selected = Selection::deserialize(&selection).context("invalid acquired selection")?;
    ensure!(
        selected.selector.planning_id.is_some() ^ selected.selector.id.is_some(),
        "acquired selection must have one selector"
    );
    let resolved = selected.status == SelectionStatus::Resolved;
    if resolved {
        ensure!(
            selected.record.is_some(),
            "resolved selection has no record"
        );
    } else {
        ensure!(
            selected.reason.is_some(),
            "unresolved selection has no reason"
        );
    }
    let mut result = json!({ "selection": selection });

    // Only a verified Planning selection can contribute a brief or a declaration.
    if resolved {
        let brief = acquired
            .get_mut("brief")
            .context("missing acquired WorkItem brief")?
            .take();
        Brief::deserialize(&brief).context("invalid acquired WorkItem brief")?;
        let entries = acquired
            .get_mut("reading")
            .map(|reading| {
                reading
                    .as_array_mut()
                    .context("invalid acquired reading list")
            })
            .transpose()?;
        let mut readings = Vec::new();
        let reading_status = if let Some(entries) = entries {
            for entry in entries {
                readings.push(compile_reading(entry)?);
            }
            if readings.iter().any(|row| row["status"] == "unavailable") {
                scope["complete"] = Value::Bool(false);
                "incomplete"
            } else {
                "complete"
            }
        } else {
            "undeclared"
        };
        result["context"] = json!({
            "brief": brief,
            "reading_status": reading_status,
            "reading": readings
        });
    }
    Ok(json!({ "operation": "context", "scope": scope, "result": result }))
}

fn compile_reading(entry: &mut Value) -> Result<Value> {
    let malformed = match entry.get("malformed") {
        None => false,
        Some(Value::Bool(true)) => true,
        Some(_) => bail!("acquired malformed reading marker must be true"),
    };
    ensure!(
        malformed != entry.get("passage").is_some(),
        "acquired reading must have exactly one passage or malformed marker"
    );
    let declared = entry
        .get_mut("declared")
        .context("acquired reading has no declaration")?;
    let mut row = Map::new();
    for key in ["concept", "heading", "purpose"] {
        if let Some(value) = declared.get_mut(key) {
            row.insert(key.to_owned(), value.take());
        }
    }
    let mut row = Value::Object(row);
    if let Some(passage) = entry.get_mut("passage") {
        ensure!(
            row["concept"]
                .as_str()
                .is_some_and(|value| value.starts_with("okf://"))
                && nonblank(&row["purpose"])
                && row.get("heading").is_none_or(|heading| {
                    heading
                        .as_array()
                        .is_some_and(|path| !path.is_empty() && path.iter().all(nonblank))
                }),
            "acquired passage has no usable declaration"
        );
        let status = Passage::deserialize(&*passage).context("invalid acquired passage")?;
        let fields = match status {
            Passage::Delivered { source, .. } => {
                ensure!(
                    source.bundle.version().is_some(),
                    "passage has no examined version"
                );
                ensure!(
                    row["concept"] == format!("okf://{}{}", source.bundle.bundle, source.id),
                    "delivered passage does not match its declared source"
                );
                ["source", "text"]
            }
            Passage::Unavailable { .. } => ["code", "reason"],
        };
        let passage = passage
            .as_object_mut()
            .context("acquired passage must be an object")?;
        for field in ["status"].into_iter().chain(fields) {
            let value = passage
                .remove(field)
                .with_context(|| format!("acquired passage has no {field:?}"))?;
            row[field] = value;
        }
    } else {
        row["status"] = json!("unavailable");
        row["code"] = json!(GapCode::MalformedReading);
        row["reason"] = json!(
            "Reading must be an ordered list of qualified concepts with nonblank purposes and, where supplied, full heading paths."
        );
    }
    Ok(row)
}

fn nonblank(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !text.trim().is_empty())
}

/// Largest passage, in UTF-8 bytes of its JSON `text`, that the bounded text report shows inline.
pub(crate) const PASSAGE_LIMIT: usize = 8192;
/// Target size, in characters (Unicode scalar values), of one complete bounded WorkItem context
/// text report. Passages are shown only while the whole report stays within it.
pub(crate) const REPORT_TARGET: usize = 24000;

/// How the readable report presents resolved passages. JSON output is unaffected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextPresentation {
    /// Show passages within the passage and report limits; defer the rest whole.
    Bounded,
    /// Show every resolved passage inline (`--full`).
    Full,
}

/// Why a resolved passage is not shown in the bounded report.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Deferral {
    PassageLimit,
    ReportLimit,
}

/// The presentation outcome of one declaration, in authored order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    Inline,
    Deferred(Deferral),
    /// Repeats the passage of the earlier row with this zero-based index.
    Repeats(usize),
    Unavailable,
}

struct Reading<'a> {
    row: &'a Value,
    locator: String,
    selection: String,
    passage: Passage<'a>,
    shown: Shown,
}

/// Resolve a repeat to the outcome of the row it repeats.
fn resolved(readings: &[Reading<'_>], index: usize) -> Shown {
    match readings[index].shown {
        Shown::Repeats(earlier) => readings[earlier].shown,
        shown => shown,
    }
}

/// Read the rows in authored order, marking repeats of an earlier delivered selection.
/// Every other delivered passage starts deferred: by the passage limit or, provisionally,
/// by the report limit.
fn read_readings(rows: &[Value]) -> Result<Vec<Reading<'_>>> {
    let mut readings: Vec<Reading<'_>> = Vec::with_capacity(rows.len());
    for row in rows {
        let passage = Passage::deserialize(row).context("invalid reading outcome")?;
        let shown = match &passage {
            Passage::Unavailable { .. } => Shown::Unavailable,
            Passage::Delivered { source, text } => {
                let earlier = readings.iter().position(|earlier| {
                    matches!(&earlier.passage, Passage::Delivered { source: seen, text: seen_text }
                        if seen.same_version(source)
                            && earlier.row.get("heading") == row.get("heading")
                            && seen_text == text)
                });
                match earlier {
                    Some(earlier) => Shown::Repeats(earlier),
                    None if text.len() > PASSAGE_LIMIT => Shown::Deferred(Deferral::PassageLimit),
                    None => Shown::Deferred(Deferral::ReportLimit),
                }
            }
        };
        readings.push(Reading {
            row,
            locator: row
                .get("concept")
                .map(display_field)
                .unwrap_or_else(|| "Reading without a concept locator".to_owned()),
            selection: match row.get("heading") {
                None => "whole body".to_owned(),
                Some(heading) => match heading.as_array() {
                    Some(path) if !path.is_empty() => path
                        .iter()
                        .map(display_field)
                        .collect::<Vec<_>>()
                        .join(" / "),
                    _ => display_field(heading),
                },
            },
            passage,
            shown,
        });
    }
    Ok(readings)
}

/// The parts of a resolved WorkItem context that do not depend on the presentation.
struct Frame<'a> {
    /// Report heading, scope and WorkItem identity.
    head: String,
    /// Brief, Specifications, prerequisites, write resources and brief findings.
    brief: String,
    work_item: &'a str,
    status: &'a str,
    presentation: TextPresentation,
}

pub fn format_context(report: &Value, presentation: TextPresentation) -> Result<String> {
    let scope = Scope::deserialize(&report["scope"]).context("invalid context scope")?;
    let selection = Selection::deserialize(&report["result"]["selection"])
        .context("invalid context selection")?;
    let selector = selection.selector;
    let requested = selector
        .planning_id
        .or(selector.id)
        .context("missing WorkItem selector")?;
    let mut head = String::new();
    writeln!(
        head,
        "WorkItem context for {} · {requested}",
        selector.bundle
    )?;
    writeln!(
        head,
        "Scope {}",
        if scope.complete {
            "complete"
        } else {
            "incomplete"
        }
    )?;
    format_scope(&mut head, scope)?;

    if selection.status != SelectionStatus::Resolved {
        let status = selection.status.as_str();
        let reason = selection
            .reason
            .context("unresolved selection has no reason")?;
        writeln!(head, "\nSelection {status} · {reason}")?;
        for matched in selection.matches {
            writeln!(head, "- {matched}")?;
        }
        writeln!(
            head,
            "\nEnd of WorkItem context for {requested} · selection {status}"
        )?;
        return Ok(head);
    }

    let record = selection
        .record
        .context("resolved selection has no record")?;
    write!(head, "\nWorkItem {record}")?;
    if let Some(id) = selection.planning_id {
        write!(head, " · {id}")?;
    }
    writeln!(head)?;
    let context = &report["result"]["context"];
    let mut brief = String::new();
    format_brief(
        &mut brief,
        Brief::deserialize(&context["brief"]).context("invalid WorkItem brief")?,
    )?;
    let frame = Frame {
        head,
        brief,
        work_item: selection.planning_id.unwrap_or(requested),
        status: context["reading_status"]
            .as_str()
            .context("missing reading status")?,
        presentation,
    };
    let mut readings = read_readings(
        context["reading"]
            .as_array()
            .context("invalid reading rows")?,
    )?;

    let candidates: Vec<usize> = (0..readings.len())
        .filter(|&index| match readings[index].shown {
            Shown::Deferred(Deferral::ReportLimit) => true,
            Shown::Deferred(Deferral::PassageLimit) => presentation == TextPresentation::Full,
            _ => false,
        })
        .collect();
    if presentation == TextPresentation::Full {
        for index in candidates {
            readings[index].shown = Shown::Inline;
        }
        return render_context(&frame, &readings, false);
    }

    // Everything except the passages is always shown. Add passages in authored order while the
    // complete report stays within the target; a later short passage can still fit.
    let frame_only = render_context(&frame, &readings, false)?;
    if frame_only.chars().count() >= REPORT_TARGET {
        // No passage is shown. A passage over the passage limit keeps that reason: relabeling it
        // would shorten the report measured above, which could then fall below the target.
        return render_context(&frame, &readings, true);
    }
    for index in candidates {
        readings[index].shown = Shown::Inline;
        if render_context(&frame, &readings, false)?.chars().count() > REPORT_TARGET {
            readings[index].shown = Shown::Deferred(Deferral::ReportLimit);
        }
    }
    render_context(&frame, &readings, false)
}

/// Render a resolved WorkItem context with the given passage outcomes. `over_limit` notes that the
/// report without passages already reaches the report target.
fn render_context(frame: &Frame<'_>, readings: &[Reading<'_>], over_limit: bool) -> Result<String> {
    let outcomes: Vec<Shown> = (0..readings.len())
        .map(|index| resolved(readings, index))
        .collect();
    let count = |test: fn(&Shown) -> bool| outcomes.iter().filter(|shown| test(shown)).count();
    let inline = count(|shown| *shown == Shown::Inline);
    let deferred = count(|shown| matches!(shown, Shown::Deferred(_)));
    let unavailable = count(|shown| *shown == Shown::Unavailable);
    let inline_bytes: usize = readings
        .iter()
        .filter(|reading| reading.shown == Shown::Inline)
        .map(|reading| match reading.passage {
            Passage::Delivered { text, .. } => text.len(),
            Passage::Unavailable { .. } => 0,
        })
        .sum();

    let mut output = frame.head.clone();
    writeln!(
        output,
        "\nReading {} for {} · {} declared · {} resolved · {unavailable} unavailable",
        frame.status,
        frame.work_item,
        readings.len(),
        readings.len() - unavailable
    )?;
    write!(
        output,
        "Text shows {inline} {} inline ({inline_bytes} bytes) and defers {deferred}",
        if inline == 1 { "reading" } else { "readings" }
    )?;
    match frame.presentation {
        TextPresentation::Bounded => write!(
            output,
            " · passage limit {PASSAGE_LIMIT} bytes · report target {REPORT_TARGET} characters"
        )?,
        TextPresentation::Full => write!(output, " · passage limits off (--full)")?,
    }
    writeln!(output)?;
    if over_limit {
        writeln!(
            output,
            "The report reaches the {REPORT_TARGET}-character target without passages, so no passage is shown."
        )?;
    }
    if deferred > 0 {
        writeln!(
            output,
            "Deferred text is read from its source when retrieved; use --full or --json for the examined text."
        )?;
        writeln!(
            output,
            "A Read command with --outline in place of --body or --section and its path lists the concept's headings."
        )?;
    }
    for (index, reading) in readings.iter().enumerate() {
        write!(output, "[{}] ", index + 1)?;
        match (reading.shown, &reading.passage) {
            (Shown::Unavailable, Passage::Unavailable { code, .. }) => {
                write!(output, "unavailable · {code}")?
            }
            (Shown::Repeats(earlier), _) => write!(
                output,
                "{} · repeats [{}]",
                if outcomes[index] == Shown::Inline {
                    "inline"
                } else {
                    "deferred"
                },
                earlier + 1
            )?,
            (shown, Passage::Delivered { text, .. }) => write!(
                output,
                "{} · {} bytes",
                if shown == Shown::Inline {
                    "inline"
                } else {
                    "deferred"
                },
                text.len()
            )?,
            (_, Passage::Unavailable { .. }) => bail!("unavailable reading has a passage outcome"),
        }
        writeln!(output, " · {} · {}", reading.locator, reading.selection)?;
    }
    writeln!(output)?;

    output.push_str(&frame.brief);
    if !readings.is_empty() {
        writeln!(output, "\nReadings")?;
    }
    for (index, outcome) in outcomes.iter().enumerate() {
        format_reading(&mut output, readings, index, *outcome)?;
    }
    writeln!(
        output,
        "\nEnd of WorkItem context for {} · {inline} inline · {deferred} deferred · {unavailable} unavailable",
        frame.work_item
    )?;
    Ok(output)
}

fn format_scope(output: &mut String, scope: Scope<'_>) -> Result<()> {
    for (label, bundles) in [("Requested", scope.requested), ("Examined", scope.examined)] {
        for bundle in bundles {
            write!(output, "{label} {}", bundle.bundle)?;
            if let Some(version) = bundle.version() {
                write!(output, " · {version}")?;
            }
            writeln!(output)?;
        }
    }
    for unavailable in scope.unavailable {
        write!(output, "Unavailable {}", unavailable.source.bundle)?;
        if let Some(version) = unavailable.source.version() {
            write!(output, " · {version}")?;
        }
        writeln!(output, " · {}", unavailable.reason)?;
    }
    Ok(())
}

fn format_brief(output: &mut String, brief: Brief<'_>) -> Result<()> {
    output.push_str(brief.body);
    writeln!(output, "\n\nSpecifications")?;
    if brief.specifications.is_empty() {
        writeln!(output, "None")?;
    }
    for specification in brief.specifications {
        writeln!(output, "- {specification}")?;
    }
    writeln!(output, "\nPrerequisites")?;
    if brief.prerequisites.is_empty() {
        writeln!(output, "None")?;
    }
    for prerequisite in brief.prerequisites {
        write!(output, "- {}", prerequisite.record)?;
        if let Some(id) = prerequisite.planning_id {
            write!(output, " · {id}")?;
        }
        write!(
            output,
            " · {} · {}",
            prerequisite.disposition, prerequisite.reason
        )?;
        if let Some(owner) = prerequisite.inherited_from {
            write!(output, " · inherited from {owner}")?;
        }
        writeln!(output)?;
    }
    writeln!(output, "\nExpected write resources")?;
    match brief.write_resources {
        None => writeln!(output, "Unassessed")?,
        Some(resources) if resources.is_empty() => {
            writeln!(output, "None (explicit read-only scope)")?
        }
        Some(resources) => {
            for resource in resources {
                writeln!(output, "- {resource}")?;
            }
        }
    }
    if !brief.findings.is_empty() {
        writeln!(output, "\nBrief findings")?;
        for finding in brief.findings {
            write!(output, "- {}", finding.code)?;
            if let Some(record) = finding.record {
                write!(output, " · {record}")?;
            }
            writeln!(output, " · {}", finding.reason)?;
        }
    }
    Ok(())
}

fn format_reading(
    output: &mut String,
    readings: &[Reading<'_>],
    index: usize,
    outcome: Shown,
) -> Result<()> {
    let reading = &readings[index];
    write!(
        output,
        "\n[{}] {} · {}",
        index + 1,
        reading.locator,
        reading.selection
    )?;
    if let Passage::Delivered { source, .. } = &reading.passage {
        let version = source
            .bundle
            .version()
            .context("passage has no examined version")?;
        // The examined source always equals the declared locator. A deferred row omits it
        // because its Read command names the same bundle and concept.
        if matches!(reading.shown, Shown::Deferred(_)) {
            write!(output, " · {version}")?;
        } else {
            write!(
                output,
                " · {}:{} · {version}",
                source.bundle.bundle, source.id
            )?;
        }
    }
    writeln!(output)?;
    if let Some(purpose) = reading.row.get("purpose") {
        writeln!(output, "{}", display_field(purpose))?;
    }
    match (&reading.passage, reading.shown, outcome) {
        (Passage::Unavailable { code, reason }, _, _) => {
            writeln!(output, "Unavailable · {code} · {reason}")?
        }
        (Passage::Delivered { .. }, Shown::Repeats(earlier), outcome) => writeln!(
            output,
            "{} at [{}]",
            if outcome == Shown::Inline {
                "Text shown"
            } else {
                "Deferred"
            },
            earlier + 1
        )?,
        (Passage::Delivered { text, .. }, Shown::Inline, _) => {
            writeln!(output)?;
            output.push_str(text);
            if !text.ends_with('\n') {
                writeln!(output)?;
            }
        }
        (Passage::Delivered { source, text }, Shown::Deferred(deferral), _) => {
            let reason = match deferral {
                Deferral::PassageLimit => "passage limit".to_owned(),
                Deferral::ReportLimit => "report limit".to_owned(),
            };
            let selection = match reading.row.get("heading") {
                None => vec!["--body".to_owned()],
                Some(heading) => vec![
                    "--section".to_owned(),
                    serde_json::to_string(heading).context("cannot encode heading path")?,
                ],
            };
            writeln!(
                output,
                "Deferred · {} bytes · {reason} · Read: {}",
                text.len(),
                show_command(source, &selection)
            )?;
        }
        (Passage::Delivered { .. }, Shown::Unavailable, _) => {
            bail!("delivered reading presented as unavailable")
        }
    }
    Ok(())
}

/// A POSIX shell command that runs native `show` on the examined source of a passage.
fn show_command(source: &PassageSource<'_>, options: &[String]) -> String {
    let bundle = source.bundle.bundle;
    // A separate value beginning with a hyphen would be read as another option.
    let attached = bundle.starts_with('-');
    let mut args = vec!["okf".to_owned()];
    let mut option = |name: &str, value: String| {
        if attached {
            args.push(format!("{name}={value}"));
        } else {
            args.push(name.to_owned());
            args.push(value);
        }
    };
    option("--bundle-id", bundle.to_owned());
    let revision = source
        .bundle
        .revision
        .map(|revision| format!("{bundle}={revision}"));
    args.extend(["show".to_owned(), source.id.to_owned()]);
    args.extend(options.iter().cloned());
    if let Some(revision) = revision {
        if attached {
            args.push(format!("--bundle-revision={revision}"));
        } else {
            args.push("--bundle-revision".to_owned());
            args.push(revision);
        }
    }
    args.iter()
        .map(|arg| shell_word(arg))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Quote one argument for a POSIX shell, leaving plain words bare.
fn shell_word(arg: &str) -> String {
    let bare = !arg.is_empty()
        && arg
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_./:=@%+,-".contains(&byte));
    if bare {
        arg.to_owned()
    } else {
        format!("'{}'", arg.replace('\'', r"'\''"))
    }
}

fn display_field(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| value.to_string())
}

#[cfg(test)]
mod tests;
