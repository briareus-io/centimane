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
use serde_json::{Value, json};
use std::fs;

#[test]
fn start_public_forms_preserve_the_prepared_scope_for_one_confirmed_start() {
    let (fixture, base, starts) = start_fixture();
    let request = json!({
        "operation": "start",
        "scope": [{"bundle": "invoice.planning"}],
        "input": {"base": base, "starts": [starts[0].clone()]}
    });
    let naming_path = fixture.cwd.join(format!("invoice{PREPARE_NAMING}.md"));
    let owner_path = fixture.cwd.join("invoice/increments/export.md");
    let other_plan = fs::read(fixture.cwd.join(format!("archive{ARCHIVE}.md"))).unwrap();
    let product = fs::read(fixture.cwd.join("product/contracts/columns.md")).unwrap();
    let external = fs::read(fixture.cwd.join("unused/unused.md")).unwrap();
    let index_path = fixture.cwd.join(".git/index");
    let original_index = fs::read(&index_path).unwrap();
    let original_owner = fs::read(&owner_path).unwrap();
    let original_naming = fs::read(&naming_path).unwrap();
    let single = [
        "--bundle-id",
        "invoice.planning",
        "--record",
        "EXPORT-2",
        "--started-by",
        "builder:csv",
        "--evidence",
        "evidence/csv-start.json",
        "--progress-file",
        "progress.md",
        "--expect",
        &base,
    ];
    fs::write(fixture.cwd.join("progress.md"), "Observed CSV work begin.").unwrap();
    let flags = report(
        start(&fixture, &single)
            .args(["--dry-run", "--json"])
            .output()
            .unwrap(),
    );
    let structured = report(with_stdin(
        start(&fixture, &["--request", "-", "--dry-run", "--json"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    assert_eq!(flags, structured);
    assert_eq!(flags["result"]["base"], base);
    assert_eq!(flags["scope"]["complete"], true);
    assert_eq!(
        flags["scope"]["examined"],
        json!([
            {"bundle":"invoice.planning","working_tree":true},
            {"bundle":"invoice.product","working_tree":true},
            {"bundle":"unused.product","working_tree":true}
        ])
    );
    let text = delivered(start(&fixture, &single).arg("--dry-run").output().unwrap());
    assert!(text.contains("examined unused.product · working tree"));
    assert!(text.contains("EXPORT-2") && text.contains("Planned → Active"));
    assert_eq!(fs::read(&owner_path).unwrap(), original_owner);

    let published = report(start(&fixture, &single).arg("--json").output().unwrap());
    assert_eq!(published["result"]["status"], "committed");
    assert_eq!(published["scope"], flags["scope"]);
    let body = |id| {
        fixture
            .ndjson("invoice.planning", &["show", id, "--body", "--json"])
            .into_iter()
            .find(|row| row["kind"] == "body")
            .unwrap()["body"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let owner = body("/increments/export");
    assert!(owner.contains("Retain earlier owner progress."));
    assert_eq!(
        owner
            .matches("- [EXPORT-2-write-csv](export/tasks/EXPORT-2-write-csv.md)")
            .count(),
        1
    );
    assert!(!owner.contains("EXPORT-3-name-csv"));
    let observation = body(INVOICE);
    for expected in [
        "write_invoice_csv",
        "builder:csv",
        "evidence/csv-start.json",
        "Observed CSV work begin.",
    ] {
        assert!(observation.contains(expected), "{observation}");
    }
    assert_eq!(fs::read(&naming_path).unwrap(), original_naming);
    assert_eq!(fs::read(&index_path).unwrap(), original_index);
    assert_eq!(
        fs::read(fixture.cwd.join(format!("archive{ARCHIVE}.md"))).unwrap(),
        other_plan
    );
    assert_eq!(
        fs::read(fixture.cwd.join("product/contracts/columns.md")).unwrap(),
        product
    );
    assert_eq!(
        fs::read(fixture.cwd.join("unused/unused.md")).unwrap(),
        external
    );

    let retry = start(&fixture, &single).output().unwrap();
    assert_status(&retry, 2);
    assert!(retry.stderr.is_empty());
    let text = String::from_utf8(retry.stdout).unwrap();
    assert!(text.contains("inspect-existing-effect") && text.contains("changed-baseline"));
    assert!(text.contains(&format!("invoice.planning:{INVOICE} · EXPORT-2 · Active")));
    assert_eq!(body(INVOICE), observation);
    assert_eq!(body("/increments/export"), owner);
}

#[test]
fn start_publishes_both_observations_and_refuses_a_racing_native_apply() {
    let (fixture, base, starts) = start_fixture();
    write_start_input(&fixture, "starts.json", &starts);
    let flags = [
        "--bundle-id",
        "invoice.planning",
        "--starts-file",
        "starts.json",
        "--expect",
        &base,
        "--json",
    ];
    let owner_path = fixture.cwd.join("invoice/increments/export.md");
    let csv_path = fixture.cwd.join(PREPARE_CSV_FILE);
    let naming_path = fixture.cwd.join(format!("invoice{PREPARE_NAMING}.md"));
    let index = fs::read(fixture.cwd.join(".git/index")).unwrap();
    let bodies = [&owner_path, &csv_path, &naming_path].map(|path| fs::read(path).unwrap());
    let racing = fixture.interpose(
        &mut start(&fixture, &flags),
        r#"
case " $* " in
    *' changeset apply '*)
        printf '\nIntervening Planning edit.\n' >> invoice/increments/export.md
        ;;
esac"#,
    );
    assert_status(&racing, 2);
    assert!(racing.stderr.is_empty());
    let refusal: Value = serde_json::from_slice(&racing.stdout).unwrap();
    assert_eq!(refusal["result"]["status"], "rejected");
    assert_eq!(refusal["result"]["findings"][0]["code"], "changed-baseline");
    assert!(
        fs::read_to_string(&owner_path)
            .unwrap()
            .contains("Intervening Planning edit.")
    );
    assert_eq!(fs::read(&csv_path).unwrap(), bodies[1]);
    assert_eq!(fs::read(&naming_path).unwrap(), bodies[2]);
    assert_eq!(fs::read(fixture.cwd.join(".git/index")).unwrap(), index);

    let fresh = report(prepared_flags(&fixture, true).output().unwrap());
    let request = json!({
        "operation": "start",
        "scope": [{"bundle": "invoice.planning"}],
        "input": {"base": fresh["result"]["base"], "starts": starts},
    });
    write_start_input(&fixture, "start-request.json", &request);
    let published = report(
        start(&fixture, &["--request", "start-request.json", "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(published["result"]["status"], "committed");
    assert_eq!(published["result"]["records"].as_array().unwrap().len(), 3);
    let owner = fs::read_to_string(owner_path).unwrap();
    assert_eq!(owner.matches("## Contributing starts").count(), 1);
    assert_eq!(
        owner
            .matches("- [EXPORT-2-write-csv](export/tasks/EXPORT-2-write-csv.md)")
            .count(),
        1
    );
    assert_eq!(
        owner
            .matches("- [EXPORT-3-name-csv](export/tasks/EXPORT-3-name-csv.md)")
            .count(),
        1
    );
    assert!(!owner.contains("okf://invoice.planning"));
    assert!(owner.contains("Intervening Planning edit."));
    assert!(
        fs::read_to_string(csv_path)
            .unwrap()
            .contains("builder:csv")
    );
    assert!(
        fs::read_to_string(naming_path)
            .unwrap()
            .contains("builder:naming")
    );
    assert_eq!(fs::read(fixture.cwd.join(".git/index")).unwrap(), index);
}

#[test]
fn start_rejects_an_immutable_planning_source_like_other_write_commands() {
    let (fixture, _, _) = start_fixture();
    fs::write(fixture.cwd.join("progress.md"), "Observed CSV work begin.").unwrap();
    let args = [
        "--bundle-id",
        "invoice.planning",
        "--record",
        "EXPORT-2",
        "--started-by",
        "builder:csv",
        "--evidence",
        "evidence/csv-start.json",
        "--progress-file",
        "progress.md",
        "--dry-run",
        "--json",
    ];
    // Report the Planning selection as a read-only Git snapshot.
    let output = fixture.interpose(
        start(&fixture, &args).env("CENTIMANE_TEST_SNAPSHOT", "invoice.planning"),
        r#"
case " $* " in
    *" --bundle-id $CENTIMANE_TEST_SNAPSHOT bundle select "*)
        "$CENTIMANE_TEST_NATIVE_OKF" "$@" |
            sed 's/"source":"directory","access":"read-write","token"/"source":"git-snapshot","access":"read-only","token"/'
        exit 0
        ;;
esac"#,
    );
    let result = completion_rejection(output, "planning-unavailable");
    assert!(
        result.to_string().contains("immutable"),
        "start must refuse the immutable source before reading it: {result}"
    );
}

#[test]
fn start_preview_of_a_single_increment_checks_inputs_and_publishes_its_own_observation() {
    let (fixture, _, _) = start_fixture();
    fs::write(
        fixture.cwd.join("progress.md"),
        "Began the integration checkpoint.",
    )
    .unwrap();
    let inputs = [
        "--bundle-id=invoice.planning",
        "--record",
        "/increments/export",
        "--started-by",
        "orchestrator",
        "--evidence",
        "evidence/integration-start.json",
        "--progress-file",
        "progress.md",
    ];
    for args in [
        vec!["--request", "-", "--dry-run", "--evidence", "evidence.json"],
        vec![
            "--bundle-id",
            "invoice.planning",
            "--starts-file",
            "missing.json",
            "--record",
            "EXPORT-2",
        ],
    ] {
        let output = start(&fixture, &args).output().unwrap();
        assert_status(&output, 2);
        assert!(output.stdout.is_empty());
    }
    let no_base = start(&fixture, &inputs).output().unwrap();
    assert_status(&no_base, 2);
    assert!(no_base.stdout.is_empty());
    let preview = report(
        start(&fixture, &inputs)
            .args(["--dry-run", "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(preview["result"]["records"].as_array().unwrap().len(), 1);
    let base = preview["result"]["base"].as_str().unwrap();
    let published = report(
        start(&fixture, &inputs)
            .args(["--expect", base, "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(published["result"]["status"], "committed");
    let owner = fs::read_to_string(fixture.cwd.join("invoice/increments/export.md")).unwrap();
    assert!(owner.contains("Began the integration checkpoint."));
    assert!(
        fs::read_to_string(fixture.cwd.join(PREPARE_CSV_FILE))
            .unwrap()
            .contains("state: Planned")
    );
}

#[test]
fn start_links_a_same_bundle_start_without_a_cross_bundle_reference_scope() {
    let (fixture, _, _) = start_fixture();
    for record in ["/increments/export", INVOICE, PREPARE_NAMING] {
        fixture.okf(
            "invoice.planning",
            &["edit", record, "--unset", "specifications"],
        );
    }
    fixture.git(&["add", "-A"]);
    fs::write(fixture.cwd.join("progress.md"), "Observed CSV work begin.").unwrap();
    let inputs = [
        "--bundle-id=invoice.planning",
        "--record",
        "EXPORT-2",
        "--started-by",
        "builder:csv",
        "--evidence",
        "evidence/csv-start.json",
        "--progress-file",
        "progress.md",
    ];
    let preview = report(
        start(&fixture, &inputs)
            .args(["--dry-run", "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(preview["result"]["status"], "preview", "{preview}");
    let base: Value = serde_json::from_str(preview["result"]["base"].as_str().unwrap()).unwrap();
    assert_eq!(base["validation_bundles"], json!([]));
    let published = report(
        start(&fixture, &inputs)
            .args([
                "--expect",
                preview["result"]["base"].as_str().unwrap(),
                "--json",
            ])
            .output()
            .unwrap(),
    );
    assert_eq!(published["result"]["status"], "committed", "{published}");
    let owner = fs::read_to_string(fixture.cwd.join("invoice/increments/export.md")).unwrap();
    assert!(owner.contains("- [EXPORT-2-write-csv](export/tasks/EXPORT-2-write-csv.md)"));
    assert!(!owner.contains("okf://invoice.planning"));
    let backlinks = fixture.ndjson(
        "invoice.planning",
        &["backlinks", INVOICE, "--full-scan", "--json"],
    );
    assert!(
        backlinks
            .iter()
            .any(|row| row.to_string().contains("\"/increments/export\"")),
        "the relative start link must resolve natively: {backlinks:?}"
    );
}

#[test]
fn start_preserves_contributing_records_with_unusual_concept_paths() {
    let fixture = Fixture::new();
    let owner = "/items/sub/work";
    let items = [
        ("/items/sub", "LINKS-1"),
        ("/items/sub/member with spaces", "LINKS-2"),
        ("/items/sub/member#fragment", "LINKS-3"),
        ("/items/sub/member?query", "LINKS-4"),
    ];
    let owner_file = fixture.cwd.join("invoice/items/sub/work.md");
    fs::create_dir_all(owner_file.parent().unwrap()).unwrap();
    fs::write(
        &owner_file,
        "---\ntype: Increment\ntitle: Links\nplanning_id: LINKS\nstate: Planned\n---\n",
    )
    .unwrap();
    for (record, id) in items {
        let file = fixture.cwd.join(format!("invoice{record}.md"));
        fs::write(
            file,
            format!("---\ntype: WorkItem\ntitle: Link target\nplanning_id: {id}\nstate: Planned\nparent: {owner}\n---\n"),
        )
        .unwrap();
    }
    let mut request = json!({
        "operation": "start",
        "scope": [{"bundle": "invoice.planning"}],
        "input": {"starts": items.map(|(_, id)| json!({
            "record": {"bundle": "invoice.planning", "planning_id": id},
            "started_by": "builder:fixture",
            "evidence": "evidence/observed.json",
            "progress": "Started the planned work."
        }))}
    });
    let preview = report(with_stdin(
        start(&fixture, &["--request", "-", "--dry-run", "--json"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    request["input"]["base"] = preview["result"]["base"].clone();
    let published = report(with_stdin(
        start(&fixture, &["--request", "-", "--json"]),
        &serde_json::to_vec(&request).unwrap(),
    ));
    assert_eq!(published["result"]["status"], "committed");
    assert_eq!(published["result"]["records"].as_array().unwrap().len(), 5);
    let body = fs::read_to_string(owner_file).unwrap();
    for line in [
        "- [sub](../sub.md)",
        "- [member with spaces](<member with spaces.md>)",
        "- ` /items/sub/member#fragment `",
        "- ` /items/sub/member?query `",
    ] {
        assert!(body.contains(line), "{body}");
    }
    for (record, _) in &items[..2] {
        let backlinks = fixture.ndjson(
            "invoice.planning",
            &["backlinks", record, "--full-scan", "--json"],
        );
        assert!(
            backlinks
                .iter()
                .any(|row| { row["kind"] == "bundle-backlink" && row["id"] == owner }),
            "{backlinks:?}"
        );
    }
    for (record, _) in &items[2..] {
        let context = report(
            fixture
                .context(&[
                    "--bundle-id",
                    "invoice.planning",
                    "--record",
                    record,
                    "--json",
                ])
                .output()
                .unwrap(),
        );
        assert_eq!(
            context["result"]["selection"]["record"]["id"], *record,
            "{context}"
        );
    }
}
