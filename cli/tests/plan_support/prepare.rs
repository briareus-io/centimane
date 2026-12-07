use super::*;

pub const PREPARE_NAMING: &str = "/increments/export/tasks/EXPORT-3-name-csv";

pub const PREPARE_CSV_FILE: &str = "invoice/increments/export/tasks/EXPORT-2-write-csv.md";

pub fn prepare(fixture: &Fixture, args: &[&str]) -> Command {
    let mut command = fixture.command(CENTIMANE);
    command.args(["plan", "prepare-dispatch"]).args(args);
    command
}

pub fn prepare_fixture() -> (Fixture, Value) {
    let fixture = Fixture::new();
    let ontology = fixture.cwd.join("invoice/ontology.yaml");
    let schema = fs::read_to_string(&ontology).unwrap().replace(
        "target: product.main:Specification",
        "target: [invoice.product:Specification, unused.product:Specification]",
    );
    fs::write(ontology, schema).unwrap();
    fixture.okf(
        "invoice.planning",
        &[
            "edit",
            "/increments/export",
            "--set",
            "state=Planned",
            "--add",
            "specifications=okf://unused.product/unused",
        ],
    );
    fixture.okf(
        "invoice.planning",
        &[
            "edit",
            "/increments/export/tasks/EXPORT-1-contract",
            "--set",
            "state=Done",
        ],
    );
    fixture.okf(
        "invoice.planning",
        &[
            "edit",
            INVOICE,
            "--set-yaml",
            "write_resources=[src/export/csv.rs]",
        ],
    );
    fixture.okf(
        "invoice.planning",
        &[
            "add",
            PREPARE_NAMING,
            "--type",
            "WorkItem",
            "--title",
            "Name invoice export",
            "--set",
            "planning_id=EXPORT-3",
            "--set",
            "state=Planned",
            "--set",
            "parent=/increments/export",
            "--set-yaml",
            "write_resources=[src/export/naming.rs]",
            "--set-yaml",
            "reading=[{concept: 'okf://shared.formats/reference/csv', heading: ['CSV conventions','Line endings'], purpose: 'Match fixture line endings.'}]",
            "--body",
            "# Name invoice export\n\nUse invoices.csv and check the default filename.",
        ],
    );
    let execution = json!({
        "evidence": "evidence/execution.txt",
        "active_writers_complete": true,
        "active_writers": [{"identity": "reservation:documentation", "write_resources": ["docs/notes.md"]}],
        "candidates": [
            {"work_item": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"},
             "hold": "clear", "assignment": "unassigned", "scope": "settled"},
            {"work_item": {"bundle": "invoice.planning", "planning_id": "EXPORT-3"},
             "hold": "clear", "assignment": "unassigned", "scope": "settled", "evidence": "evidence/naming.txt"}
        ]
    });
    let request = json!({
        "operation": "prepare-dispatch",
        "scope": [{"bundle": "invoice.planning"}],
        "input": {
            "records": execution["candidates"].as_array().unwrap().iter().map(|row| &row["work_item"]).collect::<Vec<_>>(),
            "execution": execution,
        },
    });
    fs::write(
        fixture.cwd.join("execution.json"),
        serde_json::to_vec(&execution).unwrap(),
    )
    .unwrap();
    fs::write(
        fixture.cwd.join("prepare.json"),
        serde_json::to_vec(&request).unwrap(),
    )
    .unwrap();
    fs::write(fixture.cwd.join(".gitignore"), ".okf-transaction.lock\n").unwrap();
    fixture.git(&["init", "--quiet"]);
    fixture.git(&["add", "-A"]);
    (fixture, request)
}

pub fn prepared_flags(fixture: &Fixture, json: bool) -> Command {
    let mut command = prepare(
        fixture,
        &[
            "--bundle-id",
            "invoice.planning",
            "--record",
            "EXPORT-2",
            "--record",
            "EXPORT-3",
            "--execution-file",
            "execution.json",
        ],
    );
    if json {
        command.arg("--json");
    }
    command
}
