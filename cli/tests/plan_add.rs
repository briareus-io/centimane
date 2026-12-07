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
use plan_support::*;
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const ADD_PLAN: &str = "invoice.planning";
const ADD_RESERVATION: &str = "invoice/identity-reservations.md";
const ADD_TARGET: &str = "/increments/export/tasks/EXPORT-6-check-response";
const ADD_BODY: &str =
    "# Check the invoice response\n\nUse the joined CSV export to check its returned bytes.\n";

fn add_fixture() -> Fixture {
    let (fixture, _) = prepare_fixture();
    let ontology = fixture.cwd.join("invoice/ontology.yaml");
    let schema = fs::read_to_string(&ontology).unwrap().replace(
        "unused.product:Specification]",
        "unused.product:Specification, shared.formats:Specification]",
    );
    fs::write(ontology, schema).unwrap();
    fixture.okf(
        "archive.planning",
        &[
            "add",
            "/increments/export/tasks/EXPORT-6-archive",
            "--type",
            "WorkItem",
            "--title",
            "Unrelated archive work",
            "--set",
            "state=Planned",
            "--set",
            "planning_id=EXPORT-6",
            "--set",
            "parent=/increments/export",
        ],
    );
    fixture.okf(
        ADD_PLAN,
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
            "increment_ids=[EXPORT, EXPORT-OLD]",
            "--set-yaml",
            "work_item_counters=[{owner: EXPORT, last_issued: 5}]",
        ],
    );
    fixture.git(&["add", "invoice/ontology.yaml", ADD_RESERVATION, "archive/"]);
    fs::write(fixture.cwd.join("add-brief.md"), ADD_BODY).unwrap();
    fs::write(
        fixture.cwd.join("add-reading.json"),
        serde_json::to_vec(&add_request()["input"]["reading"]).unwrap(),
    )
    .unwrap();
    fixture
}

fn add_request() -> Value {
    json!({"operation":"add", "scope":[{"bundle":ADD_PLAN}], "input":{
        "kind":"work-item", "title":"Check invoice response", "slug":"check-response",
        "parent":{"bundle":ADD_PLAN, "planning_id":"EXPORT"}, "body":ADD_BODY,
        "specifications":[{"bundle":"shared.formats", "id":"/reference/csv"}],
        "depends_on":[{"bundle":ADD_PLAN, "planning_id":"EXPORT-1"}],
        "wave":3, "write_resources":["tests/export.rs", "src/export/csv.rs"],
        "reading":[
            {"concept":"okf://invoice.product/contracts/csv", "heading":["Invoice CSV","Empty exports"], "purpose":"Determine expected empty bytes."},
            {"concept":"okf://shared.formats/reference/csv", "purpose":"Check the line break contract."}
        ]
    }})
}

fn add_increment() -> Value {
    json!({"operation":"add", "scope":[{"bundle":ADD_PLAN}], "input":{
        "kind":"increment", "title":"Invoice download follow-up", "slug":"download",
        "parent":{"bundle":ADD_PLAN, "id":"/increments/export"}, "body":"# Follow-up\n\nCheck the download.",
        "planning_id":"EXPORT-DOWNLOAD",
        "checkpoint":{"outcome":"Deliver the invoice download.", "integration_check":"Read filename and CSV bytes."}
    }})
}

fn add(fixture: &Fixture, args: &[&str]) -> Command {
    let mut command = fixture.command(CENTIMANE);
    command.args(["plan", "add"]).args(args);
    command
}

fn add_flags(fixture: &Fixture) -> Command {
    add(
        fixture,
        &[
            "--bundle-id",
            ADD_PLAN,
            "--kind",
            "work-item",
            "--title",
            "Check invoice response",
            "--slug",
            "check-response",
            "--parent",
            "EXPORT",
            "--body-file",
            "add-brief.md",
            "--specification",
            "okf://shared.formats/reference/csv",
            "--depends-on",
            "EXPORT-1",
            "--wave",
            "3",
            "--write-resource",
            "tests/export.rs",
            "--write-resource",
            "src/export/csv.rs",
            "--reading-file",
            "add-reading.json",
        ],
    )
}

fn add_json(fixture: &Fixture, request: &Value, dry_run: bool) -> Output {
    let mut command = add(fixture, &["--request", "-", "--json"]);
    if dry_run {
        command.arg("--dry-run");
    }
    with_stdin(command, &serde_json::to_vec(request).unwrap())
}

fn add_target(fixture: &Fixture) -> PathBuf {
    fixture.cwd.join(format!("invoice{ADD_TARGET}.md"))
}

#[test]
fn add_previews_and_creates_with_equivalent_flags_and_json_in_the_selected_plan() {
    let fixture = add_fixture();
    let foreign = fixture
        .cwd
        .join("archive/increments/export/tasks/EXPORT-6-archive.md");
    let foreign_bytes = fs::read(&foreign).unwrap();
    let original_reservation = fs::read(fixture.cwd.join(ADD_RESERVATION)).unwrap();
    let index = fs::read(fixture.cwd.join(".git/index")).unwrap();
    let product_path = fixture.cwd.join("shared/reference/csv.md");
    let product = fs::read(&product_path).unwrap();
    let mut request = add_request();
    let flag_preview = report(
        add_flags(&fixture)
            .args(["--dry-run", "--json"])
            .output()
            .unwrap(),
    );
    let json_preview = report(add_json(&fixture, &request, true));
    assert_eq!(flag_preview, json_preview);
    let result = &json_preview["result"];
    assert_eq!(result["status"], "preview");
    assert_eq!(
        result["records"],
        json!([{
            "record":{"bundle":ADD_PLAN, "id":ADD_TARGET}, "planning_id":"EXPORT-6", "before":null, "after":"Planned"
        }])
    );
    assert_eq!(
        json_preview["scope"]["examined"],
        json!([
            {"bundle":ADD_PLAN,"working_tree":true},
            {"bundle":"invoice.product","working_tree":true},
            {"bundle":"shared.formats","working_tree":true},
            {"bundle":"unused.product","working_tree":true}
        ])
    );
    assert_eq!(json_preview["scope"]["complete"], true);
    let flag_text = delivered(add_flags(&fixture).arg("--dry-run").output().unwrap());
    let request_text = delivered(with_stdin(
        add(&fixture, &["--request", "-", "--dry-run"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    assert_eq!(flag_text, request_text);
    for expected in [
        "Plan add · preview",
        "absent → Planned",
        ADD_TARGET,
        "EXPORT-6",
        "shared.formats",
    ] {
        assert!(flag_text.contains(expected), "{flag_text}");
    }
    assert!(!flag_text.contains("archive.planning"), "{flag_text}");
    assert!(!add_target(&fixture).exists());
    assert_eq!(
        fs::read(fixture.cwd.join(ADD_RESERVATION)).unwrap(),
        original_reservation
    );
    let base = result["base"].as_str().unwrap();
    let applied = delivered(
        add_flags(&fixture)
            .args(["--planning-id", "EXPORT-6", "--expect", base])
            .output()
            .unwrap(),
    );
    assert!(applied.contains("Plan add · committed"), "{applied}");
    let rows = fixture.ndjson(ADD_PLAN, &["show", ADD_TARGET, "--json"]);
    let record = rows.iter().find(|row| row["id"] == ADD_TARGET).unwrap();
    assert_eq!(record["parent"], "/increments/export");
    assert_eq!(
        record["depends_on"],
        json!(["/increments/export/tasks/EXPORT-1-contract"])
    );
    assert_eq!(
        record["specifications"],
        json!(["okf://shared.formats/reference/csv"])
    );
    for key in ["reading", "write_resources", "wave"] {
        assert_eq!(record[key], request["input"][key]);
    }
    let body = fixture.ndjson(ADD_PLAN, &["show", ADD_TARGET, "--body", "--json"]);
    assert_eq!(body[1]["body"], ADD_BODY);
    let reservation = fixture.ndjson(ADD_PLAN, &["show", "/identity-reservations", "--json"]);
    assert_eq!(
        reservation[1]["work_item_counters"],
        json!([{"owner":"EXPORT","last_issued":6}])
    );
    assert_eq!(
        reservation[1]["increment_ids"],
        json!(["EXPORT", "EXPORT-OLD"])
    );

    request["input"]["planning_id"] = json!("EXPORT-6");
    request["input"]["base"] = json!(base);
    let moved = "/increments/export/tasks/EXPORT-6-renamed-response";
    fixture.okf(ADD_PLAN, &["mv", ADD_TARGET, moved]);
    let retry = report(add_json(&fixture, &request, false));
    assert_eq!(retry["result"]["status"], "already-recorded");
    assert_eq!(retry["result"]["records"][0]["record"]["id"], moved);
    assert!(!add_target(&fixture).exists());
    let renamed = fixture.cwd.join(format!("invoice{moved}.md"));
    let renamed_bytes = fs::read(&renamed).unwrap();
    request["input"]["reading"]
        .as_array_mut()
        .unwrap()
        .reverse();
    completion_rejection(add_json(&fixture, &request, false), "identity-conflict");
    assert_eq!(fs::read(renamed).unwrap(), renamed_bytes);

    let mut child = add_increment();
    let preview = report(add_json(&fixture, &child, true));
    assert_eq!(
        preview["result"]["records"][0]["record"]["id"],
        "/increments/export/download"
    );
    child["input"]["base"] = preview["result"]["base"].clone();
    assert_eq!(
        report(add_json(&fixture, &child, false))["result"]["status"],
        "committed"
    );
    let nested = fixture.ndjson(ADD_PLAN, &["show", "/increments/export/download", "--json"]);
    assert_eq!(nested[1]["checkpoint"], child["input"]["checkpoint"]);
    let reservation = fixture.ndjson(ADD_PLAN, &["show", "/identity-reservations", "--json"]);
    assert_eq!(
        reservation[1]["work_item_counters"],
        json!([{"owner":"EXPORT","last_issued":6}])
    );
    assert_eq!(
        reservation[1]["increment_ids"],
        json!(["EXPORT", "EXPORT-DOWNLOAD", "EXPORT-OLD"])
    );
    assert_eq!(fs::read(foreign).unwrap(), foreign_bytes);
    assert_eq!(fs::read(product_path).unwrap(), product);
    assert_eq!(fs::read(fixture.cwd.join(".git/index")).unwrap(), index);
}

#[test]
fn add_rejects_unavailable_issuance_and_guarded_conflicts_without_reserving_an_id() {
    let fixture = add_fixture();
    let path = fixture.cwd.join(ADD_RESERVATION);
    let reservation = fs::read(&path).unwrap();
    let index = fs::read(fixture.cwd.join(".git/index")).unwrap();
    for (mut request, retired) in [(add_request(), "EXPORT-5"), (add_increment(), "EXPORT-OLD")] {
        request["input"]["planning_id"] = json!(retired);
        completion_rejection(add_json(&fixture, &request, true), "identity-conflict");
    }
    let mut wrong_type = add_request();
    wrong_type["input"]["specifications"][0]["id"] = json!("/increments/export");
    wrong_type["input"]["specifications"][0]["bundle"] = json!(ADD_PLAN);
    completion_rejection(add_json(&fixture, &wrong_type, true), "native-precondition");
    let mut cycle = add_request();
    cycle["input"]["depends_on"][0]["planning_id"] = json!("EXPORT");
    completion_rejection(add_json(&fixture, &cycle, true), "planning-cycle");
    assert_eq!(fs::read(&path).unwrap(), reservation);

    let mut request = add_request();
    fs::remove_file(&path).unwrap();
    completion_rejection(
        add_json(&fixture, &request, true),
        "issuance-history-unavailable",
    );
    request["input"]["planning_id"] = json!("EXPORT-9");
    completion_rejection(
        add_json(&fixture, &request, true),
        "issuance-history-unavailable",
    );
    assert!(!path.exists());
    fs::write(&path, &reservation).unwrap();
    fixture.okf(
        ADD_PLAN,
        &[
            "edit",
            "/identity-reservations",
            "--set-yaml",
            "work_item_counters=[{owner: EXPORT, last_issued: 1}]",
        ],
    );
    completion_rejection(
        add_json(&fixture, &request, true),
        "issuance-history-unavailable",
    );
    fs::write(&path, &reservation).unwrap();
    request["input"]
        .as_object_mut()
        .unwrap()
        .remove("planning_id");

    let preview = report(add_json(&fixture, &request, true));
    let base = preview["result"]["base"].as_str().unwrap();
    request["input"]["base"] = json!(base);
    request["input"]["planning_id"] = json!("EXPORT-6");
    let raced = fixture.interpose(
        add_flags(&fixture).args(["--planning-id", "EXPORT-6", "--expect", base, "--json"]),
        r#"
case " $* " in
    *' changeset apply '*)
        printf '\nRacing owner edit.\n' >> invoice/increments/export.md
        ;;
esac"#,
    );
    completion_rejection(raced, "changed-baseline");
    let owner = fixture.cwd.join("invoice/increments/export.md");
    let observed = fs::read(&owner).unwrap();
    assert!(observed.ends_with(b"Racing owner edit.\n"));
    completion_rejection(add_json(&fixture, &request, false), "changed-baseline");
    let text = add_flags(&fixture)
        .args(["--planning-id", "EXPORT-6", "--expect", base])
        .output()
        .unwrap();
    assert_status(&text, 2);
    assert!(text.stderr.is_empty());
    let text = String::from_utf8(text.stdout).unwrap();
    for expected in [
        "Plan add · rejected",
        "changed-baseline",
        ADD_TARGET,
        "shared.formats",
    ] {
        assert!(text.contains(expected), "{text}");
    }
    assert_eq!(fs::read(owner).unwrap(), observed);
    assert_eq!(fs::read(path).unwrap(), reservation);
    assert!(!add_target(&fixture).exists());
    assert_eq!(fs::read(fixture.cwd.join(".git/index")).unwrap(), index);
}

#[test]
fn add_rejects_conflicting_and_malformed_public_inputs() {
    let fixture = add_fixture();
    let reservation = fs::read(fixture.cwd.join(ADD_RESERVATION)).unwrap();
    // An Increment can declare prerequisites; its members inherit them.
    for field in ["reading", "write_resources"] {
        let mut increment = add_increment();
        increment["input"][field] = json!([]);
        let result = add_json(&fixture, &increment, true);
        assert_status(&result, 2);
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("WorkItem-only fields"));
    }
    for flags in [
        &["--dry-run", "--read-only"][..],
        &["--dry-run", "--title", "Another"][..],
        &[][..],
    ] {
        let result = add_flags(&fixture).args(flags).output().unwrap();
        assert_status(&result, 2);
        assert!(result.stdout.is_empty());
    }
    let result = with_stdin(
        add(&fixture, &["--request", "-", "--read-only", "--dry-run"]),
        &serde_json::to_vec(&add_request()).unwrap(),
    );
    assert_status(&result, 2);
    assert!(String::from_utf8_lossy(&result.stderr).contains("cannot be combined"));
    let mut malformed = add_request();
    malformed["input"]["parent"]["bundle"] = json!("archive.planning");
    assert_status(&add_json(&fixture, &malformed, true), 2);
    malformed = add_request();
    malformed["input"]["reading"][0]["heading"] = json!([]);
    assert_status(&add_json(&fixture, &malformed, true), 2);
    assert!(!add_target(&fixture).exists());
    assert_eq!(
        fs::read(fixture.cwd.join(ADD_RESERVATION)).unwrap(),
        reservation
    );
}

#[test]
fn add_increment_declares_prerequisites_that_later_members_inherit_and_refuses_owner_cycles() {
    let fixture = add_fixture();
    let download = "/increments/export/download";
    let flags = |prerequisite: &str| {
        let mut command = add(
            &fixture,
            &[
                "--bundle-id",
                ADD_PLAN,
                "--kind",
                "increment",
                "--title",
                "Invoice download follow-up",
                "--slug",
                "download",
                "--parent",
                "EXPORT",
                "--planning-id",
                "EXPORT-DOWNLOAD",
                "--body-file",
                "add-brief.md",
                "--outcome",
                "Deliver the invoice download.",
                "--integration-check",
                "Read filename and CSV bytes.",
                "--depends-on",
                prerequisite,
            ],
        );
        command.arg("--json");
        command
    };

    // An Increment depending on its own owner would deadlock the members that inherit it.
    let refused = completion_rejection(
        flags("EXPORT").arg("--dry-run").output().unwrap(),
        "planning-cycle",
    );
    let cycle = refused["result"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["code"] == "planning-cycle")
        .unwrap();
    let edge = |from: &str, kind: &str, to: &str| json!({"from":{"bundle":ADD_PLAN, "id":from}, "kind":kind, "to":{"bundle":ADD_PLAN, "id":to}});
    assert_eq!(
        cycle["cycle"],
        json!([
            edge(download, "depends-on", "/increments/export"),
            edge("/increments/export", "needs-member-outcome", download),
        ])
    );
    assert!(!fixture.cwd.join(format!("invoice{download}.md")).exists());

    let mut request = add_increment();
    request["input"]["depends_on"] = json!([{"bundle":ADD_PLAN, "planning_id":"EXPORT-1"}]);
    let preview = report(flags("EXPORT-1").arg("--dry-run").output().unwrap());
    assert_eq!(preview, report(add_json(&fixture, &request, true)));
    assert_eq!(preview["result"]["status"], "preview");
    request["input"]["base"] = preview["result"]["base"].clone();
    assert_eq!(
        report(add_json(&fixture, &request, false))["result"]["status"],
        "committed"
    );
    let record = fixture.ndjson(ADD_PLAN, &["show", download, "--json"]);
    assert_eq!(
        record[1]["depends_on"],
        json!(["/increments/export/tasks/EXPORT-1-contract"])
    );

    // A member added afterwards declares no prerequisite and still waits on the Increment's.
    let mut member = add_request();
    let input = member["input"].as_object_mut().unwrap();
    for field in ["depends_on", "specifications", "reading", "wave"] {
        input.remove(field);
    }
    input.insert(
        "parent".into(),
        json!({"bundle":ADD_PLAN, "planning_id":"EXPORT-DOWNLOAD"}),
    );
    input.insert("slug".into(), json!("download-bytes"));
    let preview = report(add_json(&fixture, &member, true));
    member["input"]["base"] = preview["result"]["base"].clone();
    member["input"]["planning_id"] = preview["result"]["records"][0]["planning_id"].clone();
    let committed = report(add_json(&fixture, &member, false));
    assert_eq!(committed["result"]["status"], "committed");
    let item = committed["result"]["records"][0]["record"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let available = report(
        fixture
            .command(CENTIMANE)
            .args(["plan", "available", "--bundle-id", ADD_PLAN])
            .args(["--increment", "EXPORT-DOWNLOAD", "--json"])
            .output()
            .unwrap(),
    );
    let row = &available["result"]["work_items"][0];
    assert_eq!(row["planning_id"], "EXPORT-DOWNLOAD-1");
    assert_eq!(row["prerequisites"], "met");
    assert_eq!(
        row["findings"][0]["chain"],
        json!([
            edge(&item, "part-of", download),
            edge(
                download,
                "depends-on",
                "/increments/export/tasks/EXPORT-1-contract"
            ),
        ])
    );
}
