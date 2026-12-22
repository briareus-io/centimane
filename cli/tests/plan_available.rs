#![cfg(unix)]

mod common;
#[expect(
    dead_code,
    reason = "each test crate uses a subset of the plan fixtures"
)]
mod plan_support;

use common::*;
use plan_support::available::*;
use plan_support::*;
use serde_json::{Value, json};
use std::fs;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::Stdio;

fn assert_compact_report(full: &Value, compact: &Value) {
    let mut expected = full.clone();
    expected["result"]["view"] = json!("compact");
    for row in expected["result"]["work_items"].as_array_mut().unwrap() {
        *row = json!({
            "work_item": row["work_item"],
            "planning_id": row["planning_id"],
            "prerequisites": row["prerequisites"],
        });
    }
    assert_eq!(*compact, expected);
}

#[test]
fn compact_availability_matches_full_dispositions_and_supports_both_input_forms() {
    let fixture = Fixture::new();
    let (full, _) = check_availability_parity(&fixture, &availability_request());
    let mut input = availability_request();
    input["input"]["compact"] = json!(true);
    let compact = report(with_stdin(
        availability(&fixture, &["--request", "-", "--json"]),
        &serde_json::to_vec(&input).unwrap(),
    ));
    let flags = [
        "--bundle-id",
        AVAILABLE_BUNDLE,
        "--increment",
        "EXPORT",
        "--compact",
    ];
    assert_eq!(
        report(
            availability(&fixture, &flags)
                .arg("--json")
                .output()
                .unwrap()
        ),
        compact
    );
    assert_compact_report(&full, &compact);

    let text = delivered(availability(&fixture, &flags).output().unwrap());
    assert!(text.contains("EXPORT-2  unmet") && text.contains(INVOICE));
    assert!(!text.contains(CONTRACT));
}

#[test]
fn selected_availability_explains_one_planned_item_and_reports_lookup_results() {
    let fixture = Fixture::new();
    let (full, _) = check_availability_parity(&fixture, &availability_request());
    let mut request = availability_request();
    request["input"] = json!({
        "record": {"bundle": AVAILABLE_BUNDLE, "planning_id": "EXPORT-2"},
    });
    let selected = report(with_stdin(
        availability(&fixture, &["--request", "-", "--json"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    let run = |record| {
        report(
            availability(
                &fixture,
                &[
                    "--bundle-id",
                    AVAILABLE_BUNDLE,
                    "--record",
                    record,
                    "--json",
                ],
            )
            .output()
            .unwrap(),
        )
    };
    assert_eq!(run("EXPORT-2"), selected);
    assert_eq!(selected["scope"], full["scope"]);
    assert_eq!(selected["result"]["view"], "record");
    assert_eq!(selected["result"]["selection"]["status"], "resolved");
    assert_eq!(selected["result"]["recorded_state"], "Planned");
    let expected = json!([availability_row(&full, "EXPORT-2")]);
    assert_eq!(selected["result"]["work_items"], expected);
    assert_eq!(run(INVOICE)["result"]["work_items"], expected);
    assert!(selected["result"].get("needs_planning").is_none());

    let active = run("EXPORT-1");
    assert_eq!(active["result"]["recorded_state"], "Active");
    assert_eq!(active["result"]["work_items"], json!([]));
    let text = delivered(
        availability(
            &fixture,
            &["--bundle-id", AVAILABLE_BUNDLE, "--record", "EXPORT-1"],
        )
        .output()
        .unwrap(),
    );
    assert!(text.contains("WorkItem EXPORT-1") && text.contains("Recorded state Active"));
    assert_eq!(run("EXPORT")["result"]["selection"]["status"], "wrong-type");
    assert_eq!(
        run("EXPORT-200")["result"]["selection"]["status"],
        "not-found"
    );
}

#[test]
fn availability_preserves_known_blockers_and_unknown_edges_in_every_cli_form() {
    let fixture = Fixture::new();
    let request = availability_request();
    let (initial, text) = check_availability_parity(&fixture, &request);
    let row = availability_row(&initial, "EXPORT-2");
    assert_eq!(initial["scope"]["complete"], true);
    assert_eq!(row["prerequisites"], "unmet");
    assert_eq!(
        row["reason"],
        "EXPORT-1 is Active and its outcome is pending."
    );
    assert_eq!(
        row["chains"],
        json!([[{
            "from": {"bundle":AVAILABLE_BUNDLE,"id":INVOICE},
            "kind": "depends-on",
            "to": {"bundle":AVAILABLE_BUNDLE,"id":CONTRACT},
        }]])
    );
    assert_eq!(row["read"], json!([]));
    assert!(text.contains("EXPORT-2  unmet") && text.contains(CONTRACT));

    let mut explicit_empty = request.clone();
    explicit_empty["input"]["prerequisite_dispositions"] = json!([]);
    assert_eq!(
        report(with_stdin(
            availability(&fixture, &["--request", "-", "--json"]),
            &serde_json::to_vec(&explicit_empty).unwrap(),
        )),
        initial
    );

    let missing = "/increments/contracts/tasks/CONTRACTS-9-missing";
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{CONTRACT}, {missing}]"),
    );
    let before = fs::read(
        fixture
            .cwd
            .join("invoice")
            .join(format!("{}.md", &INVOICE[1..])),
    )
    .unwrap();
    let (incomplete, text) = check_availability_parity(&fixture, &request);
    let row = availability_row(&incomplete, "EXPORT-2");
    assert_eq!(incomplete["scope"]["complete"], false);
    assert_compact_report(
        &incomplete,
        &report(
            availability(
                &fixture,
                &[
                    "--bundle-id",
                    AVAILABLE_BUNDLE,
                    "--increment",
                    "EXPORT",
                    "--compact",
                    "--json",
                ],
            )
            .output()
            .unwrap(),
        ),
    );
    assert_eq!(row["prerequisites"], "unmet");
    assert!(row.get("chains").is_none(), "{row}");
    assert_eq!(row["findings"][0]["chain"][0]["to"]["id"], CONTRACT);
    assert_eq!(row["findings"][1]["chain"][0]["to"]["id"], missing);
    assert_eq!(row["findings"][0]["disposition"], "unmet");
    assert_eq!(row["findings"][1]["disposition"], "unknown");
    assert!(
        text.contains("scope incomplete")
            && text.contains("EXPORT-2  unmet")
            && text.contains(missing)
    );
    assert_eq!(
        before,
        fs::read(
            fixture
                .cwd
                .join("invoice")
                .join(format!("{}.md", &INVOICE[1..]))
        )
        .unwrap()
    );
}

#[test]
fn availability_uses_explicit_edge_evidence_and_retains_both_sides_of_contradictions() {
    let fixture = Fixture::new();
    set_availability_record(&fixture, CONTRACT, "state", "Cancelled");
    let mut request = availability_request();
    let run = |request: &Value| {
        report(with_stdin(
            availability(&fixture, &["--request", "-", "--json"]),
            &serde_json::to_vec(request).unwrap(),
        ))
    };
    let cancelled = run(&request);
    let row = availability_row(&cancelled, "EXPORT-2");
    assert_eq!(row["prerequisites"], "unknown");
    assert_eq!(row["read"][0]["id"], CONTRACT);

    request["input"]["prerequisite_dispositions"] = json!([{
        "dependent":{"bundle":AVAILABLE_BUNDLE,"planning_id":"EXPORT-2"},
        "prerequisite":{"bundle":AVAILABLE_BUNDLE,"planning_id":"EXPORT-1"},
        "disposition":"unmet",
        "evidence":"observations.md#contract-withdrawn",
    }]);
    let outcome = run(&request);
    let row = availability_row(&outcome, "EXPORT-2");
    assert_eq!(row["prerequisites"], "unmet");
    assert_eq!(row["findings"][0]["recorded_state"], "Cancelled");
    assert_eq!(
        row["findings"][0]["observations"][0]["evidence"],
        "observations.md#contract-withdrawn"
    );

    set_availability_record(&fixture, CONTRACT, "state", "Done");
    let contradiction = run(&request);
    let row = availability_row(&contradiction, "EXPORT-2");
    assert_eq!(row["prerequisites"], "unknown");
    assert_eq!(row["findings"][0]["recorded_state"], "Done");
    assert_eq!(
        row["findings"][0]["observations"][0]["disposition"],
        "unmet"
    );

    request["input"]["prerequisite_dispositions"][0]["prerequisite"]["planning_id"] =
        json!("EXPORT-9");
    let unresolved = run(&request);
    assert_eq!(
        availability_row(&unresolved, "EXPORT-2")["prerequisites"],
        "met"
    );
    assert_eq!(
        unresolved["result"]["findings"][0]["prerequisite"]["status"],
        "not-found"
    );

    let replacement = "/increments/export/tasks/EXPORT-4-replacement";
    fixture.okf(
        AVAILABLE_BUNDLE,
        &[
            "add",
            replacement,
            "--type",
            "WorkItem",
            "--title",
            "Replacement",
            "--set",
            "planning_id=EXPORT-4",
            "--set",
            "state=Done",
            "--set",
            "parent=/increments/export",
        ],
    );
    // The replacement's delivered outcome ends traversal, even if its own past edge is pending.
    set_availability_record(&fixture, CONTRACT, "state", "Active");
    set_availability_record(
        &fixture,
        replacement,
        "depends_on",
        &format!("[{CONTRACT}]"),
    );
    set_availability_record(&fixture, INVOICE, "depends_on", &format!("[{replacement}]"));
    let (delivered, text) = check_availability_parity(&fixture, &availability_request());
    let row = availability_row(&delivered, "EXPORT-2");
    assert_eq!(row["prerequisites"], "met");
    assert!(row.get("chains").is_none(), "{row}");
    assert_eq!(row["findings"].as_array().unwrap().len(), 1);
    assert_eq!(row["findings"][0]["chain"].as_array().unwrap().len(), 1);
    assert_eq!(row["findings"][0]["disposition"], "met");
    assert_eq!(row["findings"][0]["recorded_state"], "Done");
    assert_eq!(row["findings"][0]["chain"][0]["to"]["id"], replacement);
    assert!(text.contains("EXPORT-4 is Done.") && text.contains(replacement));
    assert!(!text.contains("EXPORT-1 is Active"));

    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{replacement}, {CONTRACT}]"),
    );
    let mixed = run(&availability_request());
    let row = availability_row(&mixed, "EXPORT-2");
    assert_eq!(row["prerequisites"], "unmet");
    assert_eq!(row["findings"][0]["disposition"], "met");
    assert_eq!(row["findings"][0]["chain"][0]["to"]["id"], replacement);
    assert_eq!(row["findings"][1]["disposition"], "unmet");
    assert_eq!(row["findings"][1]["recorded_state"], "Active");
}

#[test]
fn availability_follows_moved_increments_and_preserves_selection_coverage() {
    let fixture = Fixture::new();
    let old = fixture.cwd.join("invoice/increments/export");
    let new = fixture.cwd.join("invoice/increments/moved");
    fs::rename(old.with_extension("md"), new.with_extension("md")).unwrap();
    fs::rename(old, new).unwrap();
    let invoice = "/increments/moved/tasks/EXPORT-2-write-csv";
    for path in [invoice, "/increments/moved/tasks/EXPORT-1-contract"] {
        set_availability_record(&fixture, path, "parent", "/increments/moved");
    }
    set_availability_record(
        &fixture,
        invoice,
        "depends_on",
        "[/increments/moved/tasks/EXPORT-1-contract]",
    );
    let flags = |selector| {
        availability(
            &fixture,
            &[
                "--bundle-id",
                AVAILABLE_BUNDLE,
                "--increment",
                selector,
                "--json",
            ],
        )
    };
    let selected = report(flags("EXPORT").output().unwrap());
    assert_eq!(
        selected["result"]["selection"]["record"]["id"],
        "/increments/moved"
    );
    assert_eq!(
        selected["scope"]["requested"],
        json!([{"bundle":AVAILABLE_BUNDLE}])
    );
    assert_eq!(
        availability_row(&selected, "EXPORT-2")["prerequisites"],
        "unmet"
    );
    for (selector, expected) in [
        ("/increments/moved", "resolved"),
        ("/increments/export", "not-found"),
        ("EXPORT-2", "wrong-type"),
    ] {
        let result = report(flags(selector).output().unwrap());
        assert_eq!(
            result["result"]["selection"]["status"], expected,
            "{result}"
        );
    }
    let partial = r#"
case " $* " in
    *" search "*)
        "$CENTIMANE_TEST_NATIVE_OKF" "$@" | sed 's/"scan_complete":true/"scan_complete":false/'
        exit 0
        ;;
esac
"#;
    let by_id = report(fixture.interpose(&mut flags("EXPORT"), partial));
    assert_eq!(by_id["scope"]["complete"], false);
    assert_eq!(by_id["result"]["selection"]["status"], "unresolved");
    let exact = report(fixture.interpose(&mut flags("/increments/moved"), partial));
    assert_eq!(exact["scope"]["complete"], false);
    assert_eq!(exact["result"]["selection"]["status"], "resolved");
    assert_eq!(
        availability_row(&exact, "EXPORT-2")["prerequisites"],
        "unmet"
    );
}

#[test]
fn availability_reports_execution_cycles_with_membership_witnesses_and_guards_the_snapshot() {
    let fixture = Fixture::new();
    set_availability_record(&fixture, INVOICE, "depends_on", "[/increments/export]");
    let flags = [
        "--bundle-id",
        AVAILABLE_BUNDLE,
        "--increment",
        "EXPORT",
        "--json",
    ];
    let result = report(availability(&fixture, &flags).output().unwrap());
    assert_compact_report(
        &result,
        &report(
            availability(&fixture, &flags)
                .arg("--compact")
                .output()
                .unwrap(),
        ),
    );
    let row = availability_row(&result, "EXPORT-2");
    // A pending independent member establishes a known blocker alongside the cycle.
    assert_eq!(row["prerequisites"], "unmet");
    assert!(row["findings"].as_array().unwrap().iter().any(|finding| {
        finding["disposition"] == "unknown"
            && finding["chain"][1]["kind"] == "needs-member-outcome"
            && finding["chain"][1]["to"]["id"] == INVOICE
    }));
    set_availability_record(&fixture, CONTRACT, "state", "Done");
    let result = report(availability(&fixture, &flags).output().unwrap());
    assert_compact_report(
        &result,
        &report(
            availability(&fixture, &flags)
                .arg("--compact")
                .output()
                .unwrap(),
        ),
    );
    assert_eq!(
        availability_row(&result, "EXPORT-2")["prerequisites"],
        "unknown"
    );

    let changed = fixture.interpose(
        &mut availability(&fixture, &flags),
        r#"
case " $* " in
    *" graph "*)
        "$CENTIMANE_TEST_NATIVE_OKF" "$@"
        printf '\nMutation between baseline reads.\n' >> invoice/increments/export.md
        exit 0
        ;;
esac
"#,
    );
    let changed = report(changed);
    assert_eq!(changed["scope"]["complete"], false);
    assert!(
        changed["scope"]["unavailable"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("baseline changed")
    );
    assert_eq!(changed["result"]["selection"]["status"], "unresolved");
    assert_eq!(changed["result"]["work_items"], json!([]));
}

#[test]
fn availability_reports_usage_execution_and_stdout_failures() {
    let fixture = Fixture::new();
    for output in [
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--request", "-"])
            .output().unwrap(),
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--record", "EXPORT-2", "--compact"])
            .output().unwrap(),
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--record", "EXPORT-2", "--increment", "EXPORT"])
            .output().unwrap(),
        availability(&fixture, &["--compact", "--request", "-"])
            .output().unwrap(),
        with_stdin(availability(&fixture, &["--request", "-"]), br#"{"operation":"context","scope":[{"bundle":"invoice.planning"}],"input":{}}"#),
        with_stdin(availability(&fixture, &["--request", "-"]), br#"{"operation":"available-work","scope":[{"bundle":"invoice.planning"}],"input":{"prerequisite_dispositions":[],"prerequisite_dispositions":[]}}"#),
        with_stdin(availability(&fixture, &["--request", "-"]), br#"{"operation":"available-work","scope":[{"bundle":"invoice.planning"}],"input":{"compact":true,"record":{"bundle":"invoice.planning","planning_id":"EXPORT-2"}}}"#),
    ] {
        assert_status(&output, 2);
        assert!(output.stdout.is_empty() && !output.stderr.is_empty());
    }

    let args = ["--bundle-id", AVAILABLE_BUNDLE, "--json"];
    let output = availability(&fixture, &args)
        .env("PATH", "")
        .output()
        .unwrap();
    assert_status(&output, 1);
    assert!(output.stdout.is_empty() && !output.stderr.is_empty());
    let (socket, peer) = UnixStream::pair().unwrap();
    drop(peer);
    let output = availability(&fixture, &args)
        .stdout(Stdio::from(OwnedFd::from(socket)))
        .output()
        .unwrap();
    assert_status(&output, 1);
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot write standard output"));
}

#[test]
fn availability_text_attributes_supplied_evidence_to_its_entire_branch() {
    let fixture = Fixture::new();
    let serialization = "/increments/export/tasks/EXPORT-3-serialization";
    let combined = "/increments/export/tasks/EXPORT-4-combined";
    for (id, planning_id, prerequisites) in [
        (serialization, "EXPORT-3", vec![CONTRACT]),
        (combined, "EXPORT-4", vec![INVOICE, serialization]),
    ] {
        fixture.okf(
            AVAILABLE_BUNDLE,
            &[
                "add",
                id,
                "--type",
                "WorkItem",
                "--title",
                planning_id,
                "--set",
                &format!("planning_id={planning_id}"),
                "--set",
                "state=Planned",
                "--set",
                "parent=/increments/export",
            ],
        );
        set_availability_record(
            &fixture,
            id,
            "depends_on",
            &format!("[{}]", prerequisites.join(", ")),
        );
    }
    set_availability_record(&fixture, CONTRACT, "state", "Cancelled");
    let mut request = availability_request();
    request["input"]["prerequisite_dispositions"] = json!([
        {
            "dependent":{"bundle":AVAILABLE_BUNDLE,"planning_id":"EXPORT-2"},
            "prerequisite":{"bundle":AVAILABLE_BUNDLE,"planning_id":"EXPORT-1"},
            "disposition":"met",
            "evidence":"observations.md#naming-only",
        },
        {
            "dependent":{"bundle":AVAILABLE_BUNDLE,"planning_id":"EXPORT-3"},
            "prerequisite":{"bundle":AVAILABLE_BUNDLE,"planning_id":"EXPORT-9"},
            "disposition":"met",
            "evidence":"observations.md#incorrect-endpoint",
        }
    ]);
    let bytes = serde_json::to_vec(&request).unwrap();
    let result = report(with_stdin(
        availability(&fixture, &["--request", "-", "--json"]),
        &bytes,
    ));
    let combined_row = availability_row(&result, "EXPORT-4");
    assert_eq!(combined_row["prerequisites"], "unmet");
    let findings = combined_row["findings"].as_array().unwrap();
    assert!(findings.iter().any(|finding| {
        finding["disposition"] == "met"
            && finding["chain"][0]["from"]["id"] == combined
            && finding["chain"][0]["to"]["id"] == INVOICE
            && finding["chain"][1]["to"]["id"] == CONTRACT
    }));
    assert!(findings.iter().any(|finding| {
        finding["disposition"] == "unknown"
            && finding["chain"][0]["to"]["id"] == serialization
            && finding["chain"][1]["to"]["id"] == CONTRACT
    }));
    let text = delivered(with_stdin(
        availability(&fixture, &["--request", "-"]),
        &bytes,
    ));
    assert!(
        text.contains(&format!(
            "  met (recorded Cancelled) · EXPORT-1 is Cancelled and the supplied disposition is met.\n    {AVAILABLE_BUNDLE}:{combined} depends-on {AVAILABLE_BUNDLE}:{INVOICE}\n    {AVAILABLE_BUNDLE}:{INVOICE} depends-on {AVAILABLE_BUNDLE}:{CONTRACT}\n    Supplied met from observations.md#naming-only"
        )),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "  unknown (recorded Cancelled) · EXPORT-1 is Cancelled and has no confirmed prerequisite disposition.\n    {AVAILABLE_BUNDLE}:{combined} depends-on {AVAILABLE_BUNDLE}:{serialization}\n    {AVAILABLE_BUNDLE}:{serialization} depends-on {AVAILABLE_BUNDLE}:{CONTRACT}"
        )),
        "{text}"
    );
    assert!(
        text.contains("invoice.planning:EXPORT-3 depends-on invoice.planning:EXPORT-9 (supplied met from observations.md#incorrect-endpoint)")
            && text.contains("prerequisite invoice.planning:EXPORT-9 · not-found"),
        "{text}"
    );
}

#[test]
fn availability_rejects_inconsistent_native_edge_endpoints_but_keeps_independent_evidence() {
    let fixture = Fixture::new();
    let blocker = "/increments/export/tasks/EXPORT-3-blocker";
    fixture.okf(
        AVAILABLE_BUNDLE,
        &[
            "add",
            blocker,
            "--type",
            "WorkItem",
            "--title",
            "Independent blocker",
            "--set",
            "planning_id=EXPORT-3",
            "--set",
            "state=Active",
            "--set",
            "parent=/increments/export",
        ],
    );
    set_availability_record(&fixture, CONTRACT, "state", "Done");
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{CONTRACT}, {blocker}]"),
    );
    let result = report(fixture.interpose(
        &mut availability(
            &fixture,
            &[
                "--bundle-id",
                AVAILABLE_BUNDLE,
                "--increment",
                "EXPORT",
                "--json",
            ],
        ),
        &format!(
            r#"
case " $* " in
    *" graph "*)
        "$CENTIMANE_TEST_NATIVE_OKF" "$@" | sed 's|"target":"{CONTRACT}"|"target":"/unrelated"|g'
        exit 0
        ;;
esac
"#
        ),
    ));
    assert_eq!(result["scope"]["complete"], false);
    let row = availability_row(&result, "EXPORT-2");
    assert_eq!(row["prerequisites"], "unmet");
    assert_eq!(row["findings"][0]["disposition"], "unknown");
    assert_eq!(row["findings"][0]["chain"][0]["to"]["id"], CONTRACT);
    assert_eq!(row["findings"][1]["disposition"], "unmet");
    assert_eq!(row["findings"][1]["chain"][0]["to"]["id"], blocker);
    let finding = &result["result"]["findings"][0];
    assert_eq!(finding["code"], "unresolved-relationship");
    assert!(
        finding["reason"]
            .as_str()
            .unwrap()
            .contains("inconsistent endpoint")
    );
}

#[test]
fn availability_reports_placeholder_increments_until_they_are_detailed() {
    let fixture = Fixture::new();
    let placeholder = "/increments/export/archive";
    let initial = report(
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--json"])
            .output()
            .unwrap(),
    );
    assert!(initial["result"].get("needs_planning").is_none());

    fixture.okf(
        AVAILABLE_BUNDLE,
        &[
            "add",
            placeholder,
            "--type",
            "Increment",
            "--title",
            "Archive exports",
            "--set",
            "planning_id=EXPORT-ARCHIVE",
            "--set",
            "state=Planned",
            "--set",
            "parent=/increments/export",
            "--set-yaml",
            "checkpoint={outcome: Exports are archived., integration_check: An archived export reads back.}",
        ],
    );
    set_availability_record(&fixture, CONTRACT, "state", "Done");
    let later = report(
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(availability_row(&later, "EXPORT-2")["prerequisites"], "met");
    assert_eq!(
        later["result"]["needs_planning"],
        json!([{
            "increment": {"bundle": AVAILABLE_BUNDLE, "id": placeholder},
            "planning_id": "EXPORT-ARCHIVE",
            "due": false,
            "reason": "Placeholder Increment without Planned or Active WorkItems; advisory estimate suggests planning later unless needed and ready sooner.",
            "needed_by": [],
        }])
    );

    let later_text = delivered(
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--compact"])
            .output()
            .unwrap(),
    );
    assert!(later_text.contains("Needs planning EXPORT-ARCHIVE  later"));
    assert!(later_text.contains("advisory estimate suggests planning later"));
    assert!(later_text.contains("unless needed and ready sooner"));

    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{CONTRACT}, {placeholder}]"),
    );
    let due = report(
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(availability_row(&due, "EXPORT-2")["prerequisites"], "unmet");
    assert_compact_report(
        &due,
        &report(
            availability(
                &fixture,
                &["--bundle-id", AVAILABLE_BUNDLE, "--compact", "--json"],
            )
            .output()
            .unwrap(),
        ),
    );
    let row = &due["result"]["needs_planning"][0];
    assert_eq!(row["due"], true);
    assert_eq!(
        row["reason"],
        "Placeholder Increment without Planned or Active WorkItems; advisory estimate suggests planning now if needed and ready."
    );
    assert_eq!(
        row["needed_by"],
        json!([{
            "work_item": {"bundle": AVAILABLE_BUNDLE, "id": INVOICE},
            "planning_id": "EXPORT-2",
            "waits_only_on_placeholder": true,
        }])
    );
    let text = delivered(
        availability(
            &fixture,
            &["--bundle-id", AVAILABLE_BUNDLE, "--increment", "EXPORT"],
        )
        .output()
        .unwrap(),
    );
    assert!(
        text.contains("Needs planning EXPORT-ARCHIVE  due"),
        "{text}"
    );
    assert!(text.contains("advisory estimate suggests planning now"));
    assert!(text.contains("if needed and ready"));
    assert!(text.contains("Needed by EXPORT-2 (waits only on this placeholder)"));

    fixture.okf(
        AVAILABLE_BUNDLE,
        &[
            "add",
            "/increments/export/archive/tasks/EXPORT-ARCHIVE-1-copy",
            "--type",
            "WorkItem",
            "--title",
            "Copy exports",
            "--set",
            "planning_id=EXPORT-ARCHIVE-1",
            "--set",
            "state=Planned",
            "--set",
            &format!("parent={placeholder}"),
        ],
    );
    let detailed = report(
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--json"])
            .output()
            .unwrap(),
    );
    assert!(
        detailed["result"].get("needs_planning").is_none(),
        "{detailed}"
    );
}

fn add_increment(fixture: &Fixture, id: &str, planning_id: &str, parent: &str) {
    fixture.okf(
        AVAILABLE_BUNDLE,
        &[
            "add",
            id,
            "--type",
            "Increment",
            "--title",
            planning_id,
            "--set",
            &format!("planning_id={planning_id}"),
            "--set",
            "state=Planned",
            "--set",
            &format!("parent={parent}"),
            "--set-yaml",
            "checkpoint={outcome: Delivered., integration_check: Read back.}",
        ],
    );
}

fn add_work_item(fixture: &Fixture, id: &str, planning_id: &str, parent: &str) {
    fixture.okf(
        AVAILABLE_BUNDLE,
        &[
            "add",
            id,
            "--type",
            "WorkItem",
            "--title",
            planning_id,
            "--set",
            &format!("planning_id={planning_id}"),
            "--set",
            "state=Planned",
            "--set",
            &format!("parent={parent}"),
        ],
    );
}

fn needs_planning(fixture: &Fixture, scope: Option<&str>) -> Vec<(String, bool)> {
    let mut args = vec!["--bundle-id", AVAILABLE_BUNDLE, "--json"];
    if let Some(scope) = scope {
        args.extend(["--increment", scope]);
    }
    let result = report(availability(fixture, &args).output().unwrap());
    result["result"]["needs_planning"]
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

#[test]
fn placeholder_due_counts_ready_work_anywhere_under_its_parent_regardless_of_scope() {
    let fixture = Fixture::new();
    // EXPORT directly owns only blocked or finished work; its ready work sits in a sibling
    // child Increment, as when an ingestion Increment runs beside later placeholders.
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{CONTRACT}, /increments/export/archive]"),
    );
    add_increment(
        &fixture,
        "/increments/export/intent",
        "EXPORT-INTENT",
        "/increments/export",
    );
    add_work_item(
        &fixture,
        "/increments/export/intent/tasks/EXPORT-INTENT-1-read",
        "EXPORT-INTENT-1",
        "/increments/export/intent",
    );
    add_increment(
        &fixture,
        "/increments/export/archive",
        "EXPORT-ARCHIVE",
        "/increments/export",
    );
    let later = vec![("EXPORT-ARCHIVE".to_owned(), false)];
    assert_eq!(needs_planning(&fixture, None), later);
    assert_eq!(needs_planning(&fixture, Some("EXPORT")), later);
    assert_eq!(needs_planning(&fixture, Some("EXPORT-ARCHIVE")), later);
    assert_eq!(needs_planning(&fixture, Some("EXPORT-INTENT")), vec![]);

    set_availability_record(
        &fixture,
        "/increments/export/intent/tasks/EXPORT-INTENT-1-read",
        "state",
        "Done",
    );
    set_availability_record(&fixture, "/increments/export/intent", "state", "Done");
    set_availability_record(&fixture, CONTRACT, "state", "Done");
    let due = vec![("EXPORT-ARCHIVE".to_owned(), true)];
    assert_eq!(needs_planning(&fixture, None), due);
    assert_eq!(needs_planning(&fixture, Some("EXPORT-ARCHIVE")), due);
}

#[test]
fn nested_placeholders_keep_the_outer_dependents_and_share_its_timing() {
    let fixture = Fixture::new();
    add_work_item(
        &fixture,
        "/increments/export/tasks/EXPORT-7-ready",
        "EXPORT-7",
        "/increments/export",
    );
    add_increment(
        &fixture,
        "/increments/export/archive",
        "EXPORT-ARCHIVE",
        "/increments/export",
    );
    add_increment(
        &fixture,
        "/increments/export/archive/cold",
        "EXPORT-ARCHIVE-COLD",
        "/increments/export/archive",
    );
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{CONTRACT}, /increments/export/archive]"),
    );
    let result = report(
        availability(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--json"])
            .output()
            .unwrap(),
    );
    let rows = result["result"]["needs_planning"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{result}");
    let outer = rows
        .iter()
        .find(|row| row["planning_id"] == "EXPORT-ARCHIVE")
        .unwrap();
    assert_eq!(outer["needed_by"][0]["planning_id"], "EXPORT-2");
    assert!(rows.iter().all(|row| row["due"] == false), "{result}");

    set_availability_record(
        &fixture,
        "/increments/export/tasks/EXPORT-7-ready",
        "state",
        "Done",
    );
    set_availability_record(&fixture, CONTRACT, "state", "Done");
    let due = needs_planning(&fixture, None);
    assert_eq!(
        due,
        vec![
            ("EXPORT-ARCHIVE".to_owned(), true),
            ("EXPORT-ARCHIVE-COLD".to_owned(), true)
        ]
    );
    add_work_item(
        &fixture,
        "/increments/export/archive/tasks/EXPORT-ARCHIVE-1-copy",
        "EXPORT-ARCHIVE-1",
        "/increments/export/archive",
    );
    assert_eq!(
        needs_planning(&fixture, None),
        vec![("EXPORT-ARCHIVE-COLD".to_owned(), false)]
    );
}

fn path_chains(row: &Value) -> Vec<&Value> {
    row["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("no path findings in {row}"))
        .iter()
        .map(|finding| &finding["chain"])
        .collect()
}

#[test]
fn availability_reports_each_reachable_prerequisite_once_per_disposition() {
    let edge = plan_support::structure::structure_edge;
    let fixture = Fixture::new();
    let left = "/increments/export/tasks/EXPORT-10-left";
    let right = "/increments/export/tasks/EXPORT-11-right";
    for (path, planning_id) in [(left, "EXPORT-10"), (right, "EXPORT-11")] {
        add_work_item(&fixture, path, planning_id, "/increments/export");
        set_availability_record(&fixture, path, "depends_on", &format!("[{CONTRACT}]"));
    }

    // Two paths reach the pending contract. The row explains it once, through the first path.
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{left}, {right}]"),
    );
    let (diamond, text) = check_availability_parity(&fixture, &availability_request());
    let row = availability_row(&diamond, "EXPORT-2");
    assert_eq!(row["prerequisites"], "unmet");
    assert!(row.get("chains").is_none(), "{row}");
    assert_eq!(
        path_chains(row),
        [
            &json!([edge(INVOICE, "depends-on", left)]),
            &json!([
                edge(INVOICE, "depends-on", left),
                edge(left, "depends-on", CONTRACT)
            ]),
            &json!([edge(INVOICE, "depends-on", right)]),
        ]
    );
    assert_eq!(
        row["reason"],
        "EXPORT-10 is Planned and its outcome is pending. EXPORT-1 is Active and its outcome is \
         pending. EXPORT-11 is Planned and its outcome is pending."
    );
    // Only EXPORT-11's own row shows its edge; EXPORT-2 omits the second path.
    let second_path = format!("{right} depends-on {AVAILABLE_BUNDLE}:{CONTRACT}");
    assert_eq!(text.matches(&second_path).count(), 1, "{text}");
    let parallel = fixture
        .command(CENTIMANE)
        .args(["plan", "parallel", "--bundle-id", AVAILABLE_BUNDLE])
        .args(["--increment", "EXPORT", "--builders", "1"])
        .output()
        .unwrap();
    let parallel = String::from_utf8(parallel.stdout).unwrap();
    assert!(
        parallel.contains(&format!(
            "    okf://{AVAILABLE_BUNDLE}{left} depends-on okf://{AVAILABLE_BUNDLE}{CONTRACT}"
        )),
        "{parallel}"
    );

    // A prerequisite the WorkItem declares itself keeps its own finding.
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{left}, {CONTRACT}]"),
    );
    let (direct, _) = check_availability_parity(&fixture, &availability_request());
    assert_eq!(
        path_chains(availability_row(&direct, "EXPORT-2")),
        [
            &json!([edge(INVOICE, "depends-on", left)]),
            &json!([edge(INVOICE, "depends-on", CONTRACT)]),
        ]
    );

    // The same target with different dispositions keeps one path for each.
    set_availability_record(
        &fixture,
        INVOICE,
        "depends_on",
        &format!("[{left}, {right}]"),
    );
    set_availability_record(&fixture, CONTRACT, "state", "Cancelled");
    let mut request = availability_request();
    request["input"]["prerequisite_dispositions"] = json!([{
        "dependent":{"bundle":AVAILABLE_BUNDLE,"planning_id":"EXPORT-10"},
        "prerequisite":{"bundle":AVAILABLE_BUNDLE,"planning_id":"EXPORT-1"},
        "disposition":"met",
        "evidence":"observations.md#contract-replaced",
    }]);
    let split = report(with_stdin(
        availability(&fixture, &["--request", "-", "--json"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    let row = availability_row(&split, "EXPORT-2");
    let findings = row["findings"].as_array().unwrap();
    let dispositions: Vec<_> = findings
        .iter()
        .map(|finding| finding["disposition"].as_str().unwrap())
        .collect();
    assert_eq!(dispositions, ["unmet", "met", "unmet", "unknown"], "{row}");
    assert_eq!(
        findings[1]["observations"][0]["evidence"],
        "observations.md#contract-replaced"
    );
    assert_eq!(
        findings[3]["chain"],
        json!([
            edge(INVOICE, "depends-on", right),
            edge(right, "depends-on", CONTRACT)
        ])
    );
}

/// The record and disposition at the end of each path a row reports.
fn reached(row: &Value) -> std::collections::BTreeSet<(String, String)> {
    let paths: Vec<(&Value, &Value)> = match row["findings"].as_array() {
        Some(findings) => findings
            .iter()
            .map(|finding| (&finding["chain"], &finding["disposition"]))
            .collect(),
        None => row["chains"]
            .as_array()
            .unwrap()
            .iter()
            .map(|chain| (chain, &row["prerequisites"]))
            .collect(),
    };
    paths
        .into_iter()
        .map(|(chain, disposition)| {
            let last = chain.as_array().unwrap().last().unwrap();
            let id = last["to"]["id"].as_str().unwrap();
            (
                id.rsplit('/').next().unwrap().to_owned(),
                disposition.as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn reached_set(pairs: &[(&str, &str)]) -> std::collections::BTreeSet<(String, String)> {
    pairs
        .iter()
        .map(|(id, disposition)| ((*id).to_owned(), (*disposition).to_owned()))
        .collect()
}

#[test]
fn a_cycle_reached_again_through_an_explained_record_keeps_the_cyclic_outcome() {
    let fixture = Fixture::new();
    let task = |name: &str| format!("/increments/export/tasks/{name}");
    let [work, first, cyclic, second] =
        ["EXPORT-20-w", "EXPORT-21-a", "EXPORT-22-x", "EXPORT-23-b"].map(task);
    for (path, planning_id) in [
        (&work, "EXPORT-20"),
        (&first, "EXPORT-21"),
        (&cyclic, "EXPORT-22"),
        (&second, "EXPORT-23"),
    ] {
        add_work_item(&fixture, path, planning_id, "/increments/export");
    }
    set_availability_record(&fixture, &first, "depends_on", &format!("[{cyclic}]"));
    set_availability_record(&fixture, &cyclic, "depends_on", &format!("[{first}]"));
    set_availability_record(&fixture, &second, "depends_on", &format!("[{cyclic}]"));
    let cyclic_outcome =
        |id: &str| format!("{id} has a pending outcome in a cyclic prerequisite chain.");
    // In either declaration order, the second path reaches the cycle through a record the row
    // has already explained, and the row stays unknown with every reached record.
    for (order, reason) in [
        (
            format!("[{first}, {second}]"),
            [
                cyclic_outcome("EXPORT-21"),
                cyclic_outcome("EXPORT-22"),
                "The prerequisite chain contains a cycle.".to_owned(),
                cyclic_outcome("EXPORT-23"),
            ],
        ),
        (
            format!("[{second}, {first}]"),
            [
                cyclic_outcome("EXPORT-23"),
                cyclic_outcome("EXPORT-22"),
                cyclic_outcome("EXPORT-21"),
                "The prerequisite chain contains a cycle.".to_owned(),
            ],
        ),
    ] {
        set_availability_record(&fixture, &work, "depends_on", &order);
        let (result, _) = check_availability_parity(&fixture, &availability_request());
        let row = availability_row(&result, "EXPORT-20");
        assert_eq!(row["prerequisites"], "unknown", "{row}");
        assert_eq!(row["reason"], reason.join(" "), "{row}");
        assert_eq!(
            reached(row),
            reached_set(&[
                ("EXPORT-21-a", "unknown"),
                ("EXPORT-22-x", "unknown"),
                ("EXPORT-23-b", "unknown"),
            ]),
            "{row}"
        );
    }
}

#[test]
fn increment_cycles_keep_their_outcome_when_reached_through_several_paths() {
    let add = plan_support::structure::structure_add;
    let fixture = Fixture::new();
    let export_parent = ["--set", "parent=/increments/export"];
    // Two Increments whose members each depend on the other Increment.
    let (first, second) = ("/increments/export/first", "/increments/export/second");
    add(&fixture, first, "Increment", "EXPORT-FIRST", &export_parent);
    add(
        &fixture,
        second,
        "Increment",
        "EXPORT-SECOND",
        &export_parent,
    );
    let first_item = "/increments/export/first/tasks/EXPORT-FIRST-1-m";
    let second_item = "/increments/export/second/tasks/EXPORT-SECOND-1-n";
    add_work_item(&fixture, first_item, "EXPORT-FIRST-1", first);
    add_work_item(&fixture, second_item, "EXPORT-SECOND-1", second);
    set_availability_record(&fixture, first_item, "depends_on", &format!("[{second}]"));
    set_availability_record(&fixture, second_item, "depends_on", &format!("[{first}]"));
    let work = "/increments/export/tasks/EXPORT-20-w";
    add_work_item(&fixture, work, "EXPORT-20", "/increments/export");
    for order in [
        format!("[{second}, {first}]"),
        format!("[{first}, {second}]"),
    ] {
        set_availability_record(&fixture, work, "depends_on", &order);
        let (result, _) = check_availability_parity(&fixture, &availability_request());
        let row = availability_row(&result, "EXPORT-20");
        assert_eq!(row["prerequisites"], "unknown", "{row}");
        assert_eq!(
            reached(row),
            reached_set(&[
                ("first", "unknown"),
                ("second", "unknown"),
                ("EXPORT-FIRST-1-m", "unknown"),
                ("EXPORT-SECOND-1-n", "unknown"),
            ]),
            "{row}"
        );
    }

    // Two Increments that depend on each other, and a third that depends on both. Each is
    // unmet through the third's own edge and unknown where its path closes the cycle.
    let fixture = Fixture::new();
    let (left, right, both) = (
        "/increments/export/left",
        "/increments/export/right",
        "/increments/export/both",
    );
    for (path, planning_id) in [
        (left, "EXPORT-LEFT"),
        (right, "EXPORT-RIGHT"),
        (both, "EXPORT-BOTH"),
    ] {
        add(&fixture, path, "Increment", planning_id, &export_parent);
        add_work_item(
            &fixture,
            &format!("{path}/tasks/{planning_id}-1-w"),
            &format!("{planning_id}-1"),
            path,
        );
    }
    set_availability_record(&fixture, left, "depends_on", &format!("[{right}]"));
    set_availability_record(&fixture, right, "depends_on", &format!("[{left}]"));
    for order in [format!("[{left}, {right}]"), format!("[{right}, {left}]")] {
        set_availability_record(&fixture, both, "depends_on", &order);
        let (result, _) = check_availability_parity(&fixture, &availability_request());
        let row = availability_row(&result, "EXPORT-BOTH-1");
        assert_eq!(row["prerequisites"], "unmet", "{row}");
        assert_eq!(
            reached(row),
            reached_set(&[
                ("left", "unmet"),
                ("left", "unknown"),
                ("right", "unmet"),
                ("right", "unknown"),
                ("EXPORT-LEFT-1-w", "unmet"),
                ("EXPORT-RIGHT-1-w", "unmet"),
            ]),
            "{row}"
        );
    }
}
