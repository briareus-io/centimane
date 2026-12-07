#![cfg(unix)]

mod common;
#[expect(
    dead_code,
    reason = "each test crate uses a subset of the plan fixtures"
)]
mod plan_support;

use common::*;
use plan_support::*;
use serde_json::{Value, json};
use std::fs;

#[test]
fn retirement_preflight_keeps_reference_and_recovery_evidence_independent() {
    const BUNDLE: &str = "invoice.planning";
    const TARGET: &str = "/increments/export/tasks/EXPORT-1-contract";
    const TARGET_FILE: &str = "invoice/increments/export/tasks/EXPORT-1-contract.md";
    const MOVED: &str = "/increments/archive/tasks/EXPORT-1-contract";
    const MOVED_FILE: &str = "invoice/increments/archive/tasks/EXPORT-1-contract.md";
    let fixture = Fixture::new();
    fixture.okf(
        BUNDLE,
        &[
            "add",
            "/reference",
            "--type",
            "Lesson",
            "--title",
            "Reference",
            "--body",
            "[Contract](increments/export/tasks/EXPORT-1-contract.md)",
        ],
    );
    fixture.okf(
        "archive.planning",
        &[
            "add",
            "/reference",
            "--type",
            "Lesson",
            "--title",
            "Foreign reference",
            "--body",
            "[Contract](okf://invoice.planning/increments/export/tasks/EXPORT-1-contract.md)",
        ],
    );
    fixture.okf(
        BUNDLE,
        &[
            "add",
            "/defect",
            "--type",
            "Defect",
            "--title",
            "Read error",
            "--set",
            "state=Open",
        ],
    );
    let original = fs::read(fixture.cwd.join(TARGET_FILE)).unwrap();
    std::os::unix::fs::symlink(TARGET_FILE, fixture.cwd.join("final-link.md")).unwrap();

    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "."]);
    fixture.git(&[
        "-c",
        "user.email=test@example.invalid",
        "-c",
        "user.name=Test",
        "commit",
        "--quiet",
        "-m",
        "Commit retirement baseline",
    ]);
    let revision = String::from_utf8(fixture.git(&["rev-parse", "HEAD"])).unwrap();
    let revision = revision.trim();
    let index = fs::read(fixture.cwd.join(".git/index")).unwrap();
    let status = || {
        fixture.git(&[
            "--no-optional-locks",
            "status",
            "--porcelain",
            "--untracked-files=all",
        ])
    };
    let command = || {
        let mut command = fixture.command(CENTIMANE);
        command.args(["plan", "retirement-preflight"]);
        command
    };
    let with_flags = |record: &str, final_file: &str, baseline: Option<(&str, &str)>| {
        let mut command = command();
        command.args([
            "--bundle-id",
            BUNDLE,
            "--record",
            record,
            "--repository",
            ".",
            "--final-file",
            final_file,
        ]);
        if let Some((revision, path)) = baseline {
            command.args(["--revision", revision, "--baseline-path", path]);
        }
        command
    };
    let json_flags = |record: &str, final_file: &str, baseline: Option<(&str, &str)>| {
        report(
            with_flags(record, final_file, baseline)
                .arg("--json")
                .output()
                .unwrap(),
        )
    };
    let baseline = Some((revision, TARGET_FILE));
    let matching = json_flags("EXPORT-1", TARGET_FILE, baseline);
    let incoming = matching["result"]["incoming"].as_array().unwrap();
    assert_eq!(
        matching["scope"]["requested"],
        json!([{"bundle": BUNDLE}, {"repository": "."}])
    );
    assert_eq!(matching["scope"]["complete"], true);
    assert_eq!(
        matching["result"]["selection"]["record"],
        json!({"bundle": BUNDLE, "id": TARGET})
    );
    assert_eq!(matching["result"]["recovery"]["status"], "exact-match");
    assert_eq!(incoming.len(), 2);
    let typed = incoming
        .iter()
        .find(|row| row["edge"]["reference_rule"] == "depends_on")
        .unwrap();
    assert_eq!(typed["edge"]["source"]["id"], INVOICE);
    assert_eq!(typed["edge"]["target"]["id"], TARGET);
    assert_eq!(typed["edge"]["location"], "depends_on[0]");
    assert_eq!(
        typed["dependent"],
        json!({"type": "WorkItem", "planning_id": "EXPORT-2", "state": "Planned"})
    );
    let prose = incoming
        .iter()
        .find(|row| row["edge"]["source"]["id"] == "/reference")
        .unwrap();
    assert_eq!(prose["edge"]["source"]["bundle"], BUNDLE);
    assert_eq!(
        prose["edge"]["resource"],
        "increments/export/tasks/EXPORT-1-contract.md"
    );
    assert!(prose.get("dependent").is_none());
    let wider = fixture.ndjson(
        BUNDLE,
        &[
            "backlinks",
            TARGET,
            "--scope-bundle",
            "archive.planning",
            "--details",
            "--full-scan",
            "--json",
        ],
    );
    assert!(
        wider.iter().any(
            |row| row["kind"] == "bundle-edge" && row["source"]["bundle"] == "archive.planning"
        )
    );

    fs::write(
        fixture.cwd.join(TARGET_FILE),
        [&original[..], b"\nDirty edit.\n"].concat(),
    )
    .unwrap();
    let pre_report = status();
    let mismatch = json_flags("EXPORT-1", TARGET_FILE, baseline);
    assert_eq!(
        mismatch["result"]["incoming"],
        matching["result"]["incoming"]
    );
    assert_eq!(mismatch["result"]["recovery"]["status"], "different-bytes");
    let request = json!({
        "operation": "retirement-preflight",
        "scope": [{"repository": "."}, {"bundle": BUNDLE}],
        "input": {
            "record": {"bundle": BUNDLE, "planning_id": "EXPORT-1"},
            "final_file": TARGET_FILE,
            "baseline": {"revision": revision, "path": TARGET_FILE},
        },
    });
    let request_bytes = serde_json::to_vec(&request).unwrap();
    let request_file = fixture.root.path().join("retirement.json");
    fs::write(&request_file, &request_bytes).unwrap();
    let json_file_form = command()
        .arg("--request")
        .arg(&request_file)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(report(json_file_form), mismatch);
    let mut json_stdin_form = command();
    json_stdin_form.args(["--request", "-", "--json"]);
    assert_eq!(
        report(with_stdin(json_stdin_form, &request_bytes)),
        mismatch
    );

    let text = delivered(
        with_flags("EXPORT-1", TARGET_FILE, baseline)
            .output()
            .unwrap(),
    );
    let mut text_stdin_form = command();
    text_stdin_form.args(["--request", "-"]);
    assert_eq!(delivered(with_stdin(text_stdin_form, &request_bytes)), text);
    assert_eq!(
        delivered(
            command()
                .arg("--request")
                .arg(&request_file)
                .output()
                .unwrap()
        ),
        text
    );
    for expected in [
        "Scope complete",
        "invoice.planning",
        "authored indexes",
        "other bundles",
        "depends_on[0]",
        "ordinary-path",
        "body:line:",
        "Planned",
        TARGET,
        TARGET_FILE,
        revision,
        "different-bytes",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in {text}");
    }
    assert!(!text.contains("archive.planning"));
    assert_eq!(status(), pre_report);
    assert_eq!(
        fs::read(fixture.cwd.join(TARGET_FILE)).unwrap(),
        [&original[..], b"\nDirty edit.\n"].concat()
    );
    assert_eq!(fs::read(fixture.cwd.join(".git/index")).unwrap(), index);
    assert_eq!(
        String::from_utf8(fixture.git(&["rev-parse", "HEAD"]))
            .unwrap()
            .trim(),
        revision
    );

    fs::write(fixture.cwd.join("untracked.md"), &original).unwrap();
    for (final_file, supplied_baseline, expected) in [
        ("untracked.md", baseline, "exact-match"),
        (TARGET_FILE, None, "baseline-unavailable"),
        (
            TARGET_FILE,
            Some(("1111111111111111111111111111111111111111", TARGET_FILE)),
            "revision-unavailable",
        ),
        (TARGET_FILE, Some((revision, "untracked.md")), "path-absent"),
        ("absent.md", baseline, "final-file-unavailable"),
        ("final-link.md", baseline, "incompatible-path-type"),
        (
            TARGET_FILE,
            Some((revision, "final-link.md")),
            "incompatible-path-type",
        ),
    ] {
        let output = json_flags("EXPORT-1", final_file, supplied_baseline);
        assert_eq!(output["result"]["recovery"]["status"], expected);
        assert_eq!(output["result"]["incoming"], matching["result"]["incoming"]);
    }
    let mut missing_repo = command();
    missing_repo.args([
        "--bundle-id",
        BUNDLE,
        "--record",
        "EXPORT-1",
        "--repository",
        "absent",
        "--final-file",
        TARGET_FILE,
    ]);
    let text = delivered(missing_repo.output().unwrap());
    assert!(
        text.contains("Scope incomplete")
            && text.contains("repository-unavailable")
            && text.contains("Planned")
    );
    let missing = report(missing_repo.arg("--json").output().unwrap());
    assert_eq!(missing["scope"]["complete"], false);
    assert_eq!(
        missing["result"]["recovery"]["status"],
        "repository-unavailable"
    );
    assert_eq!(
        missing["result"]["incoming"],
        matching["result"]["incoming"]
    );
    let selected_defect = json_flags(
        "/defect",
        "invoice/defect.md",
        Some((revision, "invoice/defect.md")),
    );
    assert_eq!(
        selected_defect["result"]["selection"]["record"]["id"],
        "/defect"
    );
    assert!(
        selected_defect["result"]["selection"]
            .get("planning_id")
            .is_none()
    );
    assert_eq!(
        selected_defect["result"]["recovery"]["status"],
        "exact-match"
    );

    fs::write(fixture.cwd.join(TARGET_FILE), &original).unwrap();
    fs::create_dir_all(fixture.cwd.join(MOVED_FILE).parent().unwrap()).unwrap();
    fs::rename(fixture.cwd.join(TARGET_FILE), fixture.cwd.join(MOVED_FILE)).unwrap();
    for path in [
        format!("invoice{INVOICE}.md"),
        "invoice/reference.md".to_owned(),
    ] {
        let path = fixture.cwd.join(path);
        let body = fs::read_to_string(&path).unwrap().replace(
            TARGET.trim_start_matches('/'),
            MOVED.trim_start_matches('/'),
        );
        fs::write(path, body).unwrap();
    }
    let moved = json_flags("EXPORT-1", MOVED_FILE, baseline);
    assert_eq!(moved["result"]["selection"]["record"]["id"], MOVED);
    assert_eq!(moved["result"]["recovery"]["status"], "exact-match");
    assert_eq!(moved["result"]["recovery"]["baseline"]["path"], TARGET_FILE);
    assert_eq!(moved["result"]["recovery"]["final_file"], MOVED_FILE);
    assert_eq!(moved["result"]["incoming"].as_array().unwrap().len(), 2);
    assert!(
        moved["result"]["incoming"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["edge"]["target"]["id"] == MOVED)
    );
    let old = json_flags(TARGET, MOVED_FILE, baseline);
    assert_eq!(old["result"]["selection"]["status"], "not-found");
    assert_eq!(old["result"]["recovery"]["status"], "exact-match");
    assert_eq!(fs::read(fixture.cwd.join(".git/index")).unwrap(), index);
}

#[test]
fn retirement_preflight_validates_public_requests_and_reports_execution_failure() {
    let fixture = Fixture::new();
    let help = delivered(
        fixture
            .command(CENTIMANE)
            .args(["plan", "--help"])
            .output()
            .unwrap(),
    );
    assert!(help.contains("retirement-preflight"));
    let command = || {
        let mut command = fixture.command(CENTIMANE);
        command.args(["plan", "retirement-preflight"]);
        command
    };
    let help = delivered(
        command()
            .current_dir(fixture.root.path())
            .arg("--help")
            .output()
            .unwrap(),
    );
    assert!(help.contains("--baseline-path") && help.contains("--request <file|->"));
    let request = json!({
        "operation": "retirement-preflight",
        "scope": [{"bundle": "invoice.planning"}, {"repository": "."}],
        "input": {"record": {"bundle": "invoice.planning", "planning_id": "EXPORT-1"}, "final_file": "record.md"},
    });
    let rejected = |flags: &[&str], body: &Value| {
        let mut invocation = command();
        invocation.args(flags);
        let output = with_stdin(invocation, &serde_json::to_vec(body).unwrap());
        assert_status(&output, 2);
        assert!(output.stdout.is_empty() && !output.stderr.is_empty());
    };
    rejected(
        &["--request", "-", "--bundle-id", "invoice.planning"],
        &request,
    );
    let mut wrong_operation = request.clone();
    wrong_operation["operation"] = json!("context");
    rejected(&["--request", "-"], &wrong_operation);
    let mut missing_repo = request.clone();
    missing_repo["scope"] = json!([{"bundle": "invoice.planning"}]);
    rejected(&["--request", "-"], &missing_repo);
    let mut wrong_repo = request.clone();
    wrong_repo["input"]["final_file"] = json!("../outside");
    rejected(&["--request", "-"], &wrong_repo);
    let duplicate = request.to_string().replacen(
        "\"final_file\":\"record.md\"",
        "\"final_file\":\"record.md\",\"final_file\":\"second.md\"",
        1,
    );
    let mut duplicate_request = command();
    duplicate_request.args(["--request", "-"]);
    let output = with_stdin(duplicate_request, duplicate.as_bytes());
    assert_status(&output, 2);
    assert!(output.stdout.is_empty() && !output.stderr.is_empty());
    let output = command()
        .args([
            "--bundle-id",
            "invoice.planning",
            "--record",
            "EXPORT-1",
            "--repository",
            ".",
            "--final-file",
            "record.md",
            "--revision",
            "1111111111111111111111111111111111111111",
        ])
        .output()
        .unwrap();
    assert_status(&output, 2);
    assert!(output.stdout.is_empty() && !output.stderr.is_empty());
    let mut executable_failure = command();
    executable_failure.args([
        "--bundle-id",
        "invoice.planning",
        "--record",
        "EXPORT-1",
        "--repository",
        ".",
        "--final-file",
        "record.md",
        "--json",
    ]);
    let failed = fixture.interpose(&mut executable_failure, "exit 1");
    assert_status(&failed, 1);
    assert!(failed.stdout.is_empty() && !failed.stderr.is_empty());
}

#[test]
fn retirement_preflight_withholds_a_mixed_planning_baseline() {
    const TARGET_FILE: &str = "invoice/increments/export/tasks/EXPORT-1-contract.md";
    for json in [false, true] {
        let fixture = Fixture::new();
        fixture.okf(
            "invoice.planning",
            &["edit", INVOICE, "--set", "state=Active"],
        );
        fixture.git(&["init", "--quiet"]);
        fixture.git(&["add", "."]);
        fixture.git(&[
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "user.name=Test",
            "commit",
            "--quiet",
            "-m",
            "Commit retirement baseline",
        ]);
        let revision = String::from_utf8(fixture.git(&["rev-parse", "HEAD"])).unwrap();
        let mut command = fixture.command(CENTIMANE);
        command.args([
            "plan",
            "retirement-preflight",
            "--bundle-id",
            "invoice.planning",
            "--record",
            "EXPORT-1",
            "--repository",
            ".",
            "--final-file",
            TARGET_FILE,
            "--revision",
            revision.trim(),
            "--baseline-path",
            TARGET_FILE,
        ]);
        if json {
            command.arg("--json");
        }
        let output = fixture.interpose(
            &mut command,
            &format!(
                r#"
case " $* " in
    *" show {INVOICE} "*)
        "$CENTIMANE_TEST_NATIVE_OKF" --bundle-id invoice.planning --guidance off \
            edit {INVOICE} --set state=Done --unset depends_on >/dev/null
        ;;
esac
"#
            ),
        );
        let changed = fs::read_to_string(fixture.cwd.join(format!("invoice{INVOICE}.md"))).unwrap();
        assert!(changed.contains("state: Done") && !changed.contains("depends_on:"));
        if json {
            let report = report(output);
            assert_eq!(report["scope"]["complete"], false);
            assert!(
                report["scope"]["unavailable"][0]["reason"]
                    .as_str()
                    .unwrap()
                    .contains("baseline changed")
            );
            assert_eq!(
                report["scope"]["unavailable"][0]["bundle"],
                "invoice.planning"
            );
            assert!(
                report["scope"]["examined"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|entry| entry.get("bundle").is_none())
            );
            assert_eq!(report["result"]["selection"]["status"], "unresolved");
            assert!(report["result"]["selection"].get("record").is_none());
            assert_eq!(report["result"]["incoming"], json!([]));
            assert_eq!(report["result"]["recovery"]["status"], "exact-match");
        } else {
            let text = delivered(output);
            for expected in [
                "Scope incomplete",
                "baseline changed",
                "unresolved",
                "Recovery exact-match",
            ] {
                assert!(text.contains(expected), "{text}");
            }
            assert!(!text.contains("depends_on[0]") && !text.contains(INVOICE));
        }
    }
}

#[test]
fn retirement_preflight_accepts_literal_option_shaped_paths() {
    let fixture = Fixture::new();
    fs::write(
        fixture.cwd.join("--literal.md"),
        b"Designated final bytes.\n",
    )
    .unwrap();
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "."]);
    fixture.git(&[
        "-c",
        "user.email=test@example.invalid",
        "-c",
        "user.name=Test",
        "commit",
        "--quiet",
        "-m",
        "Commit literal recovery path",
    ]);
    let revision = String::from_utf8(fixture.git(&["rev-parse", "HEAD"])).unwrap();
    let revision = revision.trim();
    std::os::unix::fs::symlink(".", fixture.cwd.join("--repository")).unwrap();
    let request = json!({
        "operation": "retirement-preflight",
        "scope": [{"bundle": "invoice.planning"}, {"repository": "--repository"}],
        "input": {
            "record": {"bundle": "invoice.planning", "planning_id": "EXPORT-1"},
            "final_file": "--literal.md",
            "baseline": {"revision": revision, "path": "--literal.md"},
        },
    });
    fs::write(
        fixture.cwd.join("--request.json"),
        serde_json::to_vec(&request).unwrap(),
    )
    .unwrap();
    for format in [None, Some("--json")] {
        let run = |args: &[&str]| {
            delivered(
                fixture
                    .command(CENTIMANE)
                    .args(["plan", "retirement-preflight"])
                    .args(args)
                    .args(format)
                    .output()
                    .unwrap(),
            )
        };
        let flags = run(&[
            "--bundle-id=invoice.planning",
            "--record=EXPORT-1",
            "--repository=--repository",
            "--final-file=--literal.md",
            &format!("--revision={revision}"),
            "--baseline-path=--literal.md",
        ]);
        assert!(flags.contains("exact-match") && flags.contains("--literal.md"));
        assert_eq!(flags, run(&["--request=--request.json"]));
    }
}
