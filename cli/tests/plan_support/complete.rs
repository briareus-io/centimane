use super::prepare::*;
use super::*;

pub const COMPLETE_OWNER: &str = "/increments/export";

pub const COMPLETE_CHECKPOINT: &str =
    "Download through the consumer path and check CSV bytes and filename.";

pub const COMPLETE_CSV_OUTCOME: &str = "The empty export returned precisely the invoice header.";

pub const COMPLETE_COMBINED_OUTCOME: &str =
    "The download returned the checked CSV bytes and invoices.csv filename.";

pub fn complete(fixture: &Fixture, args: &[&str]) -> Command {
    let mut command = fixture.command(CENTIMANE);
    command.args(["plan", "complete"]).args(args);
    command
}

pub fn complete_fixture() -> Fixture {
    let (fixture, _) = prepare_fixture();
    fixture.okf("invoice.planning", &[
        "edit", COMPLETE_OWNER, "--set", "state=Active", "--set-yaml",
        &format!("checkpoint={{outcome: Invoice CSV download, integration_check: {COMPLETE_CHECKPOINT}}}"),
        "--set-body", "# Invoice export\n\nEarlier combined progress.",
    ]);
    fixture.okf(
        "invoice.planning",
        &["edit", INVOICE, "--set", "state=Active"],
    );
    fixture.okf(
        "invoice.planning",
        &[
            "edit",
            PREPARE_NAMING,
            "--set",
            "state=Done",
            "--append-body",
            "The naming check returned invoices.csv.",
        ],
    );
    let evidence = fixture.cwd.join("evidence");
    fs::create_dir(&evidence).unwrap();
    for (path, body) in [
        ("csv-result.md", COMPLETE_CSV_OUTCOME),
        ("combined-result.md", COMPLETE_COMBINED_OUTCOME),
        ("review.md", "The reviewer confirmed the CSV result."),
        (
            "disposition.md",
            "The owner accepted shelving the separate naming cleanup.",
        ),
    ] {
        fs::write(evidence.join(path), body).unwrap();
    }
    fixture.git(&["add", "-A"]);
    fixture.git(&[
        "-c",
        "user.name=Centimane fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "Invoice completion baseline",
    ]);
    fixture
}

pub fn completion_request(record: &str, outcome: &str, evidence: &[&str]) -> Value {
    let record = if record.starts_with('/') {
        json!({"bundle":"invoice.planning", "id":record})
    } else {
        json!({"bundle":"invoice.planning", "planning_id":record})
    };
    json!({"operation":"complete", "scope":[{"bundle":"invoice.planning"}], "input":{
        "record":record, "outcome":outcome, "evidence":evidence,
    }})
}

pub fn completion_flags(fixture: &Fixture, record: &str, path: &str, evidence: &[&str]) -> Command {
    let mut command = complete(
        fixture,
        &[
            "--bundle-id",
            "invoice.planning",
            "--record",
            record,
            "--outcome-file",
            path,
        ],
    );
    for locator in evidence {
        command.args(["--evidence", locator]);
    }
    command
}

pub fn complete_json(fixture: &Fixture, request: &Value, dry_run: bool) -> Output {
    let mut command = complete(fixture, &["--request", "-", "--json"]);
    if dry_run {
        command.arg("--dry-run");
    }
    with_stdin(command, &serde_json::to_vec(request).unwrap())
}

pub fn completion_rejection(result: Output, code: &str) -> Value {
    assert_status(&result, 2);
    assert!(result.stderr.is_empty(), "{:?}", result.stderr);
    let result: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(result["result"]["status"], "rejected");
    assert!(
        result["result"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["code"] == code),
        "{result}"
    );
    result
}
