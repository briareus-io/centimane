#![cfg(unix)]

use super::{GapCode, Stream, exact_gap, qualified_locator};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const INVOICE: &str = "/increments/export/tasks/EXPORT-2-write-csv";
const ARCHIVE: &str = "/increments/export/tasks/EXPORT-2-archive";
const READING: &str = r#"reading:
- concept: okf://invoice.product/contracts/csv
  heading:
  - Invoice CSV
  - Empty exports
  purpose: Identify the bytes to emit for an export with no rows.
- concept: okf://shared.formats/reference/csv
  heading:
  - CSV conventions
  - Line endings
  purpose: Match the test fixture's record terminator.
- concept: okf://invoice.product/contracts/csv
  heading:
  - Invoice CSV
  - Empty exports
  purpose: Reuse the same passage when checking empty output.
"#;

struct Fixture {
    root: tempfile::TempDir,
    cwd: PathBuf,
    native: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let cwd = root.path().join("nested/invocation");
        fs::create_dir_all(&cwd).unwrap();
        write(
            &root.path().join("okf-catalog.yaml"),
            concat!(
                "catalog_version: 2\ndefault_bundle: archive.planning\nbundles:\n",
                "  invoice.planning:\n    location:\n      type: directory\n      path: invoice\n",
                "  archive.planning:\n    location:\n      type: directory\n      path: archive\n",
                "  invoice.product:\n    location:\n      type: directory\n      path: product\n",
                "  shared.formats:\n    location:\n      type: directory\n      path: shared\n",
                "  unused.product:\n    location:\n      type: directory\n      path: unused\n",
            ),
        );
        for path in ["invoice", "archive"] {
            write(
                &root.path().join(path).join("ontology.yaml"),
                include_str!(
                    "../../../package/harness-src/resources/distribution/planning-ontology.yaml"
                ),
            );
            write(
                &root.path().join(path).join("increments/export.md"),
                "---\ntype: Increment\ntitle: Export\nplanning_id: EXPORT\nstate: Planned\n---\n# Export\n",
            );
        }
        let okf = Command::new("/bin/sh")
            .args(["-c", "command -v okf"])
            .output()
            .unwrap();
        assert_eq!(okf.status.code(), Some(0), "native OKF must be installed");
        let native = Path::new(String::from_utf8(okf.stdout).unwrap().trim())
            .canonicalize()
            .unwrap();
        let fixture = Self { root, cwd, native };
        fixture.work("invoice", INVOICE, "EXPORT-2", "Planned", &format!(
            "write_resources: []\nspecifications:\n- okf://invoice.product/contracts/csv\ndepends_on:\n- /increments/export/tasks/EXPORT-1-ready\n- /increments/export/tasks/EXPORT-3-cancelled\n- /increments/export/tasks/EXPORT-4-pending\n- /increments/export/tasks/EXPORT-5-missing\n{READING}"
        ), "Use write_invoice_csv in src/export/csv.rs.");
        fixture.work(
            "invoice",
            "/increments/export/tasks/EXPORT-1-ready",
            "EXPORT-1",
            "Done",
            "",
            "Outcome delivered.",
        );
        fixture.work(
            "invoice",
            "/increments/export/tasks/EXPORT-3-cancelled",
            "EXPORT-3",
            "Cancelled",
            "",
            "Outcome cancelled.",
        );
        fixture.work(
            "invoice",
            "/increments/export/tasks/EXPORT-4-pending",
            "EXPORT-4",
            "Active",
            "",
            "Outcome pending.",
        );
        fixture.work("archive", ARCHIVE, "EXPORT-2", "Active",
            "reading:\n- concept: okf://shared.formats/reference/csv\n  purpose: Archive the whole convention.\n",
            "Archive invoices in archive.csv.");
        write(
            &fixture.root.path().join("product/contracts/csv.md"),
            "---\ntype: Specification\n---\n# Invoice CSV\n\n## Empty exports\n\nEmit the header row even when there are no invoices.\n\n## Other\n\n### Empty exports\n\nUnrelated duplicate heading.\n",
        );
        write(
            &fixture.root.path().join("shared/reference/csv.md"),
            "---\ntype: Specification\n---\n# CSV conventions\n\n## Line endings\n\nWrite CRLF after every record.\n",
        );
        fixture
    }

    fn work(&self, plan: &str, path: &str, id: &str, state: &str, fields: &str, body: &str) {
        write(
            &self.record(plan, path),
            &format!(
                "---\ntype: WorkItem\ntitle: Export assignment\nplanning_id: {id}\nstate: {state}\nparent: /increments/export\n{fields}---\n# Export assignment\n\n{body}\n"
            ),
        );
    }

    fn record(&self, bundle: &str, id: &str) -> PathBuf {
        self.root
            .path()
            .join(bundle)
            .join(format!("{}.md", id.trim_start_matches('/')))
    }

    fn run(&self, selector: Value) -> Value {
        let mut command = self.command(selector);
        parse(command.output().unwrap())
    }

    fn command(&self, selector: Value) -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "plan_read::tests::execute_isolated_reader",
                "--nocapture",
            ])
            .current_dir(&self.cwd)
            .env("CENTIMANE_READER_TEST_SELECTOR", selector.to_string())
            .env("OKF_CACHE_DIR", self.root.path().join("cache"))
            .env_remove("OKF_BUNDLE")
            .env_remove("OKF_CATALOG_OVERRIDES")
            .env_remove("OKF_SETTINGS_OVERRIDES");
        command
    }

    fn interpose(&self, selector: Value, body: &str) -> Value {
        let bin = self.root.path().join("bin");
        let wrapper = bin.join("okf");
        write(
            &wrapper,
            &format!("#!/bin/sh\nset -eu\n{body}\nexec \"$CENTIMANE_READER_NATIVE_OKF\" \"$@\"\n"),
        );
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
        let path = std::env::var_os("PATH").unwrap();
        let path =
            std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&path))).unwrap();
        let output = self
            .command(selector)
            .env("PATH", path)
            .env("CENTIMANE_READER_NATIVE_OKF", &self.native)
            .env("CENTIMANE_READER_FIXTURE", self.root.path())
            .output()
            .unwrap();
        parse(output)
    }
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn parse(output: Output) -> Value {
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = stdout
        .lines()
        .find_map(|line| line.strip_prefix("CENTIMANE_READER_RESULT="))
        .expect("the isolated reader emitted its result");
    serde_json::from_str(value).unwrap()
}

fn planning_id(bundle: &str) -> Value {
    json!({"bundle": bundle, "planning_id": "EXPORT-2"})
}

#[test]
fn execute_isolated_reader() {
    let Ok(selector) = std::env::var("CENTIMANE_READER_TEST_SELECTOR") else {
        return;
    };
    let selector = serde_json::from_str(&selector).unwrap();
    match super::read_context(&std::env::current_dir().unwrap(), &selector) {
        Ok(output) => println!("CENTIMANE_READER_RESULT={output}"),
        Err(error) => println!("CENTIMANE_READER_ERROR={error:#}"),
    }
}

#[test]
fn native_reader_resolves_each_consumer_and_preserves_section_content() {
    let fixture = Fixture::new();
    let invoice = fixture.interpose(
        planning_id("invoice.planning"),
        r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*) printf 'read\n' >> "$CENTIMANE_READER_FIXTURE/section-reads" ;;
esac
"#,
    );
    assert_eq!(
        invoice["selection"]["record"],
        json!({"bundle": "invoice.planning", "id": INVOICE})
    );
    assert!(
        invoice["brief"]["body"]
            .as_str()
            .unwrap()
            .contains("src/export/csv.rs")
    );
    assert_eq!(
        invoice["brief"]["specifications"],
        json!([{"bundle":"invoice.product","id":"/contracts/csv"}])
    );
    assert_eq!(invoice["brief"]["write_resources"], json!([]));
    let prerequisites = invoice["brief"]["prerequisites"].as_array().unwrap();
    assert_eq!(
        prerequisites
            .iter()
            .map(|row| row["disposition"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["met", "unknown", "unmet", "unknown"]
    );
    assert_eq!(prerequisites[0]["planning_id"], "EXPORT-1");
    assert_eq!(
        prerequisites[3]["record"]["id"],
        "/increments/export/tasks/EXPORT-5-missing"
    );
    assert_eq!(invoice["scope"]["complete"], false);
    assert_eq!(invoice["scope"]["unavailable"], json!([]));
    assert_eq!(
        invoice["scope"]["requested"],
        json!([
            {"bundle":"invoice.planning"}, {"bundle":"invoice.product"}, {"bundle":"shared.formats"}
        ])
    );
    let passage = &invoice["reading"][0]["passage"];
    assert_eq!(
        passage,
        &json!({
            "status":"delivered",
            "source":{"bundle":"invoice.product","id":"/contracts/csv","working_tree":true},
            "text":"## Empty exports\n\nEmit the header row even when there are no invoices.\n\n"
        })
    );
    assert_eq!(invoice["reading"][2]["passage"], *passage);
    assert_ne!(
        invoice["reading"][0]["declared"]["purpose"],
        invoice["reading"][2]["declared"]["purpose"]
    );
    assert_eq!(
        fs::read_to_string(fixture.root.path().join("section-reads")).unwrap(),
        "read\n"
    );

    let archive = fixture.run(planning_id("archive.planning"));
    assert_eq!(
        archive["selection"]["record"],
        json!({"bundle": "archive.planning", "id": ARCHIVE})
    );
    assert!(
        archive["brief"]["body"]
            .as_str()
            .unwrap()
            .contains("archive.csv")
    );
    assert_eq!(archive["scope"]["complete"], true);
    assert_eq!(
        archive["reading"][0]["passage"]["text"],
        "# CSV conventions\n\n## Line endings\n\nWrite CRLF after every record.\n"
    );
    assert!(archive["brief"].get("write_resources").is_none());
}

#[test]
fn native_identity_uses_current_paths_and_detects_collisions_across_types() {
    let fixture = Fixture::new();
    let moved = "/moved items/EXPORT-2-moved";
    let original_path = fixture.record("invoice", INVOICE);
    let moved_path = fixture.record("invoice", moved);
    let original = fs::read(&original_path).unwrap();
    fs::create_dir_all(moved_path.parent().unwrap()).unwrap();
    fs::rename(&original_path, &moved_path).unwrap();

    let by_id = fixture.run(planning_id("invoice.planning"));
    assert_eq!(by_id["selection"]["record"]["id"], moved);
    let exact = fixture.run(json!({"bundle":"invoice.planning","id":moved}));
    assert_eq!(exact["brief"], by_id["brief"]);
    let old = fixture.run(json!({"bundle":"invoice.planning","id":INVOICE}));
    assert_eq!(old["selection"]["status"], "not-found");
    assert_eq!(old["scope"]["complete"], true);
    assert!(old.get("brief").is_none());
    assert_eq!(fs::read(&moved_path).unwrap(), original);

    write(
        &fixture.record("invoice", "/increments/duplicate"),
        "---\ntype: Increment\ntitle: Collision\nplanning_id: EXPORT-2\nstate: Planned\n---\n# Collision\n",
    );
    let duplicate = fixture.run(planning_id("invoice.planning"));
    assert_eq!(duplicate["selection"]["status"], "ambiguous");
    assert_eq!(
        duplicate["selection"]["matches"].as_array().unwrap().len(),
        2
    );
    assert!(duplicate.get("brief").is_none());
}

#[test]
fn incomplete_search_cannot_resolve_a_single_match() {
    let fixture = Fixture::new();
    let partial_search = r#"
case " $* " in
    *" search "*)
        "$CENTIMANE_READER_NATIVE_OKF" "$@" | /usr/bin/sed \
            -e 's/"scan_complete":true/"scan_complete":false/' \
            -e 's/"partial":false/"partial":true/' \
            -e 's/"matching":"complete"/"matching":"partial"/'
        exit 0
        ;;
esac
"#;
    let output = fixture.interpose(planning_id("invoice.planning"), partial_search);
    assert_eq!(output["selection"]["status"], "unresolved");
    assert_eq!(
        output["selection"]["matches"],
        json!([{"bundle":"invoice.planning", "id":INVOICE}])
    );
    assert_eq!(output["scope"]["complete"], false);
    assert!(output.get("brief").is_none());

    write(
        &fixture.record("invoice", "/increments/duplicate"),
        "---\ntype: Increment\ntitle: Collision\nplanning_id: EXPORT-2\nstate: Planned\n---\n# Collision\n",
    );
    let output = fixture.interpose(planning_id("invoice.planning"), partial_search);
    assert_eq!(output["selection"]["status"], "ambiguous");
    assert_eq!(output["selection"]["matches"].as_array().unwrap().len(), 2);
    assert_eq!(output["scope"]["complete"], false);
}

#[test]
fn changed_planning_baseline_withholds_the_brief_even_when_native_reads_succeed() {
    let fixture = Fixture::new();
    let output = fixture.interpose(planning_id("invoice.planning"), r#"
case " $* " in
    *" search "*)
        "$CENTIMANE_READER_NATIVE_OKF" "$@"
        printf '\nModified after the native search.\n' >> "$CENTIMANE_READER_FIXTURE/invoice/increments/export/tasks/EXPORT-2-write-csv.md"
        exit 0
        ;;
esac
"#);
    assert_eq!(output["selection"]["status"], "unresolved");
    assert!(
        output["selection"]["reason"]
            .as_str()
            .unwrap()
            .contains("baseline changed")
    );
    assert_eq!(output["scope"]["complete"], false);
    assert_eq!(
        output["scope"]["requested"],
        json!([{"bundle":"invoice.planning"}])
    );
    assert!(output.get("brief").is_none());
    assert!(output.get("reading").is_none());
}

#[test]
fn changed_knowledge_baseline_withholds_affected_passages_and_keeps_independent_content() {
    let fixture = Fixture::new();
    let output = fixture.interpose(planning_id("invoice.planning"), r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        "$CENTIMANE_READER_NATIVE_OKF" "$@"
        printf '\nModified after the native section read.\n' >> "$CENTIMANE_READER_FIXTURE/product/contracts/csv.md"
        exit 0
        ;;
esac
"#);
    assert_eq!(output["selection"]["status"], "resolved");
    assert_eq!(output["reading"][0]["passage"]["code"], "incoherent-source");
    assert_eq!(output["reading"][2]["passage"]["code"], "incoherent-source");
    assert!(output["reading"][0]["passage"].get("text").is_none());
    assert_eq!(output["reading"][1]["passage"]["status"], "delivered");
    assert_eq!(output["scope"]["complete"], false);
    assert_eq!(
        output["scope"]["unavailable"][0]["bundle"],
        "invoice.product"
    );
}

#[test]
fn successful_native_status_cannot_hide_an_unexpected_identity_or_incomplete_section() {
    for rewrite in [
        "s|\"id\":\"/contracts/csv\"|\"id\":\"/contracts/other\"|",
        "s/\"delivery\":\"complete\"/\"delivery\":\"partial\"/",
        "s/\"stream_version\":2/\"stream_version\":1/",
    ] {
        let fixture = Fixture::new();
        let output = fixture.interpose(
            planning_id("invoice.planning"),
            &format!(
                r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        "$CENTIMANE_READER_NATIVE_OKF" "$@" | /usr/bin/sed '{rewrite}'
        exit 0
        ;;
esac
"#
            ),
        );
        assert_eq!(
            output["reading"][0]["passage"]["code"], "incomplete-content",
            "{rewrite}: {}",
            output["reading"][0]
        );
        assert!(output["reading"][0]["passage"].get("text").is_none());
        assert_eq!(output["reading"][1]["passage"]["status"], "delivered");
    }
}

#[test]
fn exact_read_requires_terminal_even_when_native_exit_succeeds() {
    let fixture = Fixture::new();
    let output = fixture.interpose(
        planning_id("invoice.planning"),
        r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        "$CENTIMANE_READER_NATIVE_OKF" "$@" | /usr/bin/sed '$d'
        exit 0
        ;;
esac
"#,
    );
    assert_eq!(
        output["reading"][0]["passage"]["code"],
        "incomplete-content"
    );
    assert_eq!(output["reading"][1]["passage"]["status"], "delivered");
    assert_eq!(output["scope"]["complete"], false);
}

#[test]
fn exact_read_rejects_complete_result_from_an_alternate_registered_root() {
    let fixture = Fixture::new();
    let catalog = fixture.root.path().join("okf-catalog.yaml");
    let alternate = fs::read_to_string(catalog)
        .unwrap()
        .replace("path: product\n", "path: wrong-product\n");
    write(&fixture.root.path().join("wrong-catalog.yaml"), &alternate);
    write(
        &fixture.root.path().join("wrong-product/contracts/csv.md"),
        "---\ntype: Specification\n---\n# Invoice CSV\n\n## Empty exports\n\nWrong root.\n",
    );
    let output = fixture.interpose(
        planning_id("invoice.planning"),
        r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        # Replace only the subprocess result. The caller's before and after guards
        # still see its original catalog and selected root.
        exec "$CENTIMANE_READER_NATIVE_OKF" --catalog "$CENTIMANE_READER_FIXTURE/wrong-catalog.yaml" \
            --bundle-id invoice.product --guidance summary read --from - --json
        ;;
esac
"#,
    );
    let affected = &output["reading"][0]["passage"];
    assert_eq!(affected["code"], "incomplete-content");
    // The reason identifies the affected source; its wording is not part of the contract.
    assert!(
        affected["reason"]
            .as_str()
            .unwrap()
            .contains("invoice.product"),
        "{affected}"
    );
    assert_eq!(output["reading"][1]["passage"]["status"], "delivered");
}

#[test]
fn exact_read_subdivides_only_attributable_request_level_limits() {
    for scoped in [false, true] {
        let fixture = Fixture::new();
        let item = fixture.record("invoice", INVOICE);
        let text = fs::read_to_string(&item).unwrap();
        write(
            &item,
            &text.replace(
                "\n---\n# Export assignment",
                "\n- concept: okf://invoice.product/contracts/csv\n  purpose: Read the entire CSV contract.\n---\n# Export assignment",
            ),
        );
        let native = Command::new(&fixture.native)
            .current_dir(&fixture.cwd)
            .args([
                "--bundle-id", "invoice.product", "read", "--from",
                r#"{"request_version":1,"reads":[{"key":"reading-0","id":"/contracts/csv","body":true,"required":true,"purpose":"Read the entire CSV contract."}]}"#,
                "--passage-bytes", "1", "--json",
            ])
            .output()
            .unwrap();
        assert_eq!(native.status.code(), Some(1));
        let mut frames: Vec<Value> = String::from_utf8(native.stdout)
            .unwrap()
            .lines()
            .map(|row| serde_json::from_str(row).unwrap())
            .collect();
        let result = frames
            .iter_mut()
            .find(|row| row["kind"] == "query-result")
            .unwrap();
        result["result"]["request_outcomes"] = json!([]);
        result["result"]["requirements"] = json!([]);
        result["result"]["diagnostics"][0]["affected"] = if scoped {
            json!(["invoice.product"])
        } else {
            result["result"]["diagnostics"][0]["message"] =
                json!("encoded_result_bytes limit reached");
            json!([])
        };
        write(
            &fixture.root.path().join("initial-response"),
            &frames
                .iter()
                .map(|row| format!("{row}\n"))
                .collect::<String>(),
        );
        let output = fixture.interpose(
            planning_id("invoice.planning"),
            r#"
case " $* " in
    *" --bundle-id invoice.product "*" read --from - "*)
        printf 'read\n' >> "$CENTIMANE_READER_FIXTURE/requests"
        if [ ! -e "$CENTIMANE_READER_FIXTURE/injected" ]; then
            : > "$CENTIMANE_READER_FIXTURE/injected"
            /bin/cat "$CENTIMANE_READER_FIXTURE/initial-response"
            exit 1
        fi
        ;;
esac
"#,
        );
        assert_eq!(output["reading"][1]["passage"]["status"], "delivered");
        for index in [0, 2, 3] {
            let row = &output["reading"][index]["passage"];
            assert_eq!(
                row["status"],
                if scoped { "delivered" } else { "unavailable" }
            );
            if !scoped {
                // The native limit diagnostic is kept; surrounding framing may vary.
                assert!(
                    row["reason"]
                        .as_str()
                        .unwrap()
                        .contains("encoded_result_bytes limit reached"),
                    "{row}"
                );
            }
        }
        assert_eq!(
            fs::read_to_string(fixture.root.path().join("requests"))
                .unwrap()
                .lines()
                .count(),
            if scoped { 3 } else { 1 },
        );
    }
}

#[test]
fn native_exact_ambiguity_preserves_legacy_finding_code() {
    let fixture = Fixture::new();
    let path = fixture.root.path().join("product/contracts/csv.md");
    let text = fs::read_to_string(&path).unwrap();
    write(
        &path,
        &format!("{text}\n## Empty exports\n\nAnother exact match.\n"),
    );
    let output = fixture.run(planning_id("invoice.planning"));
    let ambiguity = &output["reading"][0]["passage"];
    assert_eq!(ambiguity["code"], "incomplete-content");
    assert!(ambiguity["reason"].as_str().unwrap().contains("ambiguous"));
    assert_eq!(output["reading"][1]["passage"]["status"], "delivered");
}

#[test]
fn malformed_stored_mapping_keeps_original_value_and_acquires_no_passage() {
    let fixture = Fixture::new();
    fixture.work(
        "archive",
        ARCHIVE,
        "EXPORT-2",
        "Active",
        "reading:\n  concept: okf://shared.formats/reference/csv\n  purpose: A mapping outside a list.\n",
        "Archive invoices in archive.csv.",
    );
    let output = fixture.interpose(
        planning_id("archive.planning"),
        r#"
case " $* " in
    *" --bundle-id shared.formats "*" read --from - "*) printf 'read\n' >> "$CENTIMANE_READER_FIXTURE/section-reads" ;;
esac
"#,
    );
    assert_eq!(output["selection"]["status"], "resolved");
    assert_eq!(output["scope"]["complete"], false);
    assert_eq!(
        output["reading"],
        json!([{
            "declared": {
                "concept": "okf://shared.formats/reference/csv",
                "purpose": "A mapping outside a list."
            },
            "malformed": true
        }])
    );
    assert!(!fixture.root.path().join("section-reads").exists());
}

#[test]
fn scoped_incompatible_or_unknown_plan_is_unavailable() {
    let fixture = Fixture::new();
    write(
        &fixture.root.path().join("invoice/ontology.yaml"),
        "okf_ontology: '0.1'\nconcepts:\n  WorkItem: {}\n",
    );
    for (bundle, reason) in [
        ("invoice.planning", "does not declare Increment"),
        ("unknown.planning", "unknown bundle ID"),
    ] {
        let output = fixture.run(planning_id(bundle));
        assert_eq!(output["selection"]["status"], "unresolved", "{output}");
        assert_eq!(output["scope"]["unavailable"][0]["bundle"], bundle);
        assert!(
            output["scope"]["unavailable"][0]["reason"]
                .as_str()
                .unwrap()
                .contains(reason),
            "{output}"
        );
        assert_eq!(output["scope"]["examined"], json!([]));
        assert_eq!(output["scope"]["complete"], false);
        assert!(output.get("brief").is_none());
    }
}

#[test]
fn initial_spawn_or_protocol_failure_is_an_execution_error() {
    let fixture = Fixture::new();
    let bin = fixture.root.path().join("restricted-bin");
    let okf = bin.join("okf");
    write(&okf, "#!/bin/sh\nprintf 'invalid native protocol\\n'\n");
    for (permissions, reason) in [(0o644, "Permission denied"), (0o755, "invalid NDJSON")] {
        fs::set_permissions(&okf, fs::Permissions::from_mode(permissions)).unwrap();
        let output = fixture
            .command(planning_id("invoice.planning"))
            .env("PATH", &bin)
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout
                .lines()
                .filter_map(|line| line.strip_prefix("CENTIMANE_READER_ERROR="))
                .any(|error| error.contains(reason)),
            "{stdout}"
        );
        assert!(!stdout.contains("CENTIMANE_READER_RESULT="), "{stdout}");
    }
}

#[test]
fn native_accepts_leading_hyphen_bundle_ids_in_both_source_positions() {
    let fixture = Fixture::new();
    let catalog = fixture.root.path().join("okf-catalog.yaml");
    let declaration = fs::read_to_string(&catalog)
        .unwrap()
        .replace("archive.planning", "--hyphen.planning")
        .replace("shared.formats", "-hyphen.product");
    write(&catalog, &declaration);
    fixture.work(
        "archive",
        ARCHIVE,
        "EXPORT-2",
        "Active",
        "reading:\n- concept: okf://-hyphen.product/reference/csv\n  purpose: Select a native hyphen-prefixed registration.\n",
        "Archive invoices in archive.csv.",
    );
    let output = fixture.run(planning_id("--hyphen.planning"));
    assert_eq!(
        output["selection"]["record"]["bundle"], "--hyphen.planning",
        "{output}"
    );
    assert_eq!(
        output["reading"][0]["passage"]["source"]["bundle"],
        "-hyphen.product"
    );
    assert_eq!(output["scope"]["complete"], true);
}

#[test]
fn stale_native_selection_withholds_planning_data_after_catalog_retarget() {
    let fixture = Fixture::new();
    fs::create_dir_all(fixture.root.path().join("replacement")).unwrap();
    let output = fixture.interpose(planning_id("invoice.planning"), r#"
case " $* " in
    *" search "*)
        "$CENTIMANE_READER_NATIVE_OKF" "$@"
        /usr/bin/sed 's/path: invoice$/path: replacement/' "$CENTIMANE_READER_FIXTURE/okf-catalog.yaml" > "$CENTIMANE_READER_FIXTURE/catalog-replacement.yaml"
        /bin/mv "$CENTIMANE_READER_FIXTURE/catalog-replacement.yaml" "$CENTIMANE_READER_FIXTURE/okf-catalog.yaml"
        exit 0
        ;;
esac
"#);
    assert_eq!(output["selection"]["status"], "unresolved", "{output}");
    assert!(
        output["selection"]["reason"]
            .as_str()
            .unwrap()
            .contains("selection"),
        "{output}"
    );
    assert_eq!(output["scope"]["complete"], false);
    assert_eq!(
        output["scope"]["unavailable"][0]["bundle"],
        "invoice.planning"
    );
    assert!(output.get("brief").is_none());
    assert!(output.get("reading").is_none());
}

#[test]
fn unavailable_reading_does_not_fall_back_to_another_concept_or_bundle() {
    let fixture = Fixture::new();
    fixture.work(
        "archive", ARCHIVE, "EXPORT-2", "Active",
        concat!(
            "reading:\n",
            "- concept: okf://invoice.product/contracts/csv\n  heading: [Invoice CSV, Missing]\n  purpose: Pick only a declared heading.\n",
            "- concept: okf://invoice.product/contracts/moved\n  purpose: Pick only a declared concept.\n",
            "- concept: okf://absent.product/reference/csv\n  purpose: Pick only a registered source.\n",
            "- concept: okf://shared.formats/reference/csv\n  purpose: Keep independent content.\n",
        ),
        "Archive invoices in archive.csv.",
    );
    let output = fixture.run(planning_id("archive.planning"));
    assert_eq!(output["selection"]["status"], "resolved", "{output}");
    assert_eq!(output["scope"]["complete"], false);
    let readings = output["reading"].as_array().unwrap();
    for (entry, code) in readings.iter().zip([
        "heading-unavailable",
        "concept-unavailable",
        "bundle-unavailable",
    ]) {
        assert_eq!(entry["passage"]["code"], code, "{entry}");
        assert!(entry["passage"].get("text").is_none());
    }
    assert_eq!(readings[3]["passage"]["status"], "delivered");
    assert_eq!(
        output["scope"]["unavailable"][0]["bundle"],
        "absent.product"
    );
}

#[test]
fn empty_and_missing_reading_declarations_stay_distinct() {
    let fixture = Fixture::new();
    fixture.work(
        "archive",
        ARCHIVE,
        "EXPORT-2",
        "Active",
        "",
        "No readings were declared.",
    );
    let undeclared = fixture.run(planning_id("archive.planning"));
    assert!(undeclared.get("reading").is_none());
    assert_eq!(undeclared["scope"]["complete"], true);

    fixture.work(
        "archive",
        ARCHIVE,
        "EXPORT-2",
        "Active",
        "reading: []\n",
        "The reading list is empty.",
    );
    let empty = fixture.run(planning_id("archive.planning"));
    assert_eq!(empty["reading"], json!([]));
    assert_eq!(empty["scope"]["complete"], true);
}

#[test]
fn exact_planning_paths_preserve_query_and_fragment_characters() {
    let fixture = Fixture::new();
    let mut current = fixture.record("archive", ARCHIVE);
    for moved_id in [
        "/moved#items/EXPORT-2-archive",
        "/moved?items/EXPORT-2-archive",
    ] {
        let moved = fixture.record("archive", moved_id);
        fs::create_dir_all(moved.parent().unwrap()).unwrap();
        fs::rename(&current, &moved).unwrap();
        current = moved;

        let exact = fixture.run(json!({"bundle": "archive.planning", "id": moved_id}));
        let by_id = fixture.run(planning_id("archive.planning"));
        assert_eq!(exact["selection"]["status"], "resolved", "{exact}");
        assert_eq!(exact["selection"]["record"]["id"], moved_id);
        assert_eq!(by_id["selection"]["record"], exact["selection"]["record"]);
        assert_eq!(by_id["brief"], exact["brief"]);
        assert_eq!(exact["scope"]["complete"], true);
    }
}

#[test]
fn qualified_reading_locators_still_reject_query_and_fragment_characters() {
    let fixture = Fixture::new();
    fixture.work(
        "archive", ARCHIVE, "EXPORT-2", "Active",
        concat!(
            "reading:\n",
            "- concept: okf://shared.formats/reference/csv#heading\n  purpose: Fragments are not concept locators.\n",
            "- concept: okf://shared.formats/reference/csv?query\n  purpose: Query strings are not concept locators.\n",
        ),
        "Archive invoices in archive.csv.",
    );
    let output = fixture.run(planning_id("archive.planning"));
    assert_eq!(output["selection"]["status"], "resolved", "{output}");
    assert_eq!(output["scope"]["complete"], false);
    assert_eq!(
        output["scope"]["requested"],
        json!([{"bundle": "archive.planning"}])
    );
    for reading in output["reading"].as_array().unwrap() {
        assert_eq!(reading["malformed"], true);
        assert!(reading.get("passage").is_none());
    }
}

#[test]
fn exact_gap_reports_the_most_specific_code_in_any_diagnostic_order() {
    let missing = json!({"code": "missing-document", "message": "absent", "affected": []});
    let other = json!({"code": "parse-error", "message": "unreadable", "affected": []});
    let section = json!({"code": "missing-section", "message": "no heading", "affected": []});
    let diagnostics = BTreeMap::from([("d1", &missing), ("d2", &other), ("d3", &section)]);
    for (order, expected) in [
        (json!(["d1", "d2"]), GapCode::ConceptUnavailable),
        (json!(["d2", "d1"]), GapCode::ConceptUnavailable),
        (json!(["d1", "d3"]), GapCode::ConceptUnavailable),
        (json!(["d3", "d2"]), GapCode::HeadingUnavailable),
        (json!(["d2"]), GapCode::IncompleteContent),
    ] {
        let outcome = json!({"status": "missing", "diagnostic_ids": order});
        let gap = exact_gap(&outcome, &diagnostics, "r0").unwrap();
        let Err(gap) = gap.passage else {
            panic!("expected a gap for {order}");
        };
        assert_eq!(gap.code, expected, "{order}");
    }
}

fn graph_record(
    graph: &mut super::PlanningGraph,
    id: &str,
    kind: super::RecordType,
    parent: Option<&str>,
) -> super::ConceptIdentity {
    let identity = super::ConceptIdentity::new("plan.main", id);
    let planning_id = id.trim_start_matches('/').to_uppercase();
    graph
        .issued
        .insert(planning_id.clone(), vec![identity.clone()]);
    graph.records.insert(
        identity.clone(),
        super::PlanningRecord {
            kind,
            planning_id: Some(planning_id),
            state: Some(super::State::Planned),
            wave: None,
            write_resources: None,
            parent: parent.map(|parent| super::ConceptIdentity::new("plan.main", parent)),
            declares_parent: parent.is_some(),
            dependencies: Vec::new(),
            invalid_dependency: false,
            brief: None,
        },
    );
    if let Some(parent) = parent {
        let edge = super::PlanningEdge {
            from: identity.clone(),
            kind: super::EdgeKind::PartOf,
            to: super::ConceptIdentity::new("plan.main", parent),
        };
        graph.edges.insert(edge, None);
    }
    identity
}

fn ancestry_ids(ancestry: &super::Ancestry<'_>) -> Vec<String> {
    ancestry
        .chain
        .iter()
        .map(|record| record.id.clone())
        .collect()
}

#[test]
fn ancestry_follows_established_owners_and_names_the_stopping_issue() {
    use super::{AncestryIssue, RecordType};

    let mut graph = super::PlanningGraph::default();
    let item = graph_record(&mut graph, "/w", RecordType::WorkItem, Some("/a"));
    graph_record(&mut graph, "/a", RecordType::Increment, Some("/b"));
    graph_record(&mut graph, "/b", RecordType::Increment, None);
    let ancestry = graph.ancestry(&item);
    assert_eq!(ancestry_ids(&ancestry), ["/w", "/a", "/b"]);
    assert!(ancestry.issue.is_none());

    let gap = graph
        .edges
        .keys()
        .find(|edge| edge.from.id == "/a")
        .cloned();
    graph
        .edges
        .insert(gap.unwrap(), Some("unresolved".to_owned()));
    let ancestry = graph.ancestry(&item);
    assert_eq!(ancestry_ids(&ancestry), ["/w", "/a"]);
    assert!(
        matches!(&ancestry.issue, Some(AncestryIssue::Unestablished(edge)) if edge.to.id == "/b")
    );

    let mut graph = super::PlanningGraph::default();
    let item = graph_record(&mut graph, "/w", RecordType::WorkItem, Some("/a"));
    graph_record(&mut graph, "/a", RecordType::Increment, Some("/b"));
    graph_record(&mut graph, "/b", RecordType::Increment, Some("/a"));
    let ancestry = graph.ancestry(&item);
    assert_eq!(ancestry_ids(&ancestry), ["/w", "/a", "/b"]);
    assert!(matches!(&ancestry.issue, Some(AncestryIssue::Cycle(edge))
        if edge.from.id == "/b" && edge.to.id == "/a"));

    let orphan = graph_record(&mut graph, "/orphan", RecordType::WorkItem, None);
    let ancestry = graph.ancestry(&orphan);
    assert_eq!(ancestry.last(), &orphan);
    assert!(matches!(ancestry.issue, Some(AncestryIssue::Undeclared)));
}

#[test]
fn field_findings_match_the_record_bundle_as_well_as_its_path() {
    let mut graph = super::PlanningGraph::default();
    let record = graph_record(&mut graph, "/w", super::RecordType::WorkItem, Some("/a"));
    graph.findings.push(json!({
        "code": "invalid-planning-field", "field": "parent",
        "record": {"bundle": "other.plan", "id": "/w"},
    }));
    assert!(!graph.field_invalid(&record, "parent"));
    graph.findings.push(json!({
        "code": "invalid-planning-field", "field": "parent", "record": record,
    }));
    assert!(graph.field_invalid(&record, "parent"));
    assert!(!graph.field_invalid(&record, "state"));
}

#[test]
fn selections_serialize_as_report_selection_objects() {
    use super::RecordType;

    let mut graph = super::PlanningGraph {
        population_complete: true,
        ..Default::default()
    };
    let record = graph_record(&mut graph, "/w", RecordType::WorkItem, None);
    let selector = json!({"bundle": "plan.main", "planning_id": "W"});
    let selection = graph.resolve(&selector, &[RecordType::WorkItem]);
    assert_eq!(selection.record(), Some(&record));
    assert_eq!(
        json!(selection),
        json!({"selector": selector, "status": "resolved", "record": record, "planning_id": "W"})
    );

    let selection = graph.resolve(&selector, &[RecordType::Increment]);
    assert_eq!(selection.record(), None);
    assert_eq!(
        json!(selection),
        json!({
            "selector": selector, "status": "wrong-type", "matches": [record],
            "reason": "The selected concept is not of the required Planning type.",
        })
    );

    let missing = json!({"bundle": "plan.main", "planning_id": "X"});
    assert_eq!(
        json!(graph.resolve(&missing, &[RecordType::WorkItem])),
        json!({
            "selector": missing, "status": "not-found",
            "reason": "No current Planning record matches the requested selector.",
        })
    );
}

#[test]
fn one_bundle_id_rule_matches_native_okf_catalog_ids() {
    use crate::plan_exchange::valid_bundle_id;
    // Probed against `okf catalog` 0.7.0: dotted ASCII segments of letters, digits, `-` and `_`.
    for accepted in [
        "a.b", "A.B", "a.b.c.d", "1.2", "-lead.x", "a.-b", "a-.b", "_a.b", "a.b_c-d",
    ] {
        assert!(valid_bundle_id(accepted), "{accepted}");
        let locator = format!("okf://{accepted}/x/y");
        assert_eq!(qualified_locator(&locator), Some((accepted, "/x/y")));
    }
    for rejected in [
        "",
        "ab",
        "a_b",
        "a-b",
        "a:b",
        "a+b.c",
        "ünï.x",
        "a b.c",
        "a@b.c",
        "a#b.c",
        "a?b.c",
        "a%b.c",
        ".hid",
        "a.",
        "a..b",
        "a/b.c",
        "a.b/c",
        "a\u{200b}b.c",
        "a.b\n",
    ] {
        assert!(!valid_bundle_id(rejected), "{rejected:?}");
        if !rejected.contains('/') {
            assert_eq!(qualified_locator(&format!("okf://{rejected}/x")), None);
        }
    }
}

#[test]
fn a_signalled_child_is_reported_with_its_status_and_stderr() {
    use std::os::unix::process::ExitStatusExt;
    let output = Output {
        status: std::process::ExitStatus::from_raw(9),
        stdout: Vec::new(),
        stderr: b"killed by the kernel\n".to_vec(),
    };
    let error = Stream::decode(output, "show", "OKF show for a.b".to_owned())
        .err()
        .expect("a killed child has no stream");
    let message = format!("{error:#}");
    assert!(message.contains("did not exit normally"), "{message}");
    assert!(message.contains("signal: 9"), "{message}");
    assert!(message.contains("killed by the kernel"), "{message}");
    assert!(!message.contains("invalid operation framing"), "{message}");
}
