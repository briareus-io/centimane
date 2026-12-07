use super::prepare::*;
use super::*;

pub fn start(fixture: &Fixture, args: &[&str]) -> Command {
    let mut command = fixture.command(CENTIMANE);
    command.args(["plan", "start"]).args(args);
    command
}

pub fn start_fixture() -> (Fixture, String, Value) {
    let (fixture, _) = prepare_fixture();
    fixture.okf(
        "invoice.planning",
        &[
            "edit",
            PREPARE_NAMING,
            "--add",
            "specifications=okf://unused.product/unused",
        ],
    );
    fixture.okf(
        "invoice.planning",
        &[
            "edit",
            "/increments/export",
            "--append-body",
            "Retain earlier owner progress.",
        ],
    );
    fixture.git(&["add", "-A"]);
    let prepared = report(prepared_flags(&fixture, true).output().unwrap());
    let base = prepared["result"]["base"].as_str().unwrap().to_owned();
    let starts = json!([
        {
            "record": {"bundle": "invoice.planning", "planning_id": "EXPORT-2"},
            "started_by": "builder:csv",
            "evidence": "evidence/csv-start.json",
            "progress": "Observed CSV work begin."
        },
        {
            "record": {"bundle": "invoice.planning", "planning_id": "EXPORT-3"},
            "started_by": "builder:naming",
            "evidence": "evidence/naming-start.json",
            "progress": "Observed filename work begin."
        }
    ]);
    (fixture, base, starts)
}

pub fn write_start_input(fixture: &Fixture, name: &str, input: &Value) {
    fs::write(fixture.cwd.join(name), serde_json::to_vec(input).unwrap()).unwrap();
}
