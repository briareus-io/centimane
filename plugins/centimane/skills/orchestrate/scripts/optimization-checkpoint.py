"""Maintain opt-in optimization checkpoint receipts without dispatching work."""

import argparse
import fcntl
import json
import math
import os
from pathlib import Path
import tempfile


MAX_INPUT = 256 * 1024
MAX_REPORT = 64 * 1024 * 1024
# Match the guidance and evaluation plan limits in improvement.py.
MAX_GUIDANCE = 64000
MAX_EVALUATION_PLAN = 2 * 1024 * 1024


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def text(value, limit=500):
    return isinstance(value, str) and 0 < len(value.strip()) <= limit


def labels(value, *, required=False):
    return (isinstance(value, list) and len(value) <= 24 and (not required or bool(value))
            and all(text(item) for item in value) and len(value) == len(set(value)))


def integer(value, minimum, maximum):
    return type(value) is int and minimum <= value <= maximum


def number(value):
    return type(value) in (int, float) and 0 <= value < math.inf


def read_object(path, limit=MAX_INPUT):
    with path.open("rb") as source:
        content = source.read(limit + 1)
    require(len(content) <= limit, "input exceeds the private receipt limit")
    value = json.loads(content)
    require(isinstance(value, dict), "input must be a JSON object")
    return value


def save(directory, state):
    with tempfile.NamedTemporaryFile(dir=directory, delete=False, mode="w", encoding="utf-8") as output:
        temporary = Path(output.name)
        json.dump(state, output, ensure_ascii=True, indent=2, allow_nan=False)
        output.write("\n")
        output.flush()
        os.fsync(output.fileno())
    temporary.replace(directory / "checkpoint.json")


def initialize(directory, policy):
    require(text(policy.get("run")) and labels(policy.get("acceptance"), required=True),
            "supply an exact run ID and original acceptance references")
    require(labels(policy.get("evidence_scope"), required=True),
            "supply the authorized evidence sources")
    mining = policy.get("session_mining")
    if "session_mining" in policy:
        require(isinstance(mining, dict) and mining.keys() == {"request_ref", "sources"}
                and text(mining["request_ref"]) and labels(mining["sources"], required=True)
                and set(mining["sources"]) <= set(policy["evidence_scope"]),
                "record the explicit mining request and its selected evidence sources")
    for source in policy["evidence_scope"]:
        require(not history_locator(source) or source in history_sources(policy),
                "session history requires explicit mining authorization for the selected source")
    triggers = policy.get("triggers")
    require(isinstance(triggers, dict) and triggers.keys() <= {"every", "boundaries", "conditions"},
            "select count, boundary or observed condition triggers")
    every = triggers.get("every")
    require(every is None or integer(every, 1, 1000000), "trigger count must be positive")
    require(labels(triggers.get("boundaries", [])) and labels(triggers.get("conditions", [])),
            "trigger names must be distinct and bounded")
    require(every or triggers.get("boundaries") or triggers.get("conditions"),
            "select at least one trigger")
    require(integer(policy.get("max_checkpoints"), 1, 100)
            and integer(policy.get("max_evaluation_seconds"), 1, 7200),
            "supply checkpoint count and evaluation time limits")
    mode = policy.get("mode", "recommend")
    require(mode in ("recommend", "apply_run_local"), "invalid checkpoint mode")
    require(mode != "apply_run_local" or text(policy.get("authority")),
            "run-local application requires the owner's scoped authority reference")
    directory.mkdir(mode=0o700)
    save(directory, {"policy": policy, "boundaries": {}, "checkpoints": []})
    return {"action": "wait_for_selected_boundary", "run": policy["run"]}


def receipt(state, record, action):
    policy = state["policy"]
    last_observation = next((item["next_item_observation"] for item in reversed(state["checkpoints"])
                             if "next_item_observation" in item), None)
    return {"action": action, "run": policy["run"], "acceptance": policy["acceptance"],
            "mode": policy.get("mode", "recommend"), "last_observation": last_observation,
            "active_run_local_guidance": state.get("active_run_local_guidance"),
            "max_evaluation_seconds": policy["max_evaluation_seconds"],
            "checkpoint": record}


def current_checkpoint(state, checkpoint):
    for record in state["checkpoints"]:
        if record["boundary"]["id"] == checkpoint:
            return record
    raise ValueError("checkpoint is unavailable in this selected run")


def history_locator(value):
    locator = value.split("#", 1)[0].strip().casefold().replace("\\", "/")
    return (locator in ("session-history", "session_history", "transcript", "transcripts")
            or locator.startswith(("session:", "session-history:", "transcript:",
                                   "codex://session", "claude://session"))
            or any(part in locator for part in (".codex/sessions/", ".claude/projects/",
                                                ".claude/sessions/"))
            or (Path(locator).name.startswith("rollout-") and locator.endswith(".jsonl")))


def history_sources(policy):
    return policy.get("session_mining", {}).get("sources", [])


def scoped_evidence(value, policy):
    if not isinstance(value, list) or len(value) > 24:
        return False
    for item in value:
        if (not isinstance(item, dict) or not {"source", "ref"} <= item.keys()
                or item.keys() - {"source", "ref", "kind"}
                or ("kind" in item and item["kind"] != "session_history")
                or item["source"] not in policy["evidence_scope"] or not text(item["ref"])):
            return False
        source, reference = item["source"], item["ref"]
        history = (item.get("kind") == "session_history" or history_locator(source)
                   or history_locator(reference))
        require(not history or source in history_sources(policy),
                "session history requires explicit mining authorization for the selected source")
        require(not history or reference == source or reference.startswith(f"{source}#"),
                "session history reference is outside the selected session source")
    return True


def boundary(state, event):
    policy = state["policy"]
    history = state["boundaries"]
    key = event.get("id")
    count = event.get("completed")
    pending = event.get("pending")
    require(event.get("run") == policy["run"] and text(key) and integer(count, 0, 1000000)
            and "pending" in event and (pending is None or text(pending)),
            "boundary must identify the selected run, completed count and pending item")
    require(labels(event.get("markers", [])), "invalid boundary markers")
    conditions = event.get("conditions", {})
    require(isinstance(conditions, dict) and len(conditions) <= 24
            and all(text(name) and text(ref) for name, ref in conditions.items()),
            "each observed condition needs a name and an evidence reference")
    require(scoped_evidence(event.get("evidence", []), policy),
            "boundary evidence exceeds the authorized sources")

    if key in history:
        previous = history[key]
        require(event == previous["event"], "boundary ID already has different observations")
        record = current_checkpoint(state, key) if previous["triggered"] else None
        return receipt(state, record, "inspect_existing_boundary")
    records = state["checkpoints"]
    if records and records[-1]["phase"] in ("reserved", "continuation_pending"):
        return receipt(state, records[-1], "reconcile_existing_checkpoint")
    previous_count = next(reversed(history.values()))["event"]["completed"] if history else 0
    require(count >= previous_count, "observed completed count moved backwards")
    active = state.get("active_run_local_guidance")
    if active and active["expires_after_completed"] is not None and count >= active["expires_after_completed"]:
        state.pop("active_run_local_guidance")
    triggers = policy["triggers"]
    reasons = []
    every = triggers.get("every")
    if every and count // every > previous_count // every:
        reasons.append({"kind": "count", "every": every, "completed": count})
    reasons.extend({"kind": "boundary", "name": marker} for marker in event.get("markers", [])
                   if marker in triggers.get("boundaries", []))
    prior_conditions = {(reason["name"], reason["ref"]) for record in records
                        for reason in record["triggers"] if reason["kind"] == "condition"}
    for name, ref in conditions.items():
        if name in triggers.get("conditions", []) and (name, ref) not in prior_conditions:
            require(any(item["ref"] == ref for item in event.get("evidence", [])),
                    "triggering condition reference must belong to scoped boundary evidence")
            reasons.append({"kind": "condition", "name": name, "ref": ref})

    triggered = bool(reasons) and len(records) < policy["max_checkpoints"]
    history[key] = {"event": event, "triggered": triggered}
    if not triggered:
        return receipt(state, None, "limit_reached" if reasons else "ordinary_delivery")
    record = {"boundary": event, "triggers": reasons, "phase": "reserved"}
    records.append(record)
    return receipt(state, record, "evaluate_checkpoint")


def prepare(state, event, plan_path):
    policy = state["policy"]
    require(event.get("run") == policy["run"], "evaluation must identify the selected run")
    record = current_checkpoint(state, event.get("checkpoint"))
    require(record["phase"] == "reserved", "checkpoint is no longer awaiting evaluation")
    evidence = event.get("evidence")
    require(scoped_evidence(evidence, policy) and evidence
            and all(item in record["boundary"].get("evidence", []) for item in evidence),
            "select nonempty evidence from this checkpoint's captured sources")
    reuse = event.get("reuse_decision")
    require(reuse is None or text(reuse, 2000), "reuse needs an attributable scoped decision")
    require(plan_path is not None, "supply the exact evaluation plan")
    plan = read_object(plan_path, MAX_EVALUATION_PLAN)
    require(text(plan.get("baseline"), MAX_GUIDANCE) and isinstance(plan.get("cases"), list),
            "provide the planned baseline and cases")
    binding = {"run": policy["run"], "checkpoint": event["checkpoint"], "evidence": evidence}
    require(plan.get("checkpoint_binding", binding) == binding,
            "evaluation plan already carries a different checkpoint selection")
    evaluation = {"selection": event, "plan": {**plan, "checkpoint_binding": binding}}
    if "evaluation" in record:
        require(record["evaluation"] == evaluation, "checkpoint already has a different bound evaluation")
        return receipt(state, record, "inspect_existing_evaluation")
    record["evaluation"] = evaluation
    return receipt(state, record, "review_existing_evaluation" if reuse else "run_bound_evaluation")


def evaluation_from(report_path, evaluation):
    report = read_object(report_path, MAX_REPORT)
    limit = report.get("elapsed_limit_seconds")
    require(report.get("operation") == "evaluate" and number(limit) and limit > 0,
            "report does not identify an evaluation with a requested time limit")
    settings = report.get("input", {})
    require(isinstance(settings, dict), "report does not retain its planned input")
    if evaluation["selection"].get("reuse_decision"):
        compared = {key: value for key, value in settings.items() if key != "checkpoint_binding"}
        planned = {key: value for key, value in evaluation["plan"].items() if key != "checkpoint_binding"}
        require(compared == planned, "reused evaluation tested a different baseline or task plan")
    else:
        require(settings == evaluation["plan"], "report did not execute this exact bound evaluation plan")
    return report


def candidate_from(report, time_limit):
    require(report.get("state") == "criteria passed", "evaluation did not pass")
    host = report.get("host")
    require(host in ("codex", "claude-code"), "evaluation did not identify a supported host")
    measurement = report.get("measurements")
    elapsed = measurement.get("elapsed_seconds") if isinstance(measurement, dict) else None
    requested = report["elapsed_limit_seconds"]
    require(requested <= time_limit and number(elapsed) and elapsed <= requested
            and measurement.get("elapsed_scope") == "terminal",
            "application requires a terminal evaluation within the opted-in time limit")
    settings = report["input"]
    best = report.get("best")
    cases = settings.get("cases")
    require(isinstance(cases, list) and all(isinstance(case, dict) and text(case.get("id"))
                                            and isinstance(case.get("turns"), list) and case["turns"]
                                            for case in cases),
            "report does not identify the evaluation cases and producer turns")
    turn_counts = {case["id"]: len(case["turns"]) for case in cases}
    fresh = {case["id"] for case in cases if case.get("fresh")}
    development = {case["id"] for case in cases if not case.get("fresh")}
    raw_attempts, raw_outcomes = report.get("attempts", []), report.get("outcomes", [])
    require(isinstance(raw_attempts, list) and isinstance(raw_outcomes, list),
            "report does not retain its attempted calls and outcomes")
    attempts = {call["id"]: call for call in raw_attempts
                if isinstance(call, dict) and type(call.get("id")) is int}
    producers = [call for call in attempts.values()
                 if isinstance(call.get("purpose"), str) and call["purpose"].startswith("produce ")]
    if host == "codex":
        require(producers and all(call.get("state") == "observed"
                                  and call.get("rubric_isolation") == "native access probe passed"
                                  for call in producers),
                "Codex producer rubric isolation was not established")
    outcomes = [outcome for outcome in raw_outcomes
                if isinstance(outcome, dict) and outcome.get("arm") == best]
    passed = set()
    for outcome in outcomes:
        case = outcome.get("case")
        call_id = outcome.get("assessor_call")
        assessment = attempts.get(call_id, {}) if type(call_id) is int else {}
        require(text(case) and case in turn_counts and case not in passed
                and outcome.get("pass") is True and assessment.get("state") == "observed"
                and assessment.get("purpose") in (f"assess {best} / {case}", f"repair assessment {best} / {case}"),
                "candidate lacks a passing attributed assessment")
        produced = sum(call["purpose"] == f"produce {best} / {case}" and call.get("state") == "observed"
                       for call in producers)
        require(produced == turn_counts[case], "candidate lacks attributed observed producer turns")
        passed.add(case)
    required = settings.get("fresh_required", 1)
    require(integer(required, 1, 6) and len(passed & fresh) >= required
            and development and development <= passed,
            "passing candidate lacks an observed required development or fresh case")
    candidates = report.get("candidates")
    require(isinstance(candidates, list), "report does not retain its evaluated candidates")
    for candidate in candidates:
        if isinstance(candidate, dict) and candidate.get("id") == best and text(candidate.get("guidance"), MAX_GUIDANCE):
            return {"guidance": candidate["guidance"], "arm": best,
                    "evaluation_binding": settings.get("checkpoint_binding"), "host": host}
    raise ValueError("evaluation did not select a passing proposed candidate")


def finish(state, event, report_path):
    policy = state["policy"]
    require(event.get("run") == policy["run"], "finish must identify the selected run")
    record = current_checkpoint(state, event.get("checkpoint"))
    decision = event.get("disposition")
    choices = ("inconclusive", "no_change", "recommend", "apply_run_local", "refer_shared")
    require(decision in choices and text(event.get("reason"), 2000),
            "record how the checkpoint was settled and why")
    if "decision" in record:
        require(event == record["decision"], "checkpoint already has a different disposition")
        return receipt(state, record, "inspect_existing_checkpoint")
    if decision in ("recommend", "refer_shared"):
        require(text(event.get("proposal"), MAX_GUIDANCE), "record the inspectable proposal")
    if decision == "refer_shared":
        require(text(event.get("required_authority")), "identify the accountable shared decision maker")
    measurement = {"attribution": "unavailable", "observed": None}
    report = None
    if report_path is not None:
        require(text(event.get("evaluation_ref")) and "evaluation" in record,
                "bind the scoped plan and identify its supplied private evaluation report")
        evaluation = record["evaluation"]
        report = evaluation_from(report_path, evaluation)
        reused = bool(evaluation["selection"].get("reuse_decision"))
        measurement = {"attribution": "reused" if reused else "checkpoint_evaluation",
                       "report_ref": event["evaluation_ref"], "observed": report.get("measurements"),
                       "report_state": report.get("state")}
    if decision == "apply_run_local":
        require(policy.get("mode") == "apply_run_local" and record["boundary"]["pending"],
                "run-local application lacks opt-in authority or pending work")
        require(report is not None, "supply the private evaluation report for run-local application")
        expiration = event.get("expires_after_completed")
        require(expiration is None or integer(expiration, record["boundary"]["completed"] + 1, 1000000),
                "run-local expiration must name a later completed count")
        current = candidate_from(report, policy["max_evaluation_seconds"])
        current.update(checkpoint=event["checkpoint"], expires_after_completed=expiration)
        record["run_local_guidance"] = current
        state["active_run_local_guidance"] = current
    record.update(decision=event, evaluation_measurement=measurement)
    pending = record["boundary"]["pending"]
    record["phase"] = "continuation_pending" if pending else "settled"
    if pending and "active_run_local_guidance" in state:
        record["continuation_guidance"] = state["active_run_local_guidance"]
    return receipt(state, record, "continue_pending_item" if pending else "report_checkpoint")


def observe(state, event):
    policy = state["policy"]
    require(event.get("run") == policy["run"], "observation must identify the selected run")
    record = current_checkpoint(state, event.get("checkpoint"))
    if record.get("next_item_observation") == event:
        return receipt(state, record, "inspect_existing_observation")
    require(record["phase"] == "continuation_pending"
            and event.get("item") == record["boundary"]["pending"],
            "observation must identify the checkpoint's same pending item")
    require(event.get("outcome") in ("completed", "failed") and text(event.get("result"), 2000)
            and labels(event.get("checks", []))
            and scoped_evidence(event.get("evidence"), policy)
            and bool(event["evidence"]), "record actual item outcome, checks and scoped evidence")
    require(event.get("guidance_used") in ("original", "run_local", "unknown"),
            "record observed use of the original or authorized run-local guidance")
    if event["guidance_used"] == "run_local":
        continuation = record.get("continuation_guidance", {})
        require("checkpoint" in continuation and event.get("guidance_checkpoint") == continuation["checkpoint"],
                "identify the originating checkpoint for the applied run-local guidance")
    require("elapsed_seconds" in event and (event["elapsed_seconds"] is None
            or number(event["elapsed_seconds"])) and "cost_usd" in event
            and (event["cost_usd"] is None or number(event["cost_usd"])),
            "record measured time and cost or explicit unknown")
    record.update(phase="settled", next_item_observation=event)
    return receipt(state, record, "observation_recorded")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=("init", "boundary", "prepare", "finish", "observe"))
    parser.add_argument("--run-dir", type=Path, required=True)
    parser.add_argument("--input", type=Path, required=True)
    parser.add_argument("--evaluation-plan", type=Path, help="exact plan to bind in prepare")
    parser.add_argument("--report", type=Path, help="exact private evaluation report for run-local application")
    args = parser.parse_args()
    try:
        event = read_object(args.input)
        if args.operation == "init":
            output = initialize(args.run_dir, event)
        else:
            with (args.run_dir / ".lock").open("a") as lock:
                fcntl.flock(lock, fcntl.LOCK_EX)
                state = read_object(args.run_dir / "checkpoint.json", MAX_REPORT)
                if args.operation == "boundary":
                    output = boundary(state, event)
                elif args.operation == "prepare":
                    output = prepare(state, event, args.evaluation_plan)
                elif args.operation == "finish":
                    output = finish(state, event, args.report)
                else:
                    output = observe(state, event)
                save(args.run_dir, state)
    except (OSError, ValueError) as error:
        if isinstance(error, json.JSONDecodeError):
            error = ValueError("invalid JSON receipt or request")
        print(json.dumps({"action": "hold", "reason": str(error) if isinstance(error, ValueError)
                          else "the private receipt or supplied report is unavailable"}))
        return 1
    print(json.dumps(output, allow_nan=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
