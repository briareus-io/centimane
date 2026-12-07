use super::available::*;
use super::structure::*;
use super::*;

pub const INVOICE_ENCODER: &str = "src/export/encoder.rs";

pub const INVOICE_METADATA: &str = "src/export/metadata.rs";

pub const INVOICE_HELD: &str = "/increments/export/api/tasks/EXPORT-5-read-only";

pub const INVOICE_WAITING: &str = "/increments/export/api/tasks/EXPORT-6-waiting";

pub const OUTSIDE_WRITER: &str = "/increments/settlement/tasks/SETTLEMENT-2-writer";

pub const OBSERVATION: &str = "planning-evidence.md#invoice";

pub const PREVIEW_OBSERVATION: &str = "planning-evidence.md#preview";

pub fn parallel_fixture() -> Fixture {
    let fixture = structure_fixture();
    fixture.git(&["init", "-q"]);
    set_availability_record(&fixture, CONTRACT, "state", "Planned");
    set_availability_record(&fixture, CONTRACT, "parent", EXPORT_API);
    set_availability_record(&fixture, CONTRACT, "wave", "1");
    set_availability_record(&fixture, MOVED, "wave", "2");
    set_availability_record(&fixture, SIBLING, "wave", "3");
    for (item, writes) in [
        (CONTRACT, INVOICE_ENCODER),
        (MOVED, INVOICE_ENCODER),
        (SIBLING, INVOICE_METADATA),
    ] {
        set_availability_record(&fixture, item, "write_resources", &format!("[{writes}]"));
    }
    let nested = "/increments/export/details";
    structure_add(
        &fixture,
        nested,
        "Increment",
        "EXPORT-DETAIL",
        &["--set", &format!("parent={EXPORT_API}")],
    );
    set_availability_record(&fixture, SIBLING, "parent", nested);
    set_availability_record(&fixture, POST, "state", "Planned");
    structure_add(
        &fixture,
        INVOICE_WAITING,
        "WorkItem",
        "EXPORT-6",
        &[
            "--set",
            &format!("parent={nested}"),
            "--set-yaml",
            "write_resources=[]",
            "--set-yaml",
            &format!("depends_on=[{POST}]"),
        ],
    );
    structure_add(
        &fixture,
        OUTSIDE_WRITER,
        "WorkItem",
        "SETTLEMENT-2",
        &[
            "--set",
            "state=Active",
            "--set",
            &format!("parent={SETTLEMENT}"),
            "--set-yaml",
            &format!("write_resources=[{INVOICE_ENCODER}]"),
        ],
    );
    structure_add(&fixture, "/increments/empty", "Increment", "EMPTY", &[]);
    fixture
}

pub fn parallel_request() -> Value {
    let mut rows = ["EXPORT-1", "EXPORT-2", "EXPORT-3", "EXPORT-5", "EXPORT-6"].map(|id| {
        json!({
            "work_item": selector(id),
            "assignment": "unassigned",
            "hold": if id == "EXPORT-5" { "held" } else { "clear" },
            "scope": "settled",
        })
    });
    rows[1]["evidence"] = json!(PREVIEW_OBSERVATION);
    json!({
        "operation": "parallel-work",
        "scope": [{"bundle": AVAILABLE_BUNDLE}],
        "input": {
            "increment": selector("EXPORT-API"),
            "builders": 3,
            "execution": {"evidence": OBSERVATION, "active_writers_complete": true,
                          "active_writers": [], "candidates": rows}
        }
    })
}

pub fn parallel(fixture: &Fixture, args: &[&str]) -> Command {
    let mut command = fixture.command(CENTIMANE);
    command.args(["plan", "parallel"]).args(args);
    command
}

pub fn parallel_report(fixture: &Fixture, request: &Value) -> Value {
    report(with_stdin(
        parallel(fixture, &["--request", "-", "--json"]),
        &serde_json::to_vec(request).unwrap(),
    ))
}

pub fn candidate<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["result"]["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["planning_id"] == id)
        .unwrap_or_else(|| panic!("{id} missing from {report}"))
}

pub fn finding<'a>(row: &'a Value, code: &str) -> &'a Value {
    row["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["code"] == code)
        .unwrap_or_else(|| panic!("{code} missing from {row}"))
}

pub fn parallel_batch(ids: &[&str]) -> Value {
    json!(ids.iter().map(|path| selector(path)).collect::<Vec<_>>())
}

pub fn parallel_parity(fixture: &Fixture, request: &Value, execution: bool) -> (Value, String) {
    let bytes = serde_json::to_vec(request).unwrap();
    fs::write(fixture.cwd.join("parallel.json"), &bytes).unwrap();
    let mut flags = vec![
        "--bundle-id",
        AVAILABLE_BUNDLE,
        "--builders",
        "3",
        "--increment",
        "EXPORT-API",
    ];
    if execution {
        fs::write(
            fixture.cwd.join("execution.json"),
            serde_json::to_vec(&request["input"]["execution"]).unwrap(),
        )
        .unwrap();
        flags.extend(["--execution-file", "execution.json"]);
    }
    fixture.git(&["add", "-A"]);
    let before_index = fixture.git(&["ls-files", "--stage"]);
    let before_diff = fixture.git(&["diff"]);
    let before_status = fixture.git(&["status", "--porcelain"]);
    let text = delivered(parallel(fixture, &flags).output().unwrap());
    assert_eq!(
        text,
        delivered(
            parallel(fixture, &["--request", "parallel.json"])
                .output()
                .unwrap()
        )
    );
    assert_eq!(
        text,
        delivered(with_stdin(parallel(fixture, &["--request", "-"]), &bytes))
    );
    flags.push("--json");
    let result = report(parallel(fixture, &flags).output().unwrap());
    assert_eq!(
        result,
        report(
            parallel(fixture, &["--request", "parallel.json", "--json"])
                .output()
                .unwrap()
        )
    );
    assert_eq!(result, parallel_report(fixture, request));
    assert_eq!(before_index, fixture.git(&["ls-files", "--stage"]));
    assert_eq!(before_diff, fixture.git(&["diff"]));
    assert_eq!(before_status, fixture.git(&["status", "--porcelain"]));
    assert_eq!(bytes, fs::read(fixture.cwd.join("parallel.json")).unwrap());
    if execution {
        let input = fs::read(fixture.cwd.join("execution.json")).unwrap();
        assert_eq!(
            request["input"]["execution"],
            serde_json::from_slice::<Value>(&input).unwrap()
        );
    }
    (result, text)
}
