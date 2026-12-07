#![cfg(unix)]

mod common;
#[expect(
    dead_code,
    reason = "each test crate uses a subset of the plan fixtures"
)]
mod plan_support;

use common::*;
use plan_support::available::*;
use plan_support::parallel::*;
use plan_support::structure::*;
use plan_support::*;
use serde_json::{Value, json};
use std::fs;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;

#[test]
fn comparison_repository_flags_match_requests_and_show_effective_namespace() {
    let fixture = Fixture::new();
    let explicit = fixture.cwd.join("code");
    fs::create_dir(&explicit).unwrap();
    let explicit = explicit.canonicalize().unwrap();
    let repository = explicit.to_str().unwrap();
    for (command, operation, extra, input) in [
        ("check", "plan-structure", &[][..], json!({})),
        (
            "parallel",
            "parallel-work",
            &["--builders", "1"][..],
            json!({"builders": 1}),
        ),
    ] {
        let invoke = |args: &[&str]| {
            let mut invocation = fixture.command(CENTIMANE);
            invocation.args(["plan", command]).args(args);
            invocation
        };
        let mut flags = vec!["--bundle-id", AVAILABLE_BUNDLE];
        flags.extend_from_slice(extra);
        let mut as_json = flags.clone();
        as_json.push("--json");
        let unknown = report(invoke(&as_json).output().unwrap());
        assert_eq!(
            unknown["result"].get("comparison_repository"),
            Some(&Value::Null)
        );
        let view = delivered(invoke(&flags).output().unwrap());
        assert!(view.contains("Comparison repository: unknown"), "{view}");

        let requested = json!({
            "operation": operation,
            "scope": [{"bundle": AVAILABLE_BUNDLE}, {"repository": "code"}],
            "input": input,
        });
        let compound = report(with_stdin(
            invoke(&["--request", "-", "--json"]),
            &serde_json::to_vec(&requested).unwrap(),
        ));
        assert_eq!(compound["result"]["comparison_repository"], repository);
        for arguments in [&["--repository", "code"][..], &["--repository=code"][..]] {
            let by_flags = report(invoke(&as_json).args(arguments).output().unwrap());
            assert_eq!(by_flags, compound);
        }
        let view = delivered(
            invoke(&flags)
                .args(["--repository", repository])
                .output()
                .unwrap(),
        );
        assert!(
            view.contains(&format!("Comparison repository: {repository}")),
            "{view}"
        );

        for arguments in [
            &["--request", "-", "--repository", "code"][..],
            &[
                "--bundle-id",
                AVAILABLE_BUNDLE,
                "--repository=code",
                "--repository=other",
            ][..],
        ] {
            let rejected = invoke(arguments).output().unwrap();
            assert_status(&rejected, 2);
            assert!(rejected.stdout.is_empty());
            assert!(String::from_utf8_lossy(&rejected.stderr).contains("--repository"));
        }
    }

    fixture.git(&["init", "-q"]);
    let root = fixture.cwd.canonicalize().unwrap();
    let default_parallel = report(
        parallel(
            &fixture,
            &["--bundle-id", AVAILABLE_BUNDLE, "--builders", "1", "--json"],
        )
        .output()
        .unwrap(),
    );
    assert_eq!(
        default_parallel["result"]["comparison_repository"],
        root.to_str().unwrap()
    );
    let default_check = report(
        structure_command(&fixture, &["--bundle-id", AVAILABLE_BUNDLE, "--json"])
            .output()
            .unwrap(),
    );
    assert_eq!(
        default_check["result"].get("comparison_repository"),
        Some(&Value::Null)
    );
}

#[test]
fn parallel_produces_deterministic_batches_and_preserves_public_evidence() {
    let fixture = parallel_fixture();
    let mut request = parallel_request();
    let (result, text) = parallel_parity(&fixture, &request, true);
    assert_eq!(result["scope"]["complete"], true);
    assert_eq!(result["result"]["selection"]["planning_id"], "EXPORT-API");
    assert!(text.starts_with(
        "Parallel work for Increment EXPORT-API and its descendants (3 free slots)\n"
    ));
    let basis = result["result"]["basis"].as_str().unwrap();
    assert!(text.contains(basis));
    for statement in [
        "separate choices for the same free slots",
        "wave numbers establish no start precedence",
        "confirm the actual writes, where they occur and whether they overlap in time",
    ] {
        assert!(basis.contains(statement), "{basis}");
    }
    assert_eq!(
        result["result"]["batch"],
        parallel_batch(&[CONTRACT, SIBLING])
    );
    assert_eq!(
        result["result"]["alternatives"],
        json!([parallel_batch(&[MOVED, SIBLING])])
    );
    assert_eq!(candidate(&result, "EXPORT-1")["wave"], 1);
    assert_eq!(
        candidate(&result, "EXPORT-3")["parent"]["id"],
        "/increments/export/details"
    );
    let first = candidate(&result, "EXPORT-1");
    let second = candidate(&result, "EXPORT-2");
    assert_eq!(
        finding(first, "assignment")["evidence"],
        json!([OBSERVATION])
    );
    assert_eq!(
        finding(second, "assignment")["evidence"],
        json!([PREVIEW_OBSERVATION])
    );
    assert_eq!(
        finding(second, "current-writers")["evidence"],
        json!([OBSERVATION])
    );
    assert_eq!(second["primary_omission"]["kind"], "conflict");
    assert_eq!(
        second["primary_omission"]["pair_findings"][0]["other"],
        selector(CONTRACT)
    );
    assert_eq!(
        second["primary_omission"]["pair_findings"][0]["overlap"]["matches"][0]["left"],
        INVOICE_ENCODER,
    );
    assert_eq!(
        finding(candidate(&result, "EXPORT-5"), "hold")["status"],
        "blocked"
    );
    let waiting = candidate(&result, "EXPORT-6");
    assert_eq!(waiting["status"], "blocked");
    assert_eq!(
        finding(waiting, "prerequisites")["detail"]["chains"][0][0]["to"],
        selector(POST)
    );
    for marker in [
        "Confirmed: EXPORT-1, EXPORT-3",
        "Alternative: EXPORT-2, EXPORT-3",
        "wave 1 (planning context)",
        INVOICE_ENCODER,
        OBSERVATION,
        PREVIEW_OBSERVATION,
        "observed hold",
        POST,
    ] {
        assert!(text.contains(marker), "{marker} missing from {text}");
    }

    request["input"]["execution"]["candidates"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let payload = serde_json::to_vec(&request).unwrap();
    fs::write(fixture.cwd.join("parallel.json"), payload).unwrap();
    let reversed = report(fixture.interpose(
        &mut parallel(&fixture, &["--request", "parallel.json", "--json"]),
        r#"
case " $* " in
    *" search "*)
        "$CENTIMANE_TEST_NATIVE_OKF" "$@" | awk '
            /"kind":"projection"/ { projection[++count] = $0; next }
            /"kind":"operation-complete"/ { for (i=count;i>0;i--) print projection[i] }
            { print }
        '
        exit 0
        ;;
esac
"#,
    ));
    assert_eq!(reversed, result);

    request["input"]["builders"] = json!(1);
    let one = parallel_report(&fixture, &request);
    assert_eq!(one["result"]["batch"], parallel_batch(&[CONTRACT]));
    assert_eq!(
        one["result"]["alternatives"],
        json!([parallel_batch(&[MOVED])])
    );
    request["input"]["builders"] = json!(3);
    request["input"]["alternatives"] = json!(0);
    let no_alternatives = parallel_report(&fixture, &request);
    assert_eq!(no_alternatives["result"]["alternatives"], json!([]));
    request["input"]
        .as_object_mut()
        .unwrap()
        .remove("increment");
    let whole = parallel_report(&fixture, &request);
    assert_eq!(
        whole["result"]["batch"],
        parallel_batch(&[CONTRACT, SIBLING])
    );
    assert_eq!(candidate(&whole, "SETTLEMENT-1")["status"], "unknown");
    assert!(whole["result"]["selection"].is_null());
    let text = delivered(
        parallel(
            &fixture,
            &["--bundle-id", AVAILABLE_BUNDLE, "--builders", "3"],
        )
        .output()
        .unwrap(),
    );
    assert!(text.starts_with("Parallel work for the entire Planning bundle invoice.planning "));
}

#[test]
fn parallel_preserves_blockers_and_conditionals_when_observations_are_incomplete() {
    let fixture = parallel_fixture();
    let mut request = parallel_request();
    request["input"]["execution"]["active_writers_complete"] = json!(false);
    request["input"]["execution"]["active_writers"] = json!([{
        "identity": "external encoder reservation",
        "write_resources": [INVOICE_ENCODER],
        "evidence": "planning-evidence.md#outside-writer",
    }]);
    let (result, text) = parallel_parity(&fixture, &request, true);
    let encoder = candidate(&result, "EXPORT-1");
    assert_eq!(encoder["status"], "blocked");
    assert_eq!(finding(encoder, "current-writers")["status"], "unknown");
    assert_eq!(
        finding(encoder, "active-writer")["evidence"],
        json!(["planning-evidence.md#outside-writer"])
    );
    assert_eq!(candidate(&result, "EXPORT-2")["status"], "blocked");
    assert_eq!(candidate(&result, "EXPORT-3")["status"], "unknown");
    assert_eq!(result["result"]["batch"], json!([]));
    assert_eq!(
        result["result"]["conditional_batch"],
        parallel_batch(&[SIBLING])
    );
    for marker in [
        "outside-writer",
        "Conditional: EXPORT-3",
        "Confirm complete current writer",
    ] {
        assert!(text.contains(marker), "{text}");
    }

    fixture.okf(
        AVAILABLE_BUNDLE,
        &["edit", SIBLING, "--unset", "write_resources"],
    );
    let omitted = parallel_report(&fixture, &request);
    assert!(omitted["result"]["conditional_batch"].is_null());
    assert_eq!(
        finding(candidate(&omitted, "EXPORT-3"), "unassessed-write-scope")["status"],
        "unknown"
    );
    set_availability_record(&fixture, SIBLING, "write_resources", "[]");
    let readonly = parallel_report(&fixture, &request);
    assert_eq!(readonly["result"]["batch"], parallel_batch(&[SIBLING]));

    let absent = parallel_request();
    let mut recorded_only = absent.clone();
    recorded_only["input"]
        .as_object_mut()
        .unwrap()
        .remove("execution");
    let (recorded, recorded_text) = parallel_parity(&fixture, &recorded_only, false);
    assert_eq!(recorded["result"]["batch"], json!([]));
    assert_eq!(
        recorded["result"]["conditional_batch"],
        parallel_batch(&[CONTRACT, SIBLING, INVOICE_HELD])
    );
    assert!(recorded_text.contains("omitted from conditional · conflict"));
    assert_eq!(
        candidate(&recorded, "EXPORT-2")["conditional_omission"]["pair_findings"][0]["other"],
        selector(CONTRACT),
    );
    assert!(!recorded_text.contains("holds overlapping writes"));

    request["input"]["increment"] = selector(EXPORT_API);
    fs::write(
        fixture.cwd.join("parallel.json"),
        serde_json::to_vec(&request).unwrap(),
    )
    .unwrap();
    let partial = report(fixture.interpose(
        &mut parallel(&fixture, &["--request", "parallel.json", "--json"]),
        r#"
case " $* " in
    *" graph "*)
        "$CENTIMANE_TEST_NATIVE_OKF" "$@" | sed 's/"delivery":"complete"/"delivery":"partial"/g'
        exit 0
        ;;
esac
"#,
    ));
    assert_eq!(partial["scope"]["complete"], false);
    assert_eq!(partial["result"]["selection"]["status"], "resolved");
    assert_eq!(partial["result"]["batch"], parallel_batch(&[SIBLING]));
    assert_eq!(candidate(&partial, "EXPORT-1")["status"], "blocked");
    assert_eq!(
        finding(candidate(&partial, "EXPORT-1"), "active-writer")["status"],
        "blocked"
    );

    request = absent;
    request["input"]["increment"] = selector("EMPTY");
    let empty = parallel_report(&fixture, &request);
    assert_eq!(empty["scope"]["complete"], true);
    assert_eq!(empty["result"]["selection"]["status"], "resolved");
    assert_eq!(empty["result"]["candidates"], json!([]));
    request["input"]["increment"] = selector("MISSING");
    let unresolved = parallel_report(&fixture, &request);
    assert_eq!(unresolved["result"]["selection"]["status"], "not-found");
    assert_eq!(unresolved["result"]["candidates"], json!([]));

    request["input"]["increment"] = selector("EXPORT-API");
    fs::write(
        fixture.cwd.join("parallel.json"),
        serde_json::to_vec(&request).unwrap(),
    )
    .unwrap();
    let limited = report(fixture.interpose(
        &mut parallel(&fixture, &["--request", "parallel.json", "--json"]),
        r#"
case " $* " in
    *" search "*)
        "$CENTIMANE_TEST_NATIVE_OKF" "$@" | sed 's/"scan_complete":true/"scan_complete":false/g'
        exit 0
        ;;
esac
"#,
    ));
    assert_eq!(limited["scope"]["complete"], false);
    assert_eq!(limited["result"]["selection"]["status"], "unresolved");
    assert_eq!(limited["result"]["candidates"], json!([]));
}

#[test]
fn parallel_localizes_disagreeing_claims_and_distinguishes_path_classification() {
    let fixture = parallel_fixture();
    let mut request = parallel_request();
    let rows = request["input"]["execution"]["candidates"]
        .as_array_mut()
        .unwrap();
    rows.push(json!({
        "work_item": selector(CONTRACT), "hold": "held", "evidence": "planning-evidence.md#hold-disagreement"
    }));
    set_availability_record(
        &fixture,
        MOVED,
        "write_resources",
        "[./src/export/encoder.rs]",
    );
    let uncertain_pair = parallel_report(&fixture, &request);
    let first = candidate(&uncertain_pair, "EXPORT-1");
    assert_eq!(first["status"], "unknown");
    assert_eq!(
        finding(first, "hold")["evidence"],
        json!(["planning-evidence.md#hold-disagreement", OBSERVATION])
    );
    assert_eq!(candidate(&uncertain_pair, "EXPORT-2")["status"], "ready");
    assert_eq!(
        candidate(&uncertain_pair, "EXPORT-2")["conditional_omission"]["kind"],
        "unresolved-comparison"
    );

    request["input"]["resource_kinds"] = json!([
        resource_kind(INVOICE_ENCODER, "file", "planning-evidence.md#encoder-kind"),
        resource_kind(
            "./src/export/encoder.rs",
            "file",
            "planning-evidence.md#preview-kind"
        ),
    ]);
    let classified = parallel_report(&fixture, &request);
    assert_eq!(
        candidate(&classified, "EXPORT-2")["conditional_omission"]["kind"],
        "conflict"
    );
    assert_eq!(classified["result"]["conditional_alternatives"], json!([]));
    let repository = fixture.cwd.canonicalize().unwrap();
    assert_eq!(
        candidate(&classified, "EXPORT-2")["conditional_omission"]["pair_findings"][0]["overlap"]["matches"]
            [0]["repository"],
        repository.to_string_lossy().as_ref(),
    );

    request["scope"] = json!([{"repository":"."}, {"bundle":AVAILABLE_BUNDLE}]);
    let explicit = parallel_report(&fixture, &request);
    assert_eq!(explicit["result"], classified["result"]);
    assert_eq!(explicit["scope"]["examined"][1]["repository"], ".");
}

#[test]
fn parallel_rejects_invalid_requests_and_reports_execution_failures() {
    let fixture = Fixture::new();
    for args in [
        vec!["--bundle-id", AVAILABLE_BUNDLE],
        vec!["--bundle-id", AVAILABLE_BUNDLE, "--builders", "0"],
        vec!["--bundle-id", AVAILABLE_BUNDLE, "--builders", "-1"],
        vec![
            "--bundle-id",
            AVAILABLE_BUNDLE,
            "--builders",
            "1",
            "--builders",
            "1",
        ],
        vec![
            "--bundle-id",
            AVAILABLE_BUNDLE,
            "--builders",
            "2",
            "--alternatives",
            "-1",
        ],
        vec![
            "--bundle-id",
            AVAILABLE_BUNDLE,
            "--builders",
            "1",
            "--execution-file",
            "missing.json",
        ],
        vec!["--request", "missing.json", "--builders", "2"],
        vec![
            "--request",
            "missing.json",
            "--execution-file",
            "missing.json",
        ],
    ] {
        let output = parallel(&fixture, &args).output().unwrap();
        assert_status(&output, 2);
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }

    for request in [
        format!(
            r#"{{"operation":"available-work","scope":[{{"bundle":"{AVAILABLE_BUNDLE}"}}],"input":{{"builders":1}}}}"#
        ),
        format!(
            r#"{{"operation":"parallel-work","scope":[{{"bundle":"{AVAILABLE_BUNDLE}"}}],"input":{{"builders":1,"builders":2}}}}"#
        ),
        format!(
            r#"{{"operation":"parallel-work","scope":[{{"bundle":"{AVAILABLE_BUNDLE}"}}],"input":{{"builders":1,"pairs":[]}}}}"#
        ),
        format!(
            r#"{{"operation":"parallel-work","scope":[{{"bundle":"{AVAILABLE_BUNDLE}"}}],"input":{{"builders":1,"execution":null}}}}"#
        ),
        format!(
            r#"{{"operation":"parallel-work","scope":[{{"bundle":"{AVAILABLE_BUNDLE}"}}],"input":{{"builders":1,"execution":{{"active_writers":[{{"identity":"a"}},{{"identity":"a"}}]}}}}}}"#
        ),
    ] {
        let output = with_stdin(
            parallel(&fixture, &["--request", "-", "--json"]),
            request.as_bytes(),
        );
        assert_status(&output, 2);
        assert!(output.stdout.is_empty());
    }
    fs::write(
        fixture.cwd.join("execution.json"),
        r#"{"active_writers_complete":true,"active_writers_complete":false}"#,
    )
    .unwrap();
    let output = parallel(
        &fixture,
        &[
            "--bundle-id",
            AVAILABLE_BUNDLE,
            "--builders",
            "1",
            "--execution-file",
            "execution.json",
        ],
    )
    .output()
    .unwrap();
    assert_status(&output, 2);
    assert!(output.stdout.is_empty());

    let failed_okf = fixture.interpose(
        &mut parallel(
            &fixture,
            &["--bundle-id", AVAILABLE_BUNDLE, "--builders", "1", "--json"],
        ),
        "exit 37",
    );
    assert_status(&failed_okf, 1);
    assert!(failed_okf.stdout.is_empty());

    let (input, output) = UnixStream::pair().unwrap();
    drop(input);
    let output = parallel(
        &fixture,
        &["--bundle-id", AVAILABLE_BUNDLE, "--builders", "1"],
    )
    .stdout(OwnedFd::from(output))
    .output()
    .unwrap();
    assert_status(&output, 1);
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot write standard output"));
}
