#![cfg(unix)]

mod common;
#[expect(
    dead_code,
    reason = "each test crate uses a subset of the plan fixtures"
)]
mod plan_support;

use common::*;
use plan_support::complete::*;
use plan_support::prepare::*;
use plan_support::start::*;
use plan_support::*;
use serde_json::json;
use std::fs;

#[test]
fn complete_public_forms_preserve_evidence_and_leave_the_owner_active_until_its_checkpoint() {
    let fixture = complete_fixture();
    let path = fixture.cwd.join(PREPARE_CSV_FILE);
    let owner = fixture.cwd.join("invoice/increments/export.md");
    let peer = fixture.cwd.join(format!("invoice{PREPARE_NAMING}.md"));
    let product = fixture.cwd.join("product/contracts/columns.md");
    let archive = fixture.cwd.join(format!("archive{ARCHIVE}.md"));
    let index = fixture.cwd.join(".git/index");
    let before =
        [&path, &owner, &peer, &product, &archive, &index].map(|path| fs::read(path).unwrap());
    let inputs = ["evidence/csv-result.md", "evidence/review.md"];
    let mut request = completion_request("EXPORT-2", COMPLETE_CSV_OUTCOME, &inputs);
    let flags = || completion_flags(&fixture, "EXPORT-2", inputs[0], &inputs);
    let preview = report(flags().args(["--dry-run", "--json"]).output().unwrap());
    assert_eq!(preview, report(complete_json(&fixture, &request, true)));
    write_start_input(&fixture, "complete-request.json", &request);
    assert_eq!(
        preview,
        report(
            complete(
                &fixture,
                &["--request", "complete-request.json", "--dry-run", "--json"]
            )
            .output()
            .unwrap()
        )
    );
    let preview_text = delivered(flags().arg("--dry-run").output().unwrap());
    assert_eq!(
        preview_text,
        delivered(
            complete(
                &fixture,
                &["--request", "complete-request.json", "--dry-run"]
            )
            .output()
            .unwrap()
        )
    );
    assert!(preview_text.contains(COMPLETE_CHECKPOINT));
    assert!(preview_text.contains("Active → Done"));
    assert_eq!(
        preview["result"]["remaining"]["checkpoint"]["integration_check"],
        COMPLETE_CHECKPOINT
    );
    assert_eq!(
        preview["scope"]["examined"],
        json!([
            {"bundle":"invoice.planning", "working_tree":true},
            {"bundle":"invoice.product", "working_tree":true},
            {"bundle":"unused.product", "working_tree":true},
        ])
    );
    assert_eq!(
        [&path, &owner, &peer, &product, &archive, &index].map(|path| fs::read(path).unwrap()),
        before
    );

    request["input"]["base"] = preview["result"]["base"].clone();
    let committed = report(complete_json(&fixture, &request, false));
    assert_eq!(committed["result"]["status"], "committed");
    assert_eq!(committed["result"]["records"], preview["result"]["records"]);
    assert_eq!(committed["result"]["remaining"]["state"], "Active");
    let recorded = fixture.okf("invoice.planning", &["show", INVOICE]);
    let recorded = String::from_utf8(recorded.stdout).unwrap();
    for retained in [
        "state: Done",
        "Use write_invoice_csv",
        "Observed completion",
        COMPLETE_CSV_OUTCOME,
        inputs[0],
        inputs[1],
    ] {
        assert!(recorded.contains(retained), "{recorded}");
    }
    assert_eq!(fs::read(&owner).unwrap(), before[1]);
    let retry = completion_rejection(
        complete_json(&fixture, &request, false),
        "inspect-existing-effect",
    );
    assert_eq!(retry["result"]["records"][0]["before"], "Done");
    let after_csv = fs::read(&path).unwrap();

    let children = [
        format!("okf://invoice.planning{INVOICE}"),
        format!("invoice{PREPARE_NAMING}.md"),
    ];
    let child_only = completion_request(
        "EXPORT",
        COMPLETE_COMBINED_OUTCOME,
        &[&children[0], &children[1]],
    );
    completion_rejection(
        complete_json(&fixture, &child_only, true),
        "separate-checkpoint-evidence-required",
    );
    assert_eq!(fs::read(&owner).unwrap(), before[1]);
    let integration = "evidence/combined-result.md";
    let combined = || completion_flags(&fixture, COMPLETE_OWNER, integration, &[integration]);
    let base = report(combined().args(["--dry-run", "--json"]).output().unwrap())["result"]["base"]
        .as_str()
        .unwrap()
        .to_owned();
    let committed = delivered(combined().args(["--expect", &base]).output().unwrap());
    assert!(committed.contains("Plan complete · committed"));
    let recorded = fixture.okf("invoice.planning", &["show", COMPLETE_OWNER]);
    let recorded = String::from_utf8(recorded.stdout).unwrap();
    for retained in [
        "state: Done",
        "Earlier combined progress",
        COMPLETE_CHECKPOINT,
        COMPLETE_COMBINED_OUTCOME,
        integration,
    ] {
        assert!(recorded.contains(retained), "{recorded}");
    }
    assert_eq!(fs::read(&path).unwrap(), after_csv);
    for (path, before) in [&peer, &product, &archive, &index]
        .into_iter()
        .zip(&before[2..])
    {
        assert_eq!(fs::read(path).unwrap(), *before);
    }
    fixture.git(&["diff", "--check"]);
    assert!(fixture.git(&["diff", "--cached", "--exit-code"]).is_empty());
}

#[test]
fn complete_denies_unavailable_inputs_and_preserves_a_racing_edit() {
    let fixture = complete_fixture();
    let record = fixture.cwd.join(PREPARE_CSV_FILE);
    let owner = fixture.cwd.join("invoice/increments/export.md");
    let original = fs::read(&record).unwrap();
    let original_owner = fs::read(&owner).unwrap();
    let request =
        |evidence: &str| completion_request("EXPORT-2", COMPLETE_CSV_OUTCOME, &[evidence]);
    completion_rejection(
        complete_json(&fixture, &request("evidence/missing.md"), true),
        "evidence-unavailable",
    );
    completion_rejection(
        complete_json(&fixture, &request("../unavailable.md"), true),
        "evidence-unavailable",
    );
    for denied in [
        ("EXPORT-1-contract", "state=Active", "prerequisite-not-done"),
        (
            "EXPORT-1-contract",
            "state=Cancelled",
            "prerequisite-not-done",
        ),
    ] {
        let prerequisite = format!("{COMPLETE_OWNER}/tasks/{}", denied.0);
        fixture.okf(
            "invoice.planning",
            &["edit", &prerequisite, "--set", denied.1],
        );
        completion_rejection(
            complete_json(&fixture, &request("evidence/csv-result.md"), true),
            denied.2,
        );
        fixture.okf(
            "invoice.planning",
            &["edit", &prerequisite, "--set", "state=Done"],
        );
    }
    fixture.okf(
        "invoice.planning",
        &["edit", COMPLETE_OWNER, "--set", "state=Planned"],
    );
    completion_rejection(
        complete_json(&fixture, &request("evidence/csv-result.md"), true),
        "owner-not-active",
    );
    fs::write(&owner, &original_owner).unwrap();
    assert_eq!(fs::read(&record).unwrap(), original);

    let mut submitted = request("evidence/csv-result.md");
    let base = report(complete_json(&fixture, &submitted, true))["result"]["base"].clone();
    let guard = base.as_str().unwrap();
    submitted["input"]["base"] = base.clone();
    let mut native_denial = submitted.clone();
    native_denial["input"]["outcome"] =
        json!("[A link the native preview must reject](missing-completion-note.md)");
    completion_rejection(
        complete_json(&fixture, &native_denial, false),
        "native-precondition",
    );
    assert_eq!(fs::read(&record).unwrap(), original);
    let args = ["--expect", guard, "--json"];
    let race = fixture.interpose(
        completion_flags(
            &fixture,
            "EXPORT-2",
            "evidence/csv-result.md",
            &["evidence/csv-result.md"],
        )
        .args(args),
        r#"
case " $* " in
    *' changeset apply '*)
        printf '\nIntervening owner progress.\n' >> invoice/increments/export.md
        ;;
esac"#,
    );
    completion_rejection(race, "changed-baseline");
    let changed_owner = fs::read(&owner).unwrap();
    assert!(changed_owner.ends_with(b"Intervening owner progress.\n"));
    assert_eq!(fs::read(&record).unwrap(), original);
    completion_rejection(
        complete_json(&fixture, &submitted, false),
        "changed-baseline",
    );
    assert_eq!(fs::read(&owner).unwrap(), changed_owner);

    let text = complete(
        &fixture,
        &[
            "--bundle-id",
            "invoice.planning",
            "--record",
            "EXPORT-2",
            "--outcome-file",
            "evidence/csv-result.md",
            "--evidence",
            "evidence/csv-result.md",
            "--expect",
            guard,
        ],
    )
    .output()
    .unwrap();
    assert_status(&text, 2);
    assert!(text.stderr.is_empty());
    let text = String::from_utf8(text.stdout).unwrap();
    for expected in [
        "Plan complete · rejected",
        "changed-baseline",
        "Active → Active",
        "invoice.product",
        "unused.product",
    ] {
        assert!(text.contains(expected), "{text}");
    }
    assert!(fixture.git(&["diff", "--cached", "--exit-code"]).is_empty());
}

#[test]
fn complete_checks_direct_members_and_recovers_the_disposition_reference() {
    let fixture = complete_fixture();
    let nested = "/increments/export/naming";
    fixture.okf("invoice.planning", &[
        "add", nested, "--type", "Increment", "--title", "Naming cleanup", "--set", "planning_id=EXPORT-NAMING", "--set", "state=Cancelled", "--set", "parent=/increments/export", "--set-yaml", "checkpoint={outcome: Bounded naming cleanup, integration_check: Run the independent naming cleanup check.}", "--body", "# Naming cleanup\n\nThe owner put the optional cleanup aside.",
    ]);
    let peer = format!("okf://invoice.planning{PREPARE_NAMING}");
    let combined = "evidence/combined-result.md";
    let record = "EXPORT";
    let mut request = completion_request(record, COMPLETE_COMBINED_OUTCOME, &[combined, &peer]);
    completion_rejection(
        complete_json(&fixture, &request, true),
        "member-outcome-pending",
    );
    fixture.okf(
        "invoice.planning",
        &["edit", INVOICE, "--set", "state=Done"],
    );
    request["input"]["member_dispositions"] = json!([{
        "record":{"bundle":"invoice.planning", "id":nested}, "evidence":"evidence/missing.md",
    }]);
    completion_rejection(
        complete_json(&fixture, &request, true),
        "evidence-unavailable",
    );
    request["input"]["member_dispositions"][0]["evidence"] = json!("evidence/disposition.md");
    request["input"]["evidence"] = json!(["evidence/disposition.md", peer]);
    completion_rejection(
        complete_json(&fixture, &request, true),
        "separate-checkpoint-evidence-required",
    );
    request["input"]["evidence"] = json!([combined, peer]);
    request["input"]["base"] =
        report(complete_json(&fixture, &request, true))["result"]["base"].clone();
    let complete = report(complete_json(&fixture, &request, false));
    assert_eq!(complete["result"]["status"], "committed");
    let owner = String::from_utf8(
        fixture
            .okf("invoice.planning", &["show", COMPLETE_OWNER])
            .stdout,
    )
    .unwrap();
    assert!(owner.contains("Member dispositions"));
    assert!(owner.contains("[naming](export/naming.md)"));
    assert!(owner.contains("evidence/disposition.md"));
    let member =
        String::from_utf8(fixture.okf("invoice.planning", &["show", nested]).stdout).unwrap();
    assert!(member.contains("state: Cancelled"));
}

#[test]
fn complete_records_a_member_disposition_in_a_standalone_planning_bundle() {
    let fixture = complete_fixture();
    for record in [COMPLETE_OWNER, INVOICE, PREPARE_NAMING] {
        fixture.okf(
            "invoice.planning",
            &["edit", record, "--unset", "specifications"],
        );
    }
    fixture.okf(
        "invoice.planning",
        &["edit", INVOICE, "--set", "state=Cancelled"],
    );
    let mut request = completion_request(
        "EXPORT",
        COMPLETE_COMBINED_OUTCOME,
        &["evidence/combined-result.md"],
    );
    request["input"]["member_dispositions"] = json!([{
        "record":{"bundle":"invoice.planning", "id":INVOICE},
        "evidence":"evidence/disposition.md",
    }]);
    let preview = report(complete_json(&fixture, &request, true));
    let base: serde_json::Value =
        serde_json::from_str(preview["result"]["base"].as_str().unwrap()).unwrap();
    assert_eq!(base["validation_bundles"], json!([]));
    request["input"]["base"] = preview["result"]["base"].clone();
    let committed = report(complete_json(&fixture, &request, false));
    assert_eq!(committed["result"]["status"], "committed");

    let owner = fs::read_to_string(fixture.cwd.join("invoice/increments/export.md")).unwrap();
    assert!(owner.contains("[EXPORT-2-write-csv](export/tasks/EXPORT-2-write-csv.md)"));
    let backlinks = fixture.ndjson(
        "invoice.planning",
        &["backlinks", INVOICE, "--full-scan", "--json"],
    );
    assert!(
        backlinks
            .iter()
            .any(|row| { row["kind"] == "bundle-backlink" && row["id"] == COMPLETE_OWNER }),
        "{backlinks:?}"
    );
}

#[test]
fn complete_distinguishes_unavailable_selection_from_native_execution_failure() {
    let fixture = complete_fixture();
    let record = fixture.cwd.join(PREPARE_CSV_FILE);
    let original = fs::read(&record).unwrap();
    let args = [
        "--bundle-id",
        "offline.product",
        "--record",
        "EXPORT-2",
        "--outcome-file",
        "evidence/csv-result.md",
        "--evidence",
        "evidence/csv-result.md",
        "--dry-run",
        "--json",
    ];
    completion_rejection(
        complete(&fixture, &args).output().unwrap(),
        "planning-unavailable",
    );
    let evidence = ["evidence/csv-result.md"];
    let failure = fixture.interpose(
        completion_flags(&fixture, "EXPORT-2", evidence[0], &evidence)
            .args(["--dry-run", "--json"]),
        r#"
case " $* " in
    *' changeset digest '*)
        printf 'Fixture lost the native digest stream.\n' >&2
        exit 87
        ;;
esac"#,
    );
    assert_status(&failure, 1);
    assert!(failure.stdout.is_empty());
    let stderr = String::from_utf8(failure.stderr).unwrap();
    assert!(
        stderr.contains("Fixture lost the native digest stream"),
        "{stderr}"
    );
    assert_eq!(fs::read(&record).unwrap(), original);
    assert!(fixture.git(&["diff", "--cached", "--exit-code"]).is_empty());
}

#[test]
fn complete_reports_a_pending_native_transaction_on_the_guard_read_as_an_execution_failure() {
    let fixture = complete_fixture();
    let evidence = ["evidence/csv-result.md"];
    let preview = || {
        let mut command = completion_flags(&fixture, "EXPORT-2", evidence[0], &evidence);
        command.args(["--dry-run", "--json"]);
        command
    };
    assert_status(&preview().output().unwrap(), 0);
    // The scoped guard digest reports an interrupted native transaction.
    let output = fixture.interpose(
        &mut preview(),
        r#"
case " $* " in
    *" changeset digest "*"--scope-bundle="*)
        printf '%s\n' \
            '{"kind":"operation-start","schema_version":1,"stream_version":1,"command":"changeset digest"}' \
            '{"kind":"operation-complete","schema_version":1,"outcome":"failed","exit_code":1,"publication":"recovery-required","reasons":["recovery-required"],"completeness":{}}'
        exit 1
        ;;
esac"#,
    );
    assert_status(&output, 1);
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("requires native OKF recovery"), "{stderr}");
}
