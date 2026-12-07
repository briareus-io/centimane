use super::available::*;
use super::*;

pub const EXPORT_ROOT: &str = "/increments/export";

pub const EXPORT_API: &str = "/increments/export/api";

pub const SETTLEMENT: &str = "/increments/settlement";

pub const MOVED: &str = "/increments/export/api/tasks/EXPORT-2-moved";

pub const POST: &str = "/increments/settlement/tasks/SETTLEMENT-1-post";

pub const SIBLING: &str = "/increments/export/api/tasks/EXPORT-3-sibling";

pub const READ_ONLY: &str = "/increments/export/api/tasks/EXPORT-5-read-only";

pub const MISSING: &str = "/increments/export/api/tasks/absent";

pub fn structure_add(fixture: &Fixture, path: &str, kind: &str, planning_id: &str, extra: &[&str]) {
    let mut args = vec!["add", path, "--type", kind, "--title", planning_id, "--set"];
    let id = format!("planning_id={planning_id}");
    args.extend([&id, "--set", "state=Planned"]);
    args.extend_from_slice(extra);
    fixture.okf(AVAILABLE_BUNDLE, &args);
}

pub fn structure_fixture() -> Fixture {
    let fixture = Fixture::new();
    structure_add(
        &fixture,
        EXPORT_API,
        "Increment",
        "EXPORT-API",
        &["--set", "parent=/increments/export"],
    );
    structure_add(&fixture, SETTLEMENT, "Increment", "SETTLEMENT", &[]);
    let old = fixture.cwd.join(format!("invoice{INVOICE}.md"));
    let moved = fixture.cwd.join(format!("invoice{MOVED}.md"));
    fs::create_dir_all(moved.parent().unwrap()).unwrap();
    fs::rename(old, moved).unwrap();
    set_availability_record(&fixture, MOVED, "parent", EXPORT_API);
    set_availability_record(&fixture, MOVED, "depends_on", "[]");
    set_availability_record(&fixture, MOVED, "wave", "1");
    set_availability_record(&fixture, MOVED, "write_resources", "[./src/export/, queue]");
    structure_add(
        &fixture,
        POST,
        "WorkItem",
        "SETTLEMENT-1",
        &[
            "--set",
            "parent=/increments/settlement",
            "--set",
            "state=Cancelled",
            "--set-yaml",
            "wave=1",
            "--set-yaml",
            "write_resources=[src/export/serialize.rs, queue]",
        ],
    );
    structure_add(
        &fixture,
        SIBLING,
        "WorkItem",
        "EXPORT-3",
        &[
            "--set",
            "parent=/increments/export/api",
            "--set-yaml",
            "wave=1",
            "--set-yaml",
            "write_resources=[src/exporter.rs]",
        ],
    );
    structure_add(
        &fixture,
        READ_ONLY,
        "WorkItem",
        "EXPORT-5",
        &[
            "--set",
            "parent=/increments/export/api",
            "--set-yaml",
            "write_resources=[]",
        ],
    );
    fixture
}

pub fn structure_command(fixture: &Fixture, args: &[&str]) -> Command {
    let mut command = fixture.command(CENTIMANE);
    command.args(["plan", "check"]).args(args);
    command
}

pub fn selector(value: &str) -> Value {
    let key = if value.starts_with('/') {
        "id"
    } else {
        "planning_id"
    };
    json!({"bundle": AVAILABLE_BUNDLE, key: value})
}

pub fn structure_request(increment: &str) -> Value {
    json!({
        "operation":"plan-structure", "scope":[{"bundle":AVAILABLE_BUNDLE}],
        "input":{"increment": selector(increment)}
    })
}

pub fn structure_request_report(fixture: &Fixture, request: &Value) -> Value {
    report(with_stdin(
        structure_command(fixture, &["--request", "-", "--json"]),
        &serde_json::to_vec(request).unwrap(),
    ))
}

pub fn structure_edge(from: &str, kind: &str, to: &str) -> Value {
    json!({"from": selector(from), "kind": kind, "to": selector(to)})
}

pub fn cross_increment_cycle(fixture: &Fixture) -> Value {
    set_availability_record(fixture, MOVED, "depends_on", "[/increments/settlement]");
    set_availability_record(fixture, POST, "depends_on", "[/increments/export/api]");
    json!([
        structure_edge(MOVED, "depends-on", SETTLEMENT),
        structure_edge(SETTLEMENT, "needs-member-outcome", POST),
        structure_edge(POST, "depends-on", EXPORT_API),
        structure_edge(EXPORT_API, "needs-member-outcome", MOVED),
    ])
}

pub fn write_pair(left: &str, right: &str) -> Value {
    json!({"left": selector(left), "right": selector(right)})
}

pub fn resource_kind(resource: &str, kind: &str, evidence: &str) -> Value {
    json!({"resource": resource, "kind": kind, "evidence": evidence})
}
