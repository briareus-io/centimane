use super::{
    OutputMode, parse_add, parse_context, parse_context_request, parse_parallel, parse_prepare,
    parse_start, write_report,
};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::Path;

const INVOICE_REQUEST: &str = r#"{
    "operation": "context",
    "scope": [{"bundle": "invoice.planning"}],
    "input": {"record": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"}}
}"#;

fn args(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}

#[test]
fn flags_file_and_stdin_select_the_same_context() {
    let invocation = tempfile::tempdir().unwrap();
    let expected = json!({
        "operation": "context",
        "scope": [{"bundle": "invoice.planning"}],
        "input": {"record": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"}}
    });
    std::fs::write(invocation.path().join("request.json"), INVOICE_REQUEST).unwrap();
    let forms: &[&[&str]] = &[
        &["--bundle-id", "invoice.planning", "--record", "EXPORT-2"],
        &["--bundle-id=invoice.planning", "--record", "EXPORT-2"],
        &["--request", "request.json"],
        &["--request", "-"],
    ];
    for form in forms {
        for (option, mode) in [
            (None, OutputMode::Text),
            (Some("--json"), OutputMode::Json),
            (Some("--full"), OutputMode::FullText),
        ] {
            let mut flags = args(form);
            flags.extend(option.map(OsString::from));
            let mut stdin = INVOICE_REQUEST.as_bytes();
            let normalized = parse_context(&flags, &mut stdin, invocation.path()).unwrap();
            assert_eq!(normalized, (expected.clone(), mode), "{form:?}");
            assert_eq!(stdin.is_empty(), *form == ["--request", "-"]);
        }
        // --full is a text presentation; it is rejected with --json before any request read.
        for combined in [["--full", "--json"], ["--json", "--full"]] {
            let mut flags = args(form);
            flags.extend(combined.map(OsString::from));
            let mut stdin = INVOICE_REQUEST.as_bytes();
            let error = parse_context(&flags, &mut stdin, invocation.path()).unwrap_err();
            assert!(error.to_string().contains("--full"), "{error}");
            assert_eq!(stdin.len(), INVOICE_REQUEST.len());
        }
    }
    let prepare: &[&[&str]] = &[
        &["--bundle-id", "invoice.planning", "--record", "EXPORT-2"],
        &["--request", "-"],
    ];
    let request = r#"{"operation":"prepare-dispatch","scope":[{"bundle":"invoice.planning"}],
        "input":{"records":[{"bundle":"invoice.planning","planning_id":"EXPORT-2"}]}}"#;
    for form in prepare {
        let mut flags = args(form);
        flags.push("--full".into());
        let (_, mode) = parse_prepare(&flags, &mut request.as_bytes(), invocation.path()).unwrap();
        assert_eq!(mode, OutputMode::FullText);
        flags.push("--json".into());
        assert!(parse_prepare(&flags, &mut request.as_bytes(), invocation.path()).is_err());
    }
    assert_eq!(
        parse_context_request(INVOICE_REQUEST.as_bytes()).unwrap(),
        expected
    );
}

#[test]
fn attached_flags_and_json_preserve_leading_hyphens_in_bundle_ids() {
    let invocation = tempfile::tempdir().unwrap();
    for bundle in ["-one.part", "--one.part"] {
        let expected = json!({
            "operation": "context",
            "scope": [{"bundle": bundle}],
            "input": {"record": {"bundle": bundle, "planning_id": "EXPORT-2"}}
        });
        let json = INVOICE_REQUEST.replace("invoice.planning", bundle);
        std::fs::write(invocation.path().join("request.json"), &json).unwrap();
        let bundle_flag = format!("--bundle-id={bundle}");
        let attached = [bundle_flag.as_str(), "--record", "EXPORT-2"];
        let mut forms: Vec<&[&str]> = vec![
            &attached,
            &["--request", "request.json"],
            &["--request", "-"],
        ];
        let separate = ["--bundle-id", bundle, "--record", "EXPORT-2"];
        if !bundle.starts_with("--") {
            forms.push(&separate);
        }
        for form in forms {
            let (request, _) =
                parse_context(&args(form), &mut json.as_bytes(), invocation.path()).unwrap();
            assert_eq!(request, expected, "{form:?}");
        }
    }
}

#[test]
fn exact_paths_and_increment_form_ids_are_valid_selectors() {
    let exact_path = "/increments/export/tasks/EXPORT-2-write-csv";
    for (selector, field) in [(exact_path, "id"), ("EXPORT-API", "planning_id")] {
        let (request, _) = parse_context(
            &args(&["--record", selector, "--bundle-id", "archive.planning"]),
            &mut io::empty(),
            Path::new("."),
        )
        .unwrap();
        assert_eq!(request["scope"], json!([{"bundle":"archive.planning"}]));
        let expected = json!({"bundle": "archive.planning", (field): selector});
        assert_eq!(request["input"]["record"], expected);
        assert_eq!(
            parse_context_request(&serde_json::to_vec(&request).unwrap()).unwrap(),
            request
        );
    }
}

#[test]
fn rejects_invalid_flags_before_reading_the_request() {
    let invalid: &[&[&str]] = &[
        &["--request", "-", "--bundle-id", "invoice.planning"],
        &["--request", "-", "--bundle-id=--one.part"],
        &["--bundle-id=--one.part", "--request", "-"],
        &["--record", "EXPORT-2", "--request", "-"],
        &["--request", "-", "--request", "second.json"],
        &["--request", "-", "--json", "--json"],
        &["--request", "-", "--operation", "context"],
        &["--request", "-", "unexpected"],
        &["--request", "--json"],
        &[
            "--json=true",
            "--bundle-id",
            "invoice.planning",
            "--record",
            "EXPORT-2",
        ],
        &["--bundle-id", "invoice.planning", "--record=", "--json"],
        &["--bundle-id", "invoice.planning"],
        &["--record", "EXPORT-2"],
        &["--bundle-id=", "--record", "EXPORT-2"],
        &["--bundle-id", "--one.part", "--record", "EXPORT-2"],
        &[
            "--bundle-id=--one.part",
            "--bundle-id=--one.part",
            "--record",
            "EXPORT-2",
        ],
        &[
            "--bundle-id",
            "invoice.planning",
            "--bundle-id=--one.part",
            "--record",
            "EXPORT-2",
        ],
        &[
            "--bundle-id=--one.part",
            "--bundle-id",
            "invoice.planning",
            "--record",
            "EXPORT-2",
        ],
        &["--record", "", "--bundle-id", "invoice.planning"],
        &[
            "--bundle-id",
            "invoice.planning",
            "--bundle-id",
            "archive.planning",
        ],
        &["--record", "EXPORT-2", "--record", "EXPORT-3"],
        &["--bundle-id", "invoice.planning", "--record", "EXPORT-02"],
        &[
            "--bundle-id",
            "invoice.planning",
            "--record",
            "/increments/../export",
        ],
    ];
    struct UnreadableStdin;
    impl Read for UnreadableStdin {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            panic!("invalid invocations should not read standard input");
        }
    }
    for case in invalid {
        assert!(
            parse_context(&args(case), &mut UnreadableStdin, Path::new(".")).is_err(),
            "{case:?}"
        );
    }
}

#[test]
fn value_flags_accept_an_attached_value_uniformly() {
    let invocation = tempfile::tempdir().unwrap();
    std::fs::write(invocation.path().join("request.json"), INVOICE_REQUEST).unwrap();
    std::fs::write(invocation.path().join("progress.md"), "Started.\n").unwrap();
    let (request, json_output) = parse_context(
        &args(&["--request=request.json", "--json"]),
        &mut io::empty(),
        invocation.path(),
    )
    .unwrap();
    assert_eq!(json_output, OutputMode::Json);
    assert_eq!(request["input"]["record"]["planning_id"], "EXPORT-2");
    let (by_flags, _) = parse_context(
        &args(&["--bundle-id=invoice.planning", "--record=EXPORT-2"]),
        &mut io::empty(),
        invocation.path(),
    )
    .unwrap();
    assert_eq!(by_flags, request);

    let (start, json_output, dry_run) = parse_start(
        &args(&[
            "--bundle-id=invoice.planning",
            "--record=EXPORT-2",
            "--started-by=agent",
            "--evidence=notes/start.md",
            "--progress-file=progress.md",
            "--dry-run",
        ]),
        &mut io::empty(),
        invocation.path(),
    )
    .unwrap();
    assert!(!json_output && dry_run);
    assert_eq!(
        start["input"]["starts"][0]["record"],
        json!({"bundle": "invoice.planning", "planning_id": "EXPORT-2"})
    );
    assert_eq!(start["input"]["starts"][0]["started_by"], "agent");

    let error = parse_start(
        &args(&[
            "--bundle-id=invoice.planning",
            "--bundle-id",
            "other",
            "--dry-run",
        ]),
        &mut io::empty(),
        invocation.path(),
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("repeats --bundle-id"),
        "{error:#}"
    );
    let error = parse_start(
        &args(&["--bundle-id=", "--dry-run"]),
        &mut io::empty(),
        invocation.path(),
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("--bundle-id requires a value"),
        "{error:#}"
    );
}

#[test]
fn parallel_requires_positive_builders_and_a_recognizable_scope_entry() {
    let cwd = Path::new(".");
    for form in [["--builders", "0"], ["--builders=0", "--json"]] {
        let mut flags = vec!["--bundle-id=invoice.planning"];
        flags.extend(form);
        let error = parse_parallel(&args(&flags), &mut io::empty(), cwd).unwrap_err();
        assert!(
            error.to_string().contains("builders must be positive"),
            "{error:#}"
        );
    }
    let (request, _) = parse_parallel(
        &args(&[
            "--bundle-id=invoice.planning",
            "--builders=2",
            "--repository=code",
        ]),
        &mut io::empty(),
        cwd,
    )
    .unwrap();
    assert_eq!(request["input"]["builders"], 2);
    assert_eq!(
        request["scope"],
        json!([{"bundle": "invoice.planning"}, {"repository": "code"}])
    );

    let parallel = |builders: Value, scope: Value| {
        let request = json!({
            "operation": "parallel-work",
            "scope": scope,
            "input": {"builders": builders},
        });
        parse_parallel(
            &args(&["--request", "-"]),
            &mut serde_json::to_vec(&request).unwrap().as_slice(),
            cwd,
        )
    };
    let valid_scope = json!([{"bundle": "invoice.planning"}]);
    assert!(parallel(json!(1), valid_scope.clone()).is_ok());
    for builders in [json!(0), json!(-1)] {
        assert!(parallel(builders, valid_scope.clone()).is_err());
    }
    let error = parallel(json!(0), valid_scope).unwrap_err();
    assert!(
        format!("{error:#}").contains("builders must be positive"),
        "{error:#}"
    );
    for scope in [
        json!([{"bundle": "invoice.planning"}, {"revision": "abc"}]),
        json!([{"bundle": "invoice.planning"}, {}]),
        json!([{"bundle": "invoice.planning", "repository": "code"}]),
    ] {
        let error = parallel(json!(1), scope).unwrap_err();
        assert!(
            format!("{error:#}").contains("scope entry must be"),
            "{error:#}"
        );
    }
}

#[test]
fn add_requires_a_positive_wave() {
    let invocation = tempfile::tempdir().unwrap();
    std::fs::write(invocation.path().join("body.md"), "Body.\n").unwrap();
    let add = |wave: &str| {
        parse_add(
            &args(&[
                "--bundle-id=invoice.planning",
                "--kind=work-item",
                "--title=Write CSV",
                "--slug=write-csv",
                "--body-file=body.md",
                "--parent=EXPORT-API",
                &format!("--wave={wave}"),
                "--dry-run",
            ]),
            &mut io::empty(),
            invocation.path(),
        )
    };
    assert_eq!(add("2").unwrap().0["input"]["wave"], 2);
    for wave in ["0", "-1"] {
        let error = add(wave).unwrap_err();
        assert!(error.to_string().contains("positive wave"), "{error:#}");
    }
    assert!(
        add("two")
            .unwrap_err()
            .to_string()
            .contains("invalid --wave integer")
    );
}

#[test]
fn explicit_request_read_errors_are_reported() {
    struct BrokenStdin;
    impl Read for BrokenStdin {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("stdin failed"))
        }
    }
    let cwd = tempfile::tempdir().unwrap();
    for (source, diagnostic) in [
        ("-", "cannot read --request from standard input"),
        ("missing.json", "missing.json"),
    ] {
        let error =
            parse_context(&args(&["--request", source]), &mut BrokenStdin, cwd.path()).unwrap_err();
        assert!(error.to_string().contains(diagnostic), "{error:#}");
    }
}

#[test]
fn rejects_malformed_request_fields_and_scope() {
    let valid: Value = serde_json::from_str(INVOICE_REQUEST).unwrap();
    let cases = [
        ("/operation", json!("available-work")),
        ("/operation", json!("unknown-operation")),
        ("/scope", json!([])),
        (
            "/scope",
            json!([{"bundle": "invoice.planning"}, {"bundle": "invoice.planning"}]),
        ),
        ("/scope", json!({"bundle": "invoice.planning"})),
        (
            "/scope/0",
            json!({"bundle": "invoice.planning", "revision": "deadbeef"}),
        ),
        ("/scope/0", json!(["invoice.planning"])),
        ("/scope/0/bundle", json!("")),
        ("/input", json!([valid["input"]["record"]])),
        ("/input", json!({})),
        (
            "/input",
            json!({"record": valid["input"]["record"], "extra": false}),
        ),
        ("/input/record", json!(["invoice.planning", "EXPORT-2"])),
        ("/input/record", json!({"bundle": "invoice.planning"})),
        (
            "/input/record",
            json!({"bundle": "invoice.planning", "id": null, "planning_id": "EXPORT-2"}),
        ),
        (
            "/input/record",
            json!({"bundle": "invoice.planning", "id": "/export", "planning_id": "EXPORT-2"}),
        ),
        (
            "/input/record",
            json!({"bundle": "invoice.planning", "id": "increments/export"}),
        ),
        ("/input/record/bundle", json!("archive.planning")),
        ("/input/record/planning_id", json!(" ")),
        ("/input/record/planning_id", json!(2)),
    ];
    for (path, value) in cases {
        let mut request = valid.clone();
        *request.pointer_mut(path).unwrap() = value;
        assert!(
            parse_context_request(&serde_json::to_vec(&request).unwrap()).is_err(),
            "{request}"
        );
    }
    for malformed in [
        &b""[..],
        b"\xff",
        br#"["context", [{"bundle": "invoice.planning"}], {"record": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"}}]"#,
        br#"{"input":{"record":{"bundle":"invoice.planning","planning_id":"EXPORT-2"}},"scope":[{"bundle":"invoice.planning"}],"operation":"context","extra":null}"#,
    ] {
        assert!(parse_context_request(malformed).is_err(), "{malformed:?}");
    }
    let two_requests = format!("{INVOICE_REQUEST}\n{INVOICE_REQUEST}");
    assert!(parse_context_request(two_requests.as_bytes()).is_err());
}

#[test]
fn rejects_duplicate_json_members_even_when_values_are_identical() {
    let cases = [
        (r#""operation": "context""#, "operation"),
        (r#""bundle": "invoice.planning""#, "bundle"),
        (r#""planning_id": "EXPORT-2""#, "planning_id"),
        (
            r#""record": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"}"#,
            "record",
        ),
    ];
    for (member, key) in cases {
        let duplicate = INVOICE_REQUEST.replacen(member, &format!("{member}, {member}"), 1);
        let error = parse_context_request(duplicate.as_bytes()).unwrap_err();
        assert!(
            format!("{error:#}").contains(&format!("duplicate field `{key}`")),
            "{error:#}"
        );
    }
}

fn fixed_report() -> Value {
    json!({
        "operation": "context",
        "scope": {
            "requested": [{"bundle": "invoice.planning"}],
            "examined": [{"bundle": "invoice.planning", "working_tree": true}],
            "unavailable": [],
            "complete": false
        },
        "result": {
            "selection": {
                "selector": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"},
                "status": "unresolved",
                "reason": "WorkItem matching was incomplete."
            }
        }
    })
}

#[test]
fn delivers_one_report_in_either_format_without_reassessing_findings() {
    let report = fixed_report();
    let mut output = Vec::new();
    write_report(
        &report,
        true,
        |_| panic!("formatted JSON as text"),
        &mut output,
    )
    .unwrap();
    assert_eq!(output.last(), Some(&b'\n'));
    assert_eq!(output.iter().filter(|&&byte| byte == b'\n').count(), 1);
    assert_eq!(serde_json::from_slice::<Value>(&output).unwrap(), report);

    output.clear();
    write_report(
        &report,
        false,
        |computed| {
            assert_eq!(computed, &report);
            assert_eq!(computed["scope"]["complete"], false);
            assert_eq!(computed["result"]["selection"]["status"], "unresolved");
            Ok("EXPORT-2 unresolved. WorkItem matching was incomplete.\n".into())
        },
        &mut output,
    )
    .unwrap();
    assert_eq!(
        output,
        b"EXPORT-2 unresolved. WorkItem matching was incomplete.\n"
    );
}

#[test]
fn reports_write_flush_and_formatting_failures() {
    struct BrokenOutput {
        fail_at_flush: bool,
    }
    impl Write for BrokenOutput {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.fail_at_flush {
                Ok(bytes.len())
            } else {
                Err(io::Error::new(io::ErrorKind::BrokenPipe, "closed pipe"))
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("flush failed"))
        }
    }
    let report = fixed_report();
    for json_output in [false, true] {
        for fail_at_flush in [false, true] {
            let error = write_report(
                &report,
                json_output,
                |_| Ok("report\n".into()),
                &mut BrokenOutput { fail_at_flush },
            )
            .unwrap_err();
            assert_eq!(error.to_string(), "cannot write standard output");
            let message = if fail_at_flush {
                "flush failed"
            } else {
                "closed pipe"
            };
            assert_eq!(error.root_cause().to_string(), message);
        }
    }

    let mut output = Vec::new();
    let error =
        write_report(&report, false, |_| anyhow::bail!("bad report"), &mut output).unwrap_err();
    assert_eq!(error.root_cause().to_string(), "bad report");
    assert!(output.is_empty());
}
