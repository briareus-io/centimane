#![cfg(unix)]
//! `plan depend` inspects and changes a WorkItem's or Increment's recorded prerequisites.

mod common;
#[expect(
    dead_code,
    reason = "each test crate uses a subset of the plan fixtures"
)]
mod plan_support;

use common::*;
use plan_support::available::*;
use plan_support::complete::*;
use plan_support::prepare::*;
use plan_support::structure::*;
use plan_support::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const PLAN: &str = AVAILABLE_BUNDLE;
const REPORT: &str = "/increments/export/report";
const REPORT_ITEM: &str = "/increments/export/report/tasks/EXPORT-REPORT-1-totals";
const PDF: &str = "/increments/export/report/pdf";
const PDF_ITEM: &str = "/increments/export/report/pdf/tasks/EXPORT-REPORT-PDF-1-render";
const SETTLE: &str = "/increments/settle";
const SETTLE_ITEM: &str = "/increments/settle/tasks/SETTLE-1-post";
const SHELVED: &str = "/increments/export/tasks/EXPORT-4-shelved";

/// The prepared invoice plan with a nested Increment tree under EXPORT and a separate SETTLE
/// Increment. CONTRACT (EXPORT-1) is Done; NAMING (EXPORT-3) is Planned. REPORT declares
/// CONTRACT and PDF declares NAMING, so PDF-1 inherits both. SETTLE-1 waits on REPORT.
fn depend_fixture() -> Fixture {
    let (fixture, _) = prepare_fixture();
    structure_add(
        &fixture,
        REPORT,
        "Increment",
        "EXPORT-REPORT",
        &[
            "--set",
            "parent=/increments/export",
            "--set-yaml",
            &format!("depends_on=[{CONTRACT}]"),
        ],
    );
    structure_add(
        &fixture,
        REPORT_ITEM,
        "WorkItem",
        "EXPORT-REPORT-1",
        &["--set", &format!("parent={REPORT}")],
    );
    structure_add(
        &fixture,
        PDF,
        "Increment",
        "EXPORT-REPORT-PDF",
        &[
            "--set",
            &format!("parent={REPORT}"),
            "--set-yaml",
            &format!("depends_on=[{PREPARE_NAMING}]"),
        ],
    );
    structure_add(
        &fixture,
        PDF_ITEM,
        "WorkItem",
        "EXPORT-REPORT-PDF-1",
        &["--set", &format!("parent={PDF}")],
    );
    structure_add(&fixture, SETTLE, "Increment", "SETTLE", &[]);
    structure_add(
        &fixture,
        SETTLE_ITEM,
        "WorkItem",
        "SETTLE-1",
        &[
            "--set",
            &format!("parent={SETTLE}"),
            "--set-yaml",
            &format!("depends_on=[{REPORT}]"),
        ],
    );
    structure_add(
        &fixture,
        SHELVED,
        "WorkItem",
        "EXPORT-4",
        &[
            "--set",
            "parent=/increments/export",
            "--set",
            "state=Cancelled",
        ],
    );
    fixture.okf(
        PLAN,
        &[
            "add",
            "/identity-reservations",
            "--type",
            "PlanningIdentityReservations",
            "--title",
            "Planning identity reservations",
            "--description",
            "Reserve issued IDs.",
            "--set-yaml",
            "increment_ids=[EXPORT, EXPORT-REPORT, EXPORT-REPORT-PDF, SETTLE]",
            "--set-yaml",
            "work_item_counters=[{owner: EXPORT, last_issued: 4}]",
        ],
    );
    fixture.git(&["add", "-A"]);
    fixture
}

fn depend(fixture: &Fixture, args: &[&str]) -> Command {
    let mut command = fixture.command(CENTIMANE);
    command.args(["plan", "depend"]).args(args);
    command
}

fn flags(fixture: &Fixture, record: &str, changes: &[(&str, &str)]) -> Command {
    let mut command = depend(fixture, &["--bundle-id", PLAN, "--record", record]);
    for (option, value) in changes {
        command.args([*option, *value]);
    }
    command
}

fn request(record: &str, add: &[&str], remove: &[&str]) -> Value {
    let mut input = json!({"record": selector(record)});
    if !add.is_empty() {
        input["add"] = json!(add.iter().map(|value| selector(value)).collect::<Vec<_>>());
    }
    if !remove.is_empty() {
        input["remove"] = json!(
            remove
                .iter()
                .map(|value| selector(value))
                .collect::<Vec<_>>()
        );
    }
    json!({"operation": "depend", "scope": [{"bundle": PLAN}], "input": input})
}

fn submit(fixture: &Fixture, request: &Value, options: &[&str]) -> Output {
    let mut command = depend(fixture, &["--request", "-"]);
    command.args(options);
    with_stdin(command, &serde_json::to_vec(request).unwrap())
}

fn preview(fixture: &Fixture, record: &str, changes: &[(&str, &str)]) -> Value {
    report(
        flags(fixture, record, changes)
            .args(["--dry-run", "--json"])
            .output()
            .unwrap(),
    )
}

fn apply(fixture: &Fixture, record: &str, changes: &[(&str, &str)]) -> Value {
    let previewed = preview(fixture, record, changes);
    assert_eq!(previewed["result"]["status"], "preview", "{previewed}");
    let base = previewed["result"]["base"].as_str().unwrap().to_owned();
    let committed = report(
        flags(fixture, record, changes)
            .args(["--expect", &base, "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(committed["result"]["status"], "committed", "{committed}");
    committed
}

/// Every file under the selected plan, so a refusal can be checked to leave it unchanged.
fn plan_files(fixture: &Fixture) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                let key = path.strip_prefix(root).unwrap().display().to_string();
                files.insert(key, fs::read(&path).unwrap());
            }
        }
    }
    let root = fixture.cwd.join("invoice");
    let mut files = BTreeMap::new();
    walk(&root, &root, &mut files);
    files
}

fn stored_dependencies(fixture: &Fixture, record: &str) -> Value {
    let rows = fixture.ndjson(PLAN, &["show", record, "--json"]);
    rows.iter().find(|row| row["id"] == record).unwrap()["depends_on"].clone()
}

fn row(record: &str, planning_id: &str, kind: &str, state: &str) -> Value {
    json!({"record": selector(record), "planning_id": planning_id, "kind": kind, "state": state})
}

fn owner(record: &str, planning_id: &str) -> Value {
    json!({"record": selector(record), "planning_id": planning_id})
}

fn with(mut row: Value, key: &str, value: Value) -> Value {
    row[key] = value;
    row
}

fn findings<'a>(report: &'a Value, code: &str) -> Vec<&'a Value> {
    report["result"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["code"] == code)
        .collect()
}

fn check_clean(fixture: &Fixture) {
    let structure = report(
        structure_command(fixture, &["--bundle-id", PLAN, "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(structure["result"]["cycles"], json!([]), "{structure}");
    assert_eq!(structure["scope"]["complete"], true, "{structure}");
    fixture.okf(PLAN, &["validate", "--profile", "bundle"]);
}

/// Checks that the flag form, a request file and a request on standard input agree in JSON and
/// in text, and returns the JSON report and text.
fn inspection_parity(fixture: &Fixture, record: &str) -> (Value, String) {
    let bytes = serde_json::to_vec(&request(record, &[], &[])).unwrap();
    fs::write(fixture.cwd.join("depend.json"), &bytes).unwrap();
    let json = report(flags(fixture, record, &[]).arg("--json").output().unwrap());
    assert_eq!(
        json,
        report(
            depend(fixture, &["--request", "depend.json", "--json"])
                .output()
                .unwrap()
        )
    );
    assert_eq!(
        json,
        report(submit(fixture, &request(record, &[], &[]), &["--json"]))
    );
    let text = delivered(flags(fixture, record, &[]).output().unwrap());
    assert_eq!(
        text,
        delivered(
            depend(fixture, &["--request", "depend.json"])
                .output()
                .unwrap()
        )
    );
    assert_eq!(
        text,
        delivered(submit(fixture, &request(record, &[], &[]), &[]))
    );
    (json, text)
}

#[test]
fn depend_inspects_own_inherited_and_dependent_records_in_every_request_form() {
    let fixture = depend_fixture();
    let before = plan_files(&fixture);

    let (contract, text) = inspection_parity(&fixture, "EXPORT-1");
    assert_eq!(contract["operation"], "depend");
    assert_eq!(contract["scope"]["complete"], true, "{contract}");
    let result = &contract["result"];
    assert!(result.get("status").is_none(), "{result}");
    assert_eq!(result["selection"]["status"], "resolved");
    assert_eq!(
        result["record"],
        row(CONTRACT, "EXPORT-1", "WorkItem", "Done")
    );
    assert_eq!(result["prerequisites"], json!([]));
    assert_eq!(result["inherited"], json!([]));
    let through_report = owner(REPORT, "EXPORT-REPORT");
    assert_eq!(
        result["dependents"],
        json!([
            row(INVOICE, "EXPORT-2", "WorkItem", "Planned"),
            row(REPORT, "EXPORT-REPORT", "Increment", "Planned"),
            with(
                row(REPORT_ITEM, "EXPORT-REPORT-1", "WorkItem", "Planned"),
                "through",
                through_report.clone()
            ),
            with(
                row(PDF, "EXPORT-REPORT-PDF", "Increment", "Planned"),
                "through",
                through_report.clone()
            ),
            with(
                row(PDF_ITEM, "EXPORT-REPORT-PDF-1", "WorkItem", "Planned"),
                "through",
                through_report
            ),
        ])
    );
    for expected in [
        "Plan depend · inspection".to_owned(),
        format!("Record {PLAN}:{CONTRACT} (EXPORT-1) · WorkItem · Done"),
        "Prerequisites\n  none\n".to_owned(),
        format!("  {PLAN}:{INVOICE} (EXPORT-2) · WorkItem · Planned\n"),
        format!(
            "  {PLAN}:{PDF_ITEM} (EXPORT-REPORT-PDF-1) · WorkItem · Planned · through \
             {PLAN}:{REPORT} (EXPORT-REPORT)\n"
        ),
    ] {
        assert!(text.contains(&expected), "{expected} missing from {text}");
    }

    // A nested member inherits from each owner, nearest first.
    let (nested, text) = inspection_parity(&fixture, PDF_ITEM);
    let result = &nested["result"];
    assert_eq!(result["prerequisites"], json!([]));
    assert_eq!(
        result["inherited"],
        json!([
            with(
                row(PREPARE_NAMING, "EXPORT-3", "WorkItem", "Planned"),
                "inherited_from",
                owner(PDF, "EXPORT-REPORT-PDF")
            ),
            with(
                row(CONTRACT, "EXPORT-1", "WorkItem", "Done"),
                "inherited_from",
                owner(REPORT, "EXPORT-REPORT")
            ),
        ])
    );
    assert_eq!(result["dependents"], json!([]));
    assert!(
        text.contains(&format!(
            "  {PLAN}:{CONTRACT} (EXPORT-1) · WorkItem · Done · inherited from \
             {PLAN}:{REPORT} (EXPORT-REPORT)\n"
        )),
        "{text}"
    );

    // An Increment reports its own prerequisites and the records that name it.
    let (increment, _) = inspection_parity(&fixture, "EXPORT-REPORT-PDF");
    let result = &increment["result"];
    assert_eq!(
        result["prerequisites"],
        json!([row(PREPARE_NAMING, "EXPORT-3", "WorkItem", "Planned")])
    );
    assert_eq!(
        result["inherited"],
        json!([with(
            row(CONTRACT, "EXPORT-1", "WorkItem", "Done"),
            "inherited_from",
            owner(REPORT, "EXPORT-REPORT")
        )])
    );
    let (report_increment, _) = inspection_parity(&fixture, REPORT);
    assert_eq!(
        report_increment["result"]["dependents"],
        json!([row(SETTLE_ITEM, "SETTLE-1", "WorkItem", "Planned")])
    );

    // An unresolved record is a delivered read with an incomplete scope.
    let missing = report(
        flags(&fixture, "EXPORT-99", &[])
            .arg("--json")
            .output()
            .unwrap(),
    );
    assert_eq!(missing["result"]["selection"]["status"], "not-found");
    assert!(missing["result"].get("record").is_none());
    let text = delivered(flags(&fixture, "EXPORT-99", &[]).output().unwrap());
    assert!(
        text.contains("Record invoice.planning:EXPORT-99 · not-found"),
        "{text}"
    );
    assert_eq!(plan_files(&fixture), before);
}

#[test]
fn depend_applies_additions_and_removals_together_with_preview_and_expect() {
    let fixture = depend_fixture();
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{CONTRACT}, {SETTLE_ITEM}]"),
    );
    let original = plan_files(&fixture);
    let changes = [("--add", "EXPORT-3"), ("--remove", "EXPORT-1")];

    let flag_preview = preview(&fixture, "EXPORT-2", &changes);
    let json_preview = report(submit(
        &fixture,
        &request("EXPORT-2", &["EXPORT-3"], &["EXPORT-1"]),
        &["--dry-run", "--json"],
    ));
    assert_eq!(flag_preview, json_preview);
    let result = &flag_preview["result"];
    assert_eq!(result["status"], "preview");
    assert_eq!(result["findings"], json!([]));
    assert!(result.get("warnings").is_none(), "{result}");
    assert_eq!(
        result["records"],
        json!([{
            "record": selector(INVOICE), "planning_id": "EXPORT-2", "kind": "WorkItem",
            "state": "Planned", "before": "Planned", "after": "Planned",
            "depends_on": {
                "before": [CONTRACT, SETTLE_ITEM],
                "after": [SETTLE_ITEM, PREPARE_NAMING],
            },
        }])
    );
    assert_eq!(
        result["changes"],
        json!([
            with(
                with(
                    row(PREPARE_NAMING, "EXPORT-3", "WorkItem", "Planned"),
                    "change",
                    json!("add")
                ),
                "outcome",
                json!("added")
            ),
            with(
                with(
                    row(CONTRACT, "EXPORT-1", "WorkItem", "Done"),
                    "change",
                    json!("remove")
                ),
                "outcome",
                json!("removed")
            ),
        ])
    );
    let text = delivered(
        flags(&fixture, "EXPORT-2", &changes)
            .arg("--dry-run")
            .output()
            .unwrap(),
    );
    assert_eq!(
        text,
        delivered(submit(
            &fixture,
            &request("EXPORT-2", &["EXPORT-3"], &["EXPORT-1"]),
            &["--dry-run"],
        ))
    );
    for expected in [
        "Plan depend · preview".to_owned(),
        format!("    depends_on {CONTRACT}, {SETTLE_ITEM} → {SETTLE_ITEM}, {PREPARE_NAMING}\n"),
        format!("  add {PLAN}:{PREPARE_NAMING} (EXPORT-3) · added\n"),
        format!("  remove {PLAN}:{CONTRACT} (EXPORT-1) · removed\n"),
        "Base ".to_owned(),
    ] {
        assert!(text.contains(&expected), "{expected} missing from {text}");
    }
    assert_eq!(plan_files(&fixture), original);

    // An apply without the checked base is a usage error before any read.
    let missing = flags(&fixture, "EXPORT-2", &changes).output().unwrap();
    assert_status(&missing, 2);
    assert!(String::from_utf8_lossy(&missing.stderr).contains("requires a checked write base"));

    let base = result["base"].as_str().unwrap();
    let mut applied = request("EXPORT-2", &["EXPORT-3"], &["EXPORT-1"]);
    applied["input"]["base"] = json!(base);
    let committed = report(submit(&fixture, &applied, &["--json"]));
    assert_eq!(committed["result"]["status"], "committed", "{committed}");
    assert!(committed["result"].get("base").is_none());
    assert_eq!(
        stored_dependencies(&fixture, INVOICE),
        json!([SETTLE_ITEM, PREPARE_NAMING])
    );
    let invoice = fs::read_to_string(fixture.cwd.join(format!("invoice{INVOICE}.md"))).unwrap();
    assert!(
        invoice.ends_with("Use write_invoice_csv in src/export/csv.rs.\n"),
        "{invoice}"
    );
    let mut changed = plan_files(&fixture);
    let invoice_file = format!("{}.md", INVOICE.trim_start_matches('/'));
    changed.remove(&invoice_file);
    let mut unchanged = original.clone();
    unchanged.remove(&invoice_file);
    assert_eq!(changed, unchanged, "only the selected record changes");

    // Retrying the same request reports each edge as already recorded and writes nothing.
    let after_commit = plan_files(&fixture);
    let retry = report(submit(&fixture, &applied, &["--json"]));
    assert_eq!(retry["result"]["status"], "already-recorded", "{retry}");
    let outcomes: Vec<_> = retry["result"]["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["change"].clone(), row["outcome"].clone()))
        .collect();
    assert_eq!(
        outcomes,
        [
            (json!("add"), json!("already-present")),
            (json!("remove"), json!("already-absent")),
        ]
    );
    assert!(retry["result"].get("effect").is_none());
    let text = delivered(submit(&fixture, &applied, &[]));
    assert!(text.contains("Plan depend · already-recorded"), "{text}");
    assert_eq!(plan_files(&fixture), after_commit);

    // A base from before an intervening Planning edit is refused.
    let stale = preview(&fixture, "EXPORT-2", &[("--remove", SETTLE_ITEM)]);
    let stale_base = stale["result"]["base"].as_str().unwrap().to_owned();
    fixture.okf(
        PLAN,
        &[
            "edit",
            PREPARE_NAMING,
            "--append-body",
            "Intervening owner note.",
        ],
    );
    let intervening = plan_files(&fixture);
    let refused = completion_rejection(
        flags(&fixture, "EXPORT-2", &[("--remove", SETTLE_ITEM)])
            .args(["--expect", &stale_base, "--json"])
            .output()
            .unwrap(),
        "changed-baseline",
    );
    assert_eq!(
        refused["result"]["records"][0]["depends_on"]["after"],
        json!([SETTLE_ITEM, PREPARE_NAMING])
    );
    assert_eq!(plan_files(&fixture), intervening);

    // Repointing an Increment and removing every prerequisite keep the plan conformant.
    apply(
        &fixture,
        "EXPORT-REPORT",
        &[("--add", "EXPORT-3"), ("--remove", "EXPORT-1")],
    );
    assert_eq!(
        stored_dependencies(&fixture, REPORT),
        json!([PREPARE_NAMING])
    );
    apply(
        &fixture,
        "EXPORT-2",
        &[("--remove", SETTLE_ITEM), ("--remove", "EXPORT-3")],
    );
    assert_eq!(stored_dependencies(&fixture, INVOICE), Value::Null);
    check_clean(&fixture);
}

#[test]
fn depend_reports_availability_before_and_after_for_affected_work() {
    let fixture = depend_fixture();
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{CONTRACT}, {PREPARE_NAMING}]"),
    );

    // Removing the pending prerequisite releases the WorkItem.
    let released = apply(&fixture, "EXPORT-2", &[("--remove", "EXPORT-3")]);
    assert_eq!(
        released["result"]["effect"],
        json!([{
            "work_item": selector(INVOICE), "planning_id": "EXPORT-2",
            "before": {
                "prerequisites": "unmet",
                "reason": "EXPORT-3 is Planned and its outcome is pending.",
            },
            "after": {"prerequisites": "met", "reason": "All recorded prerequisites are met."},
        }])
    );
    let available = report(
        availability(&fixture, &["--bundle-id", PLAN, "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(
        availability_row(&available, "EXPORT-2")["prerequisites"],
        "met"
    );

    // An Increment edge affects every Planned WorkItem under it, including nested members.
    let previewed = preview(&fixture, "EXPORT-REPORT", &[("--add", "EXPORT-3")]);
    let effect = previewed["result"]["effect"].as_array().unwrap();
    let ids: Vec<_> = effect
        .iter()
        .map(|row| row["planning_id"].clone())
        .collect();
    assert_eq!(
        ids,
        [json!("EXPORT-REPORT-1"), json!("EXPORT-REPORT-PDF-1")]
    );
    assert_eq!(
        effect[0]["before"],
        json!({"prerequisites": "met", "reason": "All recorded prerequisites are met."})
    );
    assert_eq!(
        effect[0]["after"],
        json!({
            "prerequisites": "unmet",
            "reason": "EXPORT-3 is Planned and its outcome is pending. Inherited from EXPORT-REPORT.",
        })
    );
    assert_eq!(effect[1]["before"]["prerequisites"], "unmet");
    assert_eq!(effect[1]["after"]["prerequisites"], "unmet");
    let text = delivered(
        flags(&fixture, "EXPORT-REPORT", &[("--add", "EXPORT-3")])
            .arg("--dry-run")
            .output()
            .unwrap(),
    );
    for expected in [
        "Effect\n  EXPORT-REPORT-1 · met → unmet\n",
        "    before · All recorded prerequisites are met.\n",
        "    after · EXPORT-3 is Planned and its outcome is pending. Inherited from EXPORT-REPORT.\n",
        "  EXPORT-REPORT-PDF-1 · unmet → unmet\n",
    ] {
        assert!(text.contains(expected), "{expected} missing from {text}");
    }
}

#[test]
fn depend_refuses_unresolved_terminal_self_and_duplicate_changes_without_writing() {
    let fixture = depend_fixture();
    let original = plan_files(&fixture);
    let refuse = |record: &str, changes: &[(&str, &str)], code: &str| -> Value {
        completion_rejection(
            flags(&fixture, record, changes)
                .args(["--dry-run", "--json"])
                .output()
                .unwrap(),
            code,
        )
    };

    let unresolved = refuse("EXPORT-99", &[("--add", "EXPORT-3")], "unresolved-record");
    assert_eq!(
        unresolved["result"]["findings"][0]["selection"]["status"],
        "not-found"
    );
    assert_eq!(unresolved["result"]["records"], json!([]));
    let missing = refuse(
        "EXPORT-2",
        &[("--add", "EXPORT-99")],
        "unresolved-prerequisite",
    );
    assert_eq!(
        missing["result"]["findings"][0]["selection"]["selector"],
        selector("EXPORT-99")
    );
    let wrong = refuse(
        "EXPORT-2",
        &[("--add", "/identity-reservations")],
        "invalid-prerequisite-type",
    );
    assert_eq!(
        wrong["result"]["findings"][0]["selection"]["status"],
        "wrong-type"
    );
    refuse(
        "EXPORT-2",
        &[("--remove", "EXPORT-99")],
        "unresolved-prerequisite",
    );
    let own = refuse("EXPORT-REPORT", &[("--add", REPORT)], "self-dependency");
    assert_eq!(own["result"]["findings"][0]["record"], selector(REPORT));
    let done = refuse("EXPORT-1", &[("--add", "EXPORT-3")], "record-terminal");
    assert_eq!(done["result"]["findings"][0]["state"], "Done");
    let cancelled = refuse(SHELVED, &[("--remove", "EXPORT-1")], "record-terminal");
    assert_eq!(cancelled["result"]["findings"][0]["state"], "Cancelled");
    refuse(
        "EXPORT-2",
        &[("--add", "EXPORT-3"), ("--add", PREPARE_NAMING)],
        "duplicate-prerequisite",
    );
    refuse(
        "EXPORT-2",
        &[("--add", "EXPORT-3"), ("--remove", PREPARE_NAMING)],
        "conflicting-change",
    );
    let text = String::from_utf8(
        flags(&fixture, "EXPORT-1", &[("--add", "EXPORT-3")])
            .arg("--dry-run")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    for expected in [
        "Plan depend · rejected".to_owned(),
        "    depends_on none → none\n".to_owned(),
        "  record-terminal · A Done or Cancelled record keeps".to_owned(),
    ] {
        assert!(text.contains(&expected), "{expected} missing from {text}");
    }

    // Malformed or contradictory invocations fail before any read.
    for args in [
        &["--bundle-id", PLAN, "--record", "EXPORT-2", "--dry-run"][..],
        &["--bundle-id", PLAN, "--record", "EXPORT-2", "--expect", "x"][..],
        &[
            "--bundle-id",
            PLAN,
            "--record",
            "EXPORT-2",
            "--add",
            "EXPORT-3",
            "--remove",
            "EXPORT-3",
            "--dry-run",
        ][..],
        &[
            "--bundle-id",
            PLAN,
            "--record",
            "EXPORT-2",
            "--add",
            "EXPORT-3",
            "--add",
            "EXPORT-3",
            "--dry-run",
        ][..],
        &["--request", "-", "--record", "EXPORT-2"][..],
        &["--record", "EXPORT-2"][..],
    ] {
        let output = depend(&fixture, args).output().unwrap();
        assert_status(&output, 2);
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(output.stderr.starts_with(b"centimane: "), "{args:?}");
    }
    let mut foreign = request("EXPORT-2", &["EXPORT-3"], &[]);
    foreign["input"]["add"][0]["bundle"] = json!("archive.planning");
    assert_status(&submit(&fixture, &foreign, &["--dry-run"]), 2);
    assert_eq!(plan_files(&fixture), original);
}

#[test]
fn depend_refuses_each_cycle_shape_including_inherited_edges() {
    let fixture = depend_fixture();
    let refuse_cycle = |record: &str, target: &str| -> Vec<Value> {
        let refused = completion_rejection(
            flags(&fixture, record, &[("--add", target)])
                .args(["--dry-run", "--json"])
                .output()
                .unwrap(),
            "planning-cycle",
        );
        assert!(refused["result"].get("effect").is_none());
        findings(&refused, "planning-cycle")
            .into_iter()
            .map(|finding| finding["cycle"].clone())
            .collect()
    };
    let original = plan_files(&fixture);

    // An Increment that depends on its own member, nested Increment, owner or itself.
    let member = refuse_cycle("EXPORT-REPORT", "EXPORT-REPORT-1");
    assert!(
        member.contains(&json!([
            structure_edge(REPORT_ITEM, "part-of", REPORT),
            structure_edge(REPORT, "depends-on", REPORT_ITEM),
        ])),
        "{member:?}"
    );
    let nested = refuse_cycle("EXPORT-REPORT", "EXPORT-REPORT-PDF");
    assert!(
        nested.contains(&json!([
            structure_edge(PDF, "part-of", REPORT),
            structure_edge(REPORT, "depends-on", PDF),
        ])),
        "{nested:?}"
    );
    let owner = refuse_cycle("EXPORT-REPORT-PDF", "EXPORT-REPORT");
    assert!(
        owner.contains(&json!([
            structure_edge(PDF, "depends-on", REPORT),
            structure_edge(REPORT, "needs-member-outcome", PDF),
        ])),
        "{owner:?}"
    );

    // Increment to Increment: SETTLE-1 already waits on REPORT, so SETTLE waits on it too.
    apply(&fixture, "SETTLE", &[("--add", "EXPORT-REPORT")]);
    let mutual = refuse_cycle("EXPORT-REPORT", "SETTLE");
    assert!(
        mutual.contains(&json!([
            structure_edge(REPORT, "depends-on", SETTLE),
            structure_edge(SETTLE, "depends-on", REPORT),
        ])),
        "{mutual:?}"
    );
    apply(&fixture, "SETTLE", &[("--remove", "EXPORT-REPORT")]);

    // Across Increments through members: SETTLE-1 waits on REPORT, which needs REPORT-1.
    let members = refuse_cycle("EXPORT-REPORT-1", "SETTLE");
    let cross = json!([
        structure_edge(REPORT_ITEM, "depends-on", SETTLE),
        structure_edge(SETTLE, "needs-member-outcome", SETTLE_ITEM),
        structure_edge(SETTLE_ITEM, "depends-on", REPORT),
        structure_edge(REPORT, "needs-member-outcome", REPORT_ITEM),
    ]);
    assert!(members.contains(&cross), "{members:?}");
    let text = String::from_utf8(
        flags(&fixture, "EXPORT-REPORT-1", &[("--add", "SETTLE")])
            .arg("--dry-run")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    for expected in [
        "  planning-cycle · ".to_owned(),
        format!("    {REPORT_ITEM} depends-on {SETTLE}\n"),
        format!("    {SETTLE_ITEM} depends-on {REPORT}\n"),
    ] {
        assert!(text.contains(&expected), "{expected} missing from {text}");
    }

    // An inherited edge closes the loop: once SETTLE-1 waits on REPORT-1 alone, REPORT-1 would
    // inherit SETTLE from REPORT.
    apply(
        &fixture,
        "SETTLE-1",
        &[("--remove", "EXPORT-REPORT"), ("--add", "EXPORT-REPORT-1")],
    );
    let inherited = refuse_cycle("EXPORT-REPORT", "SETTLE");
    assert!(
        inherited.contains(&json!([
            structure_edge(REPORT_ITEM, "part-of", REPORT),
            structure_edge(REPORT, "depends-on", SETTLE),
            structure_edge(SETTLE, "needs-member-outcome", SETTLE_ITEM),
            structure_edge(SETTLE_ITEM, "depends-on", REPORT_ITEM),
        ])),
        "{inherited:?}"
    );
    apply(
        &fixture,
        "SETTLE-1",
        &[("--remove", "EXPORT-REPORT-1"), ("--add", "EXPORT-REPORT")],
    );
    assert_eq!(plan_files(&fixture), original);
    check_clean(&fixture);
}

#[test]
fn depend_warns_before_changing_active_work_and_repairs_dangling_entries() {
    let fixture = depend_fixture();
    set_availability_record(&fixture, REPORT, "state", "Active");
    let active = apply(&fixture, "EXPORT-REPORT", &[("--add", "EXPORT-3")]);
    let warnings = active["result"]["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{active}");
    assert_eq!(warnings[0]["code"], "record-active");
    assert_eq!(warnings[0]["record"], selector(REPORT));
    assert_eq!(warnings[0]["state"], "Active");
    let text = delivered(
        flags(&fixture, "EXPORT-REPORT", &[("--remove", "EXPORT-3")])
            .arg("--dry-run")
            .output()
            .unwrap(),
    );
    assert!(text.contains("  warning record-active · "), "{text}");

    // A stored entry whose target is gone can be removed by its exact path, and an addition
    // can only proceed once the dangling entry no longer leaves the graph unknown.
    let gone = "/increments/export/tasks/EXPORT-9-gone";
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{CONTRACT}, {gone}]"),
    );
    let inspected = report(
        flags(&fixture, "EXPORT-2", &[])
            .arg("--json")
            .output()
            .unwrap(),
    );
    let unresolved = &inspected["result"]["prerequisites"][1];
    assert_eq!(unresolved["record"], selector(gone));
    assert!(unresolved["reason"].is_string(), "{inspected}");
    completion_rejection(
        flags(&fixture, "EXPORT-2", &[("--add", "EXPORT-REPORT-1")])
            .args(["--dry-run", "--json"])
            .output()
            .unwrap(),
        "planning-incomplete",
    );
    let repaired = apply(
        &fixture,
        "EXPORT-2",
        &[("--remove", gone), ("--add", "EXPORT-REPORT-1")],
    );
    assert_eq!(
        repaired["result"]["changes"][1]["outcome"], "removed",
        "{repaired}"
    );
    assert_eq!(
        stored_dependencies(&fixture, INVOICE),
        json!([CONTRACT, REPORT_ITEM])
    );
    check_clean(&fixture);
}

const LOOP_A: &str = "/increments/settle/tasks/SETTLE-2-loop-a";
const LOOP_B: &str = "/increments/settle/tasks/SETTLE-3-loop-b";
const LOOP_C: &str = "/increments/settle/tasks/SETTLE-4-loop-c";
const OUTSIDE: &str = "/increments/settle/tasks/SETTLE-5-outside";

/// Adds four WorkItems under SETTLE with the given stored prerequisites, written natively so a
/// recorded cycle can exist before `plan depend` runs.
fn loop_fixture(dependencies: &[(&str, &[&str])]) -> Fixture {
    let fixture = depend_fixture();
    for (path, id) in [
        (LOOP_A, "SETTLE-2"),
        (LOOP_B, "SETTLE-3"),
        (LOOP_C, "SETTLE-4"),
        (OUTSIDE, "SETTLE-5"),
    ] {
        structure_add(
            &fixture,
            path,
            "WorkItem",
            id,
            &["--set", &format!("parent={SETTLE}")],
        );
    }
    for (record, targets) in dependencies {
        set_availability_record(
            &fixture,
            record,
            "depends_on",
            &format!("[{}]", targets.join(", ")),
        );
    }
    fixture.git(&["add", "-A"]);
    fixture
}

fn cycle_findings(output: Output) -> (Vec<Value>, Value) {
    let refused = completion_rejection(output, "planning-cycle");
    let cycles = findings(&refused, "planning-cycle")
        .into_iter()
        .map(|finding| finding["cycle"].clone())
        .collect();
    (cycles, refused)
}

#[test]
fn depend_refuses_a_new_cycle_through_records_of_an_existing_cycle() {
    // LOOP_A and LOOP_B already wait on each other and LOOP_A waits on OUTSIDE. OUTSIDE waiting
    // on LOOP_B closes a new cycle through records the existing cycle already visits.
    let fixture = loop_fixture(&[(LOOP_A, &[LOOP_B, OUTSIDE]), (LOOP_B, &[LOOP_A])]);
    let original = plan_files(&fixture);
    let (cycles, refused) = cycle_findings(
        flags(&fixture, "SETTLE-5", &[("--add", "SETTLE-3")])
            .args(["--dry-run", "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(
        cycles,
        [json!([
            structure_edge(OUTSIDE, "depends-on", LOOP_B),
            structure_edge(LOOP_B, "depends-on", LOOP_A),
            structure_edge(LOOP_A, "depends-on", OUTSIDE),
        ])],
        "{refused}"
    );
    let existing = refused["result"]["warnings"].as_array().unwrap();
    assert!(
        existing
            .iter()
            .all(|warning| warning["code"] == "existing-cycle"
                && !warning["cycle"]
                    .as_array()
                    .unwrap()
                    .contains(&structure_edge(OUTSIDE, "depends-on", LOOP_B))),
        "{refused}"
    );
    assert!(!existing.is_empty(), "{refused}");
    assert_eq!(plan_files(&fixture), original);

    // A three-record cycle gains a chord that closes a shorter one.
    let fixture = loop_fixture(&[
        (LOOP_A, &[LOOP_B]),
        (LOOP_B, &[LOOP_C]),
        (LOOP_C, &[LOOP_A]),
    ]);
    let original = plan_files(&fixture);
    let (cycles, refused) = cycle_findings(
        flags(&fixture, "SETTLE-2", &[("--add", "SETTLE-4")])
            .args(["--dry-run", "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(
        cycles,
        [json!([
            structure_edge(LOOP_A, "depends-on", LOOP_C),
            structure_edge(LOOP_C, "depends-on", LOOP_A),
        ])],
        "{refused}"
    );
    let text = String::from_utf8(
        flags(&fixture, "SETTLE-2", &[("--add", "SETTLE-4")])
            .arg("--dry-run")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    for expected in [
        "  planning-cycle · A requested prerequisite closes a cycle".to_owned(),
        format!("    {LOOP_A} depends-on {LOOP_C}\n    {LOOP_C} depends-on {LOOP_A}\n"),
        "  warning existing-cycle · ".to_owned(),
    ] {
        assert!(text.contains(&expected), "{expected} missing from {text}");
    }
    assert_eq!(plan_files(&fixture), original);
}

#[test]
fn depend_allows_unrelated_additions_and_repairs_beside_an_existing_cycle() {
    let fixture = loop_fixture(&[(LOOP_A, &[LOOP_B]), (LOOP_B, &[LOOP_A])]);
    let recorded = json!([
        structure_edge(LOOP_A, "depends-on", LOOP_B),
        structure_edge(LOOP_B, "depends-on", LOOP_A),
    ]);

    // An addition that closes nothing proceeds and reports the recorded cycle.
    let unrelated = apply(&fixture, "SETTLE-2", &[("--add", "EXPORT-3")]);
    assert_eq!(unrelated["result"]["findings"], json!([]));
    let warnings = unrelated["result"]["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{unrelated}");
    assert_eq!(warnings[0]["code"], "existing-cycle");
    assert_eq!(warnings[0]["cycle"], recorded);
    assert_eq!(
        stored_dependencies(&fixture, LOOP_A),
        json!([LOOP_B, PREPARE_NAMING])
    );

    // Removing one edge of the cycle repairs it without a warning.
    let repaired = apply(&fixture, "SETTLE-3", &[("--remove", "SETTLE-2")]);
    assert!(repaired["result"].get("warnings").is_none(), "{repaired}");
    assert_eq!(stored_dependencies(&fixture, LOOP_B), Value::Null);
    check_clean(&fixture);
}

#[test]
fn depend_points_to_stale_stored_entries_when_a_removal_is_absent() {
    let fixture = depend_fixture();
    let old = "/increments/export/tasks/EXPORT-3-old-name";
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{CONTRACT}, {old}]"),
    );
    let original = plan_files(&fixture);
    let result = report(
        flags(&fixture, "EXPORT-2", &[("--remove", "EXPORT-3")])
            .args(["--dry-run", "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(result["result"]["status"], "already-recorded", "{result}");
    assert_eq!(result["result"]["changes"][0]["outcome"], "already-absent");
    assert_eq!(result["result"]["findings"], json!([]));
    let warnings = result["result"]["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{result}");
    assert_eq!(warnings[0]["code"], "stale-prerequisite-entry");
    assert_eq!(warnings[0]["record"], selector(INVOICE));
    assert_eq!(warnings[0]["entries"], json!([old]));
    let text = delivered(
        flags(&fixture, "EXPORT-2", &[("--remove", "EXPORT-3")])
            .arg("--dry-run")
            .output()
            .unwrap(),
    );
    assert!(
        text.contains("  warning stale-prerequisite-entry · A requested removal is absent")
            && text.contains(&format!("    stored {old}\n")),
        "{text}"
    );
    assert_eq!(plan_files(&fixture), original);

    // Removing the stale entry by its exact stored path repairs the record.
    apply(&fixture, "EXPORT-2", &[("--remove", old)]);
    assert_eq!(stored_dependencies(&fixture, INVOICE), json!([CONTRACT]));
    check_clean(&fixture);
}
