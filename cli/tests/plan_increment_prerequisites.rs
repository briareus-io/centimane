#![cfg(unix)]
//! Increment prerequisites gate every member under the Increment, including members added later
//! and members of nested Increments.

mod common;
#[expect(
    dead_code,
    reason = "each test crate uses a subset of the plan fixtures"
)]
mod plan_support;

use common::*;
use plan_support::available::*;
use plan_support::complete::*;
use plan_support::parallel::*;
use plan_support::prepare::*;
use plan_support::structure::*;
use plan_support::*;
use serde_json::{Value, json};

const REPORT: &str = "/increments/export/report";
const REPORT_ITEM: &str = "/increments/export/report/tasks/EXPORT-REPORT-1-totals";
const PDF: &str = "/increments/export/report/pdf";
const PDF_ITEM: &str = "/increments/export/report/pdf/tasks/EXPORT-REPORT-PDF-1-render";
const SETTLE: &str = "/increments/settle";
const SETTLE_ITEM: &str = "/increments/settle/tasks/SETTLE-1-post";

fn identity(id: &str) -> Value {
    json!({"bundle": AVAILABLE_BUNDLE, "id": id})
}

fn available_json(fixture: &Fixture) -> Value {
    report(
        availability(fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--json"])
            .output()
            .unwrap(),
    )
}

fn available_request(fixture: &Fixture, request: &Value) -> Value {
    report(with_stdin(
        availability(fixture, &["--request", "-", "--json"]),
        &serde_json::to_vec(request).unwrap(),
    ))
}

/// REPORT declares CONTRACT as a prerequisite before any member exists. It then gains a member
/// and a nested Increment with its own member.
fn report_fixture() -> Fixture {
    let fixture = Fixture::new();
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
        &["--set", &format!("parent={REPORT}")],
    );
    structure_add(
        &fixture,
        PDF_ITEM,
        "WorkItem",
        "EXPORT-REPORT-PDF-1",
        &["--set", &format!("parent={PDF}")],
    );
    fixture
}

#[test]
fn availability_applies_increment_prerequisites_to_later_and_nested_members() {
    let fixture = report_fixture();
    let (blocked, text) = check_availability_parity(&fixture, &availability_request());
    assert_eq!(blocked["scope"]["complete"], true, "{blocked}");
    let inherited = "EXPORT-1 is Active and its outcome is pending. Inherited from EXPORT-REPORT.";
    let row = availability_row(&blocked, "EXPORT-REPORT-1");
    assert_eq!(row["prerequisites"], "unmet");
    assert_eq!(row["reason"], inherited);
    assert_eq!(
        row["chains"],
        json!([[
            structure_edge(REPORT_ITEM, "part-of", REPORT),
            structure_edge(REPORT, "depends-on", CONTRACT),
        ]])
    );
    assert!(row.get("findings").is_none(), "{row}");
    let nested = availability_row(&blocked, "EXPORT-REPORT-PDF-1");
    assert_eq!(nested["prerequisites"], "unmet");
    assert_eq!(nested["reason"], inherited);
    assert_eq!(
        nested["chains"],
        json!([[
            structure_edge(PDF_ITEM, "part-of", PDF),
            structure_edge(PDF, "part-of", REPORT),
            structure_edge(REPORT, "depends-on", CONTRACT),
        ]])
    );
    assert!(blocked["result"].get("needs_planning").is_none());
    for expected in [
        format!("EXPORT-REPORT-1  unmet  {inherited}"),
        format!("EXPORT-REPORT-PDF-1  unmet  {inherited}"),
        format!("  invoice.planning:{PDF_ITEM} part-of invoice.planning:{PDF}"),
        format!("  invoice.planning:{PDF} part-of invoice.planning:{REPORT}"),
        format!("  invoice.planning:{REPORT} depends-on invoice.planning:{CONTRACT}"),
    ] {
        assert!(text.contains(&expected), "{expected} missing from {text}");
    }

    set_availability_record(&fixture, CONTRACT, "state", "Done");
    let met = available_json(&fixture);
    for id in ["EXPORT-REPORT-1", "EXPORT-REPORT-PDF-1"] {
        let row = availability_row(&met, id);
        assert_eq!(row["prerequisites"], "met", "{row}");
        assert_eq!(row["findings"][0]["disposition"], "met");
        assert_eq!(row["findings"][0]["recorded_state"], "Done");
        assert_eq!(row["findings"][0]["chain"][0]["kind"], "part-of");
        assert!(row.get("chains").is_none(), "{row}");
    }

    // Without an established owner, an inherited prerequisite cannot be ruled out.
    set_availability_record(&fixture, PDF_ITEM, "parent", "[]");
    let unowned = available_json(&fixture);
    let row = availability_row(&unowned, "EXPORT-REPORT-PDF-1");
    assert_eq!(row["prerequisites"], "unknown", "{row}");
    assert_eq!(
        row["reason"],
        "Ownership is not established, so inherited prerequisites are unknown."
    );
    assert_eq!(row["read"], json!([identity(PDF_ITEM)]));
}

#[test]
fn supplied_dispositions_apply_to_the_declaring_increment_edge() {
    let fixture = report_fixture();
    set_availability_record(&fixture, CONTRACT, "state", "Cancelled");
    let cancelled = available_json(&fixture);
    let row = availability_row(&cancelled, "EXPORT-REPORT-1");
    assert_eq!(row["prerequisites"], "unknown");
    assert_eq!(row["read"], json!([identity(CONTRACT)]));

    let mut request = availability_request();
    request["input"]["prerequisite_dispositions"] = json!([{
        "dependent": {"bundle": AVAILABLE_BUNDLE, "planning_id": "EXPORT-REPORT"},
        "prerequisite": {"bundle": AVAILABLE_BUNDLE, "planning_id": "EXPORT-1"},
        "disposition": "met",
        "evidence": "observations.md#contract-replaced",
    }]);
    let disposed = available_request(&fixture, &request);
    assert!(disposed["result"].get("findings").is_none(), "{disposed}");
    for id in ["EXPORT-REPORT-1", "EXPORT-REPORT-PDF-1"] {
        let row = availability_row(&disposed, id);
        assert_eq!(row["prerequisites"], "met", "{row}");
        assert_eq!(
            row["findings"][0]["observations"][0]["evidence"],
            "observations.md#contract-replaced"
        );
    }

    // A member does not declare the inherited edge, so it cannot carry its disposition.
    request["input"]["prerequisite_dispositions"][0]["dependent"]["planning_id"] =
        json!("EXPORT-REPORT-1");
    let misattributed = available_request(&fixture, &request);
    assert_eq!(
        availability_row(&misattributed, "EXPORT-REPORT-1")["prerequisites"],
        "unknown"
    );
    assert_eq!(
        misattributed["result"]["findings"][0]["code"],
        "unverified-disposition-edge"
    );
}

fn execution_cycles(fixture: &Fixture, increment: Option<&str>) -> (Vec<Value>, String) {
    let mut args = vec!["--bundle-id", AVAILABLE_BUNDLE];
    if let Some(increment) = increment {
        args.extend(["--increment", increment]);
    }
    let json = report(
        structure_command(fixture, &args)
            .arg("--json")
            .output()
            .unwrap(),
    );
    let cycles = json["result"]["cycles"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|cycle| cycle["kind"] == "execution")
        .map(|cycle| cycle["path"].clone())
        .collect();
    let text = delivered(structure_command(fixture, &args).output().unwrap());
    (cycles, text)
}

#[test]
fn plan_check_reports_cycles_through_inherited_increment_prerequisites() {
    let fixture = report_fixture();
    let (cycles, _) = execution_cycles(&fixture, None);
    assert!(cycles.is_empty(), "{cycles:?}");

    // An Increment that waits on its own member, a nested Increment or its owner deadlocks.
    for (prerequisite, witness) in [
        (
            REPORT_ITEM,
            json!([
                structure_edge(REPORT_ITEM, "part-of", REPORT),
                structure_edge(REPORT, "depends-on", REPORT_ITEM),
            ]),
        ),
        (
            PDF,
            json!([
                structure_edge(PDF, "part-of", REPORT),
                structure_edge(REPORT, "depends-on", PDF),
            ]),
        ),
        (
            EXPORT_ROOT,
            json!([
                structure_edge(REPORT, "depends-on", EXPORT_ROOT),
                structure_edge(EXPORT_ROOT, "needs-member-outcome", REPORT),
            ]),
        ),
    ] {
        set_availability_record(&fixture, REPORT, "depends_on", &format!("[{prerequisite}]"));
        for scope in [None, Some("EXPORT-REPORT")] {
            let (cycles, text) = execution_cycles(&fixture, scope);
            assert!(
                cycles.contains(&witness),
                "{witness} missing from {cycles:?}"
            );
            assert!(text.contains("execution cycle"), "{text}");
        }
    }

    // Increment prerequisites can also close a cycle across Increments.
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
            &format!("depends_on=[{REPORT_ITEM}]"),
        ],
    );
    set_availability_record(&fixture, REPORT, "depends_on", &format!("[{SETTLE}]"));
    let (cycles, text) = execution_cycles(&fixture, None);
    assert_eq!(
        cycles,
        vec![json!([
            structure_edge(REPORT_ITEM, "part-of", REPORT),
            structure_edge(REPORT, "depends-on", SETTLE),
            structure_edge(SETTLE, "needs-member-outcome", SETTLE_ITEM),
            structure_edge(SETTLE_ITEM, "depends-on", REPORT_ITEM),
        ])]
    );
    assert!(
        text.contains(&format!(
            "  okf://invoice.planning{REPORT_ITEM} part-of okf://invoice.planning{REPORT}"
        )),
        "{text}"
    );

    set_availability_record(&fixture, SETTLE_ITEM, "depends_on", "[]");
    set_availability_record(&fixture, SETTLE, "depends_on", &format!("[{REPORT}]"));
    let (cycles, _) = execution_cycles(&fixture, None);
    assert!(
        cycles.contains(&json!([
            structure_edge(REPORT, "depends-on", SETTLE),
            structure_edge(SETTLE, "depends-on", REPORT),
        ])),
        "{cycles:?}"
    );
}

#[test]
fn placeholders_report_increment_dependents_and_inheriting_members() {
    let fixture = Fixture::new();
    let arch = "/increments/export/arch";
    let reconcile = "/increments/export/reconcile";
    let reconcile_item = "/increments/export/reconcile/tasks/EXPORT-RECONCILE-1-merge";
    structure_add(
        &fixture,
        "/increments/export/tasks/EXPORT-7-ready",
        "WorkItem",
        "EXPORT-7",
        &["--set", "parent=/increments/export"],
    );
    structure_add(
        &fixture,
        arch,
        "Increment",
        "EXPORT-ARCH",
        &["--set", "parent=/increments/export"],
    );
    structure_add(
        &fixture,
        reconcile,
        "Increment",
        "EXPORT-RECONCILE",
        &[
            "--set",
            "parent=/increments/export",
            "--set-yaml",
            &format!("depends_on=[{CONTRACT}, {arch}]"),
        ],
    );
    let needs_planning = |result: &Value, id: &str| {
        result["result"]["needs_planning"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["planning_id"] == id)
            .unwrap_or_else(|| panic!("{id} missing from {result}"))
            .clone()
    };

    // EXPORT-7 is ready elsewhere under the parent and RECONCILE still waits on EXPORT-1.
    let later = available_json(&fixture);
    let row = needs_planning(&later, "EXPORT-ARCH");
    assert_eq!(row["due"], false);
    assert_eq!(
        row["needed_by"],
        json!([{
            "increment": identity(reconcile), "planning_id": "EXPORT-RECONCILE",
            "waits_only_on_placeholder": false,
        }])
    );
    // RECONCILE has no members yet, so it is a placeholder too.
    assert_eq!(needs_planning(&later, "EXPORT-RECONCILE")["due"], false);

    set_availability_record(&fixture, CONTRACT, "state", "Done");
    let due = available_json(&fixture);
    let row = needs_planning(&due, "EXPORT-ARCH");
    assert_eq!(row["due"], true);
    assert_eq!(row["needed_by"][0]["waits_only_on_placeholder"], true);

    structure_add(
        &fixture,
        reconcile_item,
        "WorkItem",
        "EXPORT-RECONCILE-1",
        &["--set", &format!("parent={reconcile}")],
    );
    let detailed = available_json(&fixture);
    let row = needs_planning(&detailed, "EXPORT-ARCH");
    assert_eq!(row["due"], true);
    assert_eq!(
        row["needed_by"],
        json!([
            {
                "increment": identity(reconcile), "planning_id": "EXPORT-RECONCILE",
                "waits_only_on_placeholder": true,
            },
            {
                "work_item": identity(reconcile_item), "planning_id": "EXPORT-RECONCILE-1",
                "waits_only_on_placeholder": true,
                "inherited_from": [{"increment": identity(reconcile), "planning_id": "EXPORT-RECONCILE"}],
            },
        ])
    );
    assert_eq!(
        detailed["result"]["needs_planning"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "{detailed}"
    );
    let member = availability_row(&detailed, "EXPORT-RECONCILE-1");
    assert_eq!(member["prerequisites"], "unmet");
    assert_eq!(
        member["reason"],
        "EXPORT-ARCH is Planned and its outcome is pending. Inherited from EXPORT-RECONCILE."
    );
    let text = delivered(
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE])
            .output()
            .unwrap(),
    );
    for expected in [
        "Needs planning EXPORT-ARCH  due",
        "  Needed by Increment EXPORT-RECONCILE (waits only on this placeholder)",
        "  Needed by EXPORT-RECONCILE-1 through EXPORT-RECONCILE (waits only on this placeholder)",
    ] {
        assert!(text.contains(expected), "{expected} missing from {text}");
    }
}

#[test]
fn dispatch_and_parallel_treat_an_inherited_unmet_prerequisite_as_blocking() {
    let (fixture, _) = prepare_fixture();
    structure_add(&fixture, SETTLE, "Increment", "SETTLE", &[]);
    structure_add(
        &fixture,
        SETTLE_ITEM,
        "WorkItem",
        "SETTLE-1",
        &["--set", &format!("parent={SETTLE}")],
    );
    set_availability_record(
        &fixture,
        EXPORT_ROOT,
        "depends_on",
        &format!("[{SETTLE_ITEM}]"),
    );
    let prepared = report(prepared_flags(&fixture, true).output().unwrap());
    assert_eq!(
        prepared["result"]["batch"]["status"], "blocked",
        "{prepared}"
    );
    for item in prepared["result"]["items"].as_array().unwrap() {
        assert_eq!(item["status"], "blocked", "{item}");
        let prerequisites = finding(item, "prerequisites");
        assert_eq!(prerequisites["status"], "blocked");
        // A row carries its paths once: in its path findings, or in chains without findings.
        let detail = &prerequisites["detail"];
        assert_ne!(
            detail.get("chains").is_some(),
            detail.get("findings").is_some(),
            "{item}"
        );
        let inherited = detail["chains"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(
                detail["findings"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|finding| &finding["chain"]),
            )
            .find(|chain| chain[0]["kind"] == "part-of")
            .unwrap_or_else(|| panic!("no inherited chain in {item}"));
        assert_eq!(
            inherited[1],
            structure_edge(EXPORT_ROOT, "depends-on", SETTLE_ITEM)
        );
        assert!(item.get("context").is_none(), "{item}");
    }
    let parallel_args = [
        "--bundle-id",
        AVAILABLE_BUNDLE,
        "--increment",
        "EXPORT",
        "--builders",
        "2",
        "--execution-file",
        "execution.json",
        "--json",
    ];
    let suggested = report(parallel(&fixture, &parallel_args).output().unwrap());
    assert_eq!(suggested["result"]["batch"], json!([]), "{suggested}");
    for id in ["EXPORT-2", "EXPORT-3"] {
        assert_eq!(candidate(&suggested, id)["status"], "blocked");
    }

    set_availability_record(&fixture, SETTLE_ITEM, "state", "Done");
    let ready = report(prepared_flags(&fixture, true).output().unwrap());
    assert_eq!(ready["result"]["batch"]["status"], "ready", "{ready}");
    let suggested = report(parallel(&fixture, &parallel_args).output().unwrap());
    assert_eq!(
        suggested["result"]["batch"].as_array().unwrap().len(),
        2,
        "{suggested}"
    );

    // The compiled brief lists own prerequisites first, then inherited ones with their owner,
    // and matches the standalone context.
    let items = ready["result"]["items"].as_array().unwrap();
    let invoice = items
        .iter()
        .find(|item| item["planning_id"] == "EXPORT-2")
        .unwrap();
    let direct = fixture.json_report(AVAILABLE_BUNDLE, "EXPORT-2");
    assert_eq!(invoice["context"], direct["result"]["context"]);
    assert_eq!(
        direct["result"]["context"]["brief"]["prerequisites"],
        json!([
            {
                "record": identity(CONTRACT), "planning_id": "EXPORT-1",
                "disposition": "met", "reason": "The recorded prerequisite is Done.",
            },
            {
                "record": identity(SETTLE_ITEM), "planning_id": "SETTLE-1",
                "disposition": "met", "reason": "The recorded prerequisite is Done.",
                "inherited_from": identity(EXPORT_ROOT),
            },
        ])
    );
    let text = fixture.text_report(AVAILABLE_BUNDLE, "EXPORT-2");
    assert!(
        text.contains(&format!(
            "- okf://invoice.planning{SETTLE_ITEM} · SETTLE-1 · met · The recorded prerequisite is Done. · inherited from okf://invoice.planning{EXPORT_ROOT}\n"
        )),
        "{text}"
    );
}

#[test]
fn completion_requires_prerequisites_inherited_from_owners() {
    let fixture = complete_fixture();
    structure_add(&fixture, SETTLE, "Increment", "SETTLE", &[]);
    structure_add(
        &fixture,
        SETTLE_ITEM,
        "WorkItem",
        "SETTLE-1",
        &["--set", &format!("parent={SETTLE}")],
    );
    set_availability_record(
        &fixture,
        COMPLETE_OWNER,
        "depends_on",
        &format!("[{SETTLE_ITEM}]"),
    );
    let request = completion_request(
        "EXPORT-2",
        COMPLETE_CSV_OUTCOME,
        &["evidence/csv-result.md"],
    );
    let refused = completion_rejection(
        complete_json(&fixture, &request, true),
        "prerequisite-not-done",
    );
    let finding = refused["result"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["code"] == "prerequisite-not-done")
        .unwrap();
    assert_eq!(finding["record"], identity(SETTLE_ITEM));
    assert_eq!(finding["inherited_from"], identity(COMPLETE_OWNER));
    let text = complete(&fixture, &["--request", "-", "--dry-run"]);
    let text = with_stdin(text, &serde_json::to_vec(&request).unwrap());
    assert_status(&text, 2);
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(
        text.contains(&format!(
            "    Inherited from invoice.planning:{COMPLETE_OWNER}"
        )),
        "{text}"
    );

    set_availability_record(&fixture, SETTLE_ITEM, "state", "Done");
    let preview = report(complete_json(&fixture, &request, true));
    assert_eq!(preview["result"]["status"], "preview", "{preview}");
}

fn placeholder_timing(fixture: &Fixture) -> Vec<(String, bool)> {
    available_json(fixture)["result"]["needs_planning"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            (
                row["planning_id"].as_str().unwrap().to_owned(),
                row["due"] == true,
            )
        })
        .collect()
}

fn add_placeholder(fixture: &Fixture, id: &str, planning_id: &str, parent: &str, after: &[&str]) {
    let mut extra = vec!["--set".to_owned(), format!("parent={parent}")];
    if !after.is_empty() {
        extra.push("--set-yaml".to_owned());
        extra.push(format!("depends_on=[{}]", after.join(", ")));
    }
    let extra: Vec<_> = extra.iter().map(String::as_str).collect();
    structure_add(fixture, id, "Increment", planning_id, &extra);
}

#[test]
fn placeholder_waits_while_its_own_prerequisite_is_in_progress() {
    // Criterion shape: the placeholder waits on an Active stage that still has ready work.
    let fixture = Fixture::new();
    let followup = "/increments/export/followup";
    let followup_item = "/increments/export/followup/tasks/EXPORT-FOLLOWUP-1-cluster";
    let reconcile = "/increments/export/reconcile";
    structure_add(
        &fixture,
        followup,
        "Increment",
        "EXPORT-FOLLOWUP",
        &[
            "--set",
            "parent=/increments/export",
            "--set",
            "state=Active",
        ],
    );
    structure_add(
        &fixture,
        followup_item,
        "WorkItem",
        "EXPORT-FOLLOWUP-1",
        &["--set", &format!("parent={followup}")],
    );
    add_placeholder(
        &fixture,
        reconcile,
        "EXPORT-RECONCILE",
        "/increments/export",
        &[followup],
    );
    set_availability_record(&fixture, INVOICE, "depends_on", &format!("[{reconcile}]"));
    let later = available_json(&fixture);
    let row = &later["result"]["needs_planning"][0];
    assert_eq!(row["planning_id"], "EXPORT-RECONCILE");
    assert_eq!(row["due"], false, "{later}");
    // EXPORT-2 also waits on EXPORT-FOLLOWUP through the placeholder.
    assert_eq!(row["needed_by"][0]["planning_id"], "EXPORT-2");
    assert_eq!(row["needed_by"][0]["waits_only_on_placeholder"], false);

    // Nothing else under EXPORT is ready while EXPORT-FOLLOWUP is still Active: plan ahead.
    set_availability_record(&fixture, followup_item, "state", "Active");
    assert_eq!(
        placeholder_timing(&fixture),
        vec![("EXPORT-RECONCILE".to_owned(), true)]
    );
    let due = available_json(&fixture);
    assert_eq!(
        due["result"]["needs_planning"][0]["needed_by"][0]["waits_only_on_placeholder"],
        false
    );

    // Once its own prerequisite is delivered, the dependent waits only on the placeholder.
    set_availability_record(&fixture, followup_item, "state", "Done");
    set_availability_record(&fixture, followup, "state", "Done");
    let settled = available_json(&fixture);
    let row = &settled["result"]["needs_planning"][0];
    assert_eq!(row["due"], true);
    assert_eq!(row["needed_by"][0]["waits_only_on_placeholder"], true);
}

#[test]
fn placeholder_timing_keeps_unusable_prerequisite_declarations_visible() {
    let fixture = Fixture::new();
    let owner = "/increments/export";
    let placeholder = "/increments/export/archive";
    add_placeholder(&fixture, placeholder, "EXPORT-ARCHIVE", owner, &[]);
    set_availability_record(&fixture, INVOICE, "depends_on", &format!("[{placeholder}]"));

    let inspect = |due: bool, waits_only: bool| {
        let result = available_json(&fixture);
        let row = &result["result"]["needs_planning"][0];
        assert_eq!(row["planning_id"], "EXPORT-ARCHIVE");
        assert_eq!(row["due"], due, "{result}");
        assert_eq!(
            row["needed_by"][0]["waits_only_on_placeholder"], waits_only,
            "{result}",
        );
        result
    };
    inspect(true, true);
    for record in [placeholder, owner] {
        set_availability_record(&fixture, record, "depends_on", "unusable-value");
        let result = inspect(false, false);
        assert!(
            result["result"]["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|finding| {
                    finding["code"] == "invalid-planning-field"
                        && finding["record"]["id"] == record
                        && finding["field"] == "depends_on"
                }),
            "{result}"
        );
        set_availability_record(&fixture, record, "depends_on", "[]");
        inspect(true, true);
    }
}

#[test]
fn unknown_member_state_does_not_establish_a_placeholder() {
    let fixture = Fixture::new();
    let owner = "/increments/export";
    let placeholder = "/increments/export/archive";
    let member = "/increments/export/archive/tasks/EXPORT-ARCHIVE-1-details";
    add_placeholder(&fixture, placeholder, "EXPORT-ARCHIVE", owner, &[]);
    set_availability_record(&fixture, INVOICE, "depends_on", &format!("[{placeholder}]"));
    structure_add(
        &fixture,
        member,
        "WorkItem",
        "EXPORT-ARCHIVE-1",
        &["--set", &format!("parent={placeholder}")],
    );
    set_availability_record(&fixture, member, "state", "Unrecognized");
    let incomplete = available_json(&fixture);
    assert_eq!(incomplete["scope"]["complete"], false);
    assert!(
        incomplete["result"].get("needs_planning").is_none(),
        "{incomplete}"
    );
    assert!(
        incomplete["result"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| {
                finding["code"] == "invalid-planning-field"
                    && finding["record"]["id"] == member
                    && finding["field"] == "state"
            }),
        "{incomplete}"
    );

    set_availability_record(&fixture, member, "state", "Done");
    assert_eq!(
        placeholder_timing(&fixture),
        vec![("EXPORT-ARCHIVE".to_owned(), true)]
    );
}

#[test]
fn chained_placeholders_wait_until_the_earlier_stage_has_started() {
    let fixture = Fixture::new();
    let root = "/increments/root";
    let root_item = "/increments/root/tasks/ROOT-1-survey";
    let [intent, arch, tech, recon] =
        ["intent", "arch", "tech", "recon"].map(|name| format!("{root}/{name}"));
    structure_add(
        &fixture,
        root,
        "Increment",
        "ROOT",
        &["--set", "state=Active"],
    );
    structure_add(
        &fixture,
        root_item,
        "WorkItem",
        "ROOT-1",
        &["--set", &format!("parent={root}"), "--set", "state=Active"],
    );
    add_placeholder(&fixture, &intent, "ROOT-INTENT", root, &[root_item]);
    add_placeholder(&fixture, &arch, "ROOT-ARCH", root, &[&intent]);
    add_placeholder(&fixture, &tech, "ROOT-TECH", root, &[&arch]);
    add_placeholder(
        &fixture,
        &recon,
        "ROOT-RECON",
        root,
        &[&intent, &arch, &tech],
    );
    let timing = |due: &[&str]| {
        let mut expected: Vec<_> = ["ROOT-ARCH", "ROOT-INTENT", "ROOT-RECON", "ROOT-TECH"]
            .into_iter()
            .map(|id| (id.to_owned(), due.contains(&id)))
            .collect();
        expected.sort_by_key(|(id, due)| (!due, id.clone()));
        expected
    };
    // Only the stage after the Active ROOT-1 is due; later stages wait for INTENT to start.
    assert_eq!(placeholder_timing(&fixture), timing(&["ROOT-INTENT"]));
    set_availability_record(&fixture, root_item, "state", "Done");
    assert_eq!(placeholder_timing(&fixture), timing(&["ROOT-INTENT"]));
}

#[test]
fn placeholder_under_a_blocked_parent_plans_ahead_only_while_its_prerequisite_runs() {
    let fixture = Fixture::new();
    let parent = "/increments/release";
    let sibling = "/increments/release/tasks/RELEASE-1-notes";
    let placeholder = "/increments/release/rollout";
    structure_add(
        &fixture,
        parent,
        "Increment",
        "RELEASE",
        &["--set-yaml", &format!("depends_on=[{CONTRACT}]")],
    );
    structure_add(
        &fixture,
        sibling,
        "WorkItem",
        "RELEASE-1",
        &["--set", &format!("parent={parent}")],
    );
    add_placeholder(
        &fixture,
        placeholder,
        "RELEASE-ROLLOUT",
        parent,
        &[CONTRACT],
    );
    // EXPORT-1 is Active and blocks every sibling, so nothing under RELEASE is ready.
    assert_eq!(
        availability_row(&available_json(&fixture), "RELEASE-1")["prerequisites"],
        "unmet"
    );
    assert_eq!(
        placeholder_timing(&fixture),
        vec![("RELEASE-ROLLOUT".to_owned(), true)]
    );
    // A prerequisite that has not started keeps the placeholder later.
    set_availability_record(&fixture, CONTRACT, "state", "Planned");
    assert_eq!(
        placeholder_timing(&fixture),
        vec![("RELEASE-ROLLOUT".to_owned(), false)]
    );
    // The inherited prerequisite gates it the same way without its own declaration.
    set_availability_record(&fixture, placeholder, "depends_on", "[]");
    assert_eq!(
        placeholder_timing(&fixture),
        vec![("RELEASE-ROLLOUT".to_owned(), false)]
    );
}

#[test]
fn only_the_assessed_items_own_inherited_edge_names_its_owner() {
    let fixture = Fixture::new();
    let first = "/increments/export/first";
    let first_item = "/increments/export/first/tasks/EXPORT-FIRST-1-draft";
    let second = "/increments/export/second";
    let second_item = "/increments/export/second/tasks/EXPORT-SECOND-1-review";
    structure_add(
        &fixture,
        first,
        "Increment",
        "EXPORT-FIRST",
        &[
            "--set",
            "parent=/increments/export",
            "--set-yaml",
            &format!("depends_on=[{second_item}]"),
        ],
    );
    structure_add(
        &fixture,
        first_item,
        "WorkItem",
        "EXPORT-FIRST-1",
        &["--set", &format!("parent={first}")],
    );
    structure_add(
        &fixture,
        second,
        "Increment",
        "EXPORT-SECOND",
        &["--set", "parent=/increments/export"],
    );
    structure_add(
        &fixture,
        second_item,
        "WorkItem",
        "EXPORT-SECOND-1",
        &[
            "--set",
            &format!("parent={second}"),
            "--set-yaml",
            &format!("depends_on=[{first_item}]"),
        ],
    );
    let result = available_json(&fixture);
    let first_row = availability_row(&result, "EXPORT-FIRST-1");
    assert!(
        first_row["reason"]
            .as_str()
            .unwrap()
            .contains("Inherited from EXPORT-FIRST."),
        "{first_row}"
    );
    let second_row = availability_row(&result, "EXPORT-SECOND-1");
    assert!(
        !second_row["reason"]
            .as_str()
            .unwrap()
            .contains("Inherited from"),
        "{second_row}"
    );
    // The chain still shows the inheritance deeper in the explanation. A row with path findings
    // carries its chains only in those findings.
    assert!(second_row.get("chains").is_none(), "{second_row}");
    assert!(
        second_row["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["chain"][1] == structure_edge(first_item, "part-of", first)),
        "{second_row}"
    );
}

#[test]
fn orphan_work_items_are_unchanged_without_increment_prerequisites() {
    let fixture = Fixture::new();
    // An Increment without a Planning ID leaves the population incomplete.
    fixture.okf(
        AVAILABLE_BUNDLE,
        &[
            "add",
            "/increments/loose",
            "--type",
            "Increment",
            "--title",
            "Loose",
            "--set",
            "state=Planned",
        ],
    );
    structure_add(
        &fixture,
        "/increments/export/tasks/EXPORT-8-unowned",
        "WorkItem",
        "EXPORT-8",
        &[],
    );
    structure_add(
        &fixture,
        "/increments/export/tasks/EXPORT-9-stray",
        "WorkItem",
        "EXPORT-9",
        &["--set", "parent=/increments/absent"],
    );
    let result = available_json(&fixture);
    assert_eq!(result["scope"]["complete"], false);
    for id in ["EXPORT-8", "EXPORT-9"] {
        let row = availability_row(&result, id);
        assert_eq!(row["prerequisites"], "met", "{row}");
        assert_eq!(row["reason"], "All recorded prerequisites are met.");
        assert_eq!(row["read"], json!([]));
    }
}
