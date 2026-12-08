# Centimane

Centimane (SEN-ti-mayn) helps people and coding agents develop software using shared product
knowledge and coordinated delivery. It works with Codex and Claude Code.

The name comes from the hundred-handed, fifty-headed giants of Greek mythology. A hundred hands
can carry out many tasks at once. The fifty heads suggest what it takes to make that work useful:
remembering why a feature matters, how the parts fit together, and which decisions each task
depends on. Centimane keeps that knowledge in the project so each agent can find what it needs
and leave what it learns for the next contributor.

[Follow a feature through the development loop](docs/tour.md) ·
[Start your product knowledge base](docs/getting-started.md) · [Install Centimane](docs/install.md)

## How product knowledge guides the work

**Product** holds the project's knowledge in one or more bundles managed with OKF. Four layers
connect the reason for a feature to the details someone needs to build it.

| Layer | Question it answers |
| --- | --- |
| Intent | Whose problem are we solving, and why does it matter? |
| Behavior | What should someone using the software be able to do or observe? |
| Architecture | Which parts of the system are responsible, and how do they fit together? |
| Technical design | Which interfaces, data formats, or algorithms will deliver that behavior? |

**Planning** lives in a separate OKF bundle. A work item records an assignment and points to the
relevant Product knowledge. Someone picking up the work in a fresh session can find the decisions
behind it. When a decision changes, those references help the team find affected assignments and
revise their scope or checks.

**Guidance** describes how a team works. A repository can use its own guidance bundle, share one
across projects, or combine several. For example, guidance can tell an agent how to assess task
complexity, which model and effort to use, or when to consult a particular skill.

## How Sync keeps the next assignment current

**Elicit → Refine → Plan → Execute → Sync docs → Close.** The loop carries knowledge in both
directions. Product decisions shape the work. Building and testing reveal details the original
design may have missed. If those details stay in a conversation, the next agent can read every
document in its handoff and still build the wrong behavior.

Use Sync whenever a decision or finding affects other work. If testing exposes a conflict,
establish whether the implementation needs a fix or the intended behavior needs clarification.
When the owner changes a decision, update it in Product, trace which designs and Planning
items depend on it, and revise their instructions and checks. Record what has been verified and
what remains open. Work that depends on the answer can then resume from the updated handoff,
even in a fresh session. The [browser tour](docs/tour.md#sync-the-docs) shows this in practice.

## Who answers questions and checks decisions?

**Look up an existing decision.** If you ask “What should happen when cancellation arrives late?”,
the Surveyor uses Survey to look in Product and Planning first. When Sync has kept the answer
current, a new session can retrieve the decision and its source in one lookup. That saves the
time and model context it would take to reconstruct the answer from code. A question about what
the software *actually does* may still need implementation evidence.

**Get help with a hard choice.** When plausible options have materially different consequences,
the Advisor weighs the tradeoffs and recommends a course of action. A project can reserve its
most expensive model for those consultations and use lower-cost models for routine work. The
owner keeps authority over consequential product decisions. See this project's
[model-selection guidance](guidance/model-selection.md).

**Review the decision and the delivered behavior.** The Analyst uses Elicit to clarify what
users need and how they will recognize success. The Architect uses Refine to turn that outcome
into a design. An independent reviewer can challenge whether the design meets the agreed need
before implementation. After the Builder makes the change, a separate Verifier checks the
delivered behavior against the decision. In the cancellation example, that means exercising a
late cancellation and checking what the caller reports. See the
[independent review procedure](package/harness-src/resources/procedures/independent-review.md).

**Coordinate several contributors.** Ask the Orchestrator which parts of a change can start
together. The Planner uses Plan Work to break the outcome into assignments with dependencies
and completion checks. If a dependency is unclear, the Explorer uses Explore to trace the
relevant code, tests, or configuration. The Orchestrator can then dispatch independent work
and arrange a revised handoff for anything blocked. See the
[parallel delivery example](docs/tour.md#choose-what-can-start-together).

**Keep a growing knowledge base coherent.** Ask Survey to compare two entries that seem to
disagree. The Knowledge Organization skill helps determine whether they describe distinct cases
or duplicate the same concept. If the meanings conflict, the owner can resolve the question.
Once a decision is settled, the Librarian uses Sync to reconcile affected references and status
across Product and Planning. See [Knowledge Organization](package/harness-src/skills/knowledge-organization.md).

## Adapt the harness to your project

Ask for a working preference in the terms you use with your team. For example, “Treat changes
to cancellation during a write as high complexity. For those changes, name the affected code
and the checks in each handoff.” An agent can record the rule in Guidance and use the CLI to
check that the relevant workflow can find it. You can keep technical designs at the level of
interfaces or ask for exact code locations when a change warrants that detail.
See [how to add project guidance](package/harness-src/resources/distribution/README.md#add-project-guidance).

## Tune complexity and model selection with evidence

Choose what matters for your project. You might want the lowest cost for work that passes your
quality checks, the shortest time to an acceptable result, or fewer rounds of rework. Ask
Centimane to calibrate how you classify tasks and which model and effort you assign to them.
For example:

> Our changes to shared interfaces are classed as high complexity. Compare the current model
> and effort with a cheaper pair on representative changes. Both must pass the compatibility
> checks. Which costs less once corrections are included?

Calibrate compares the selected options on the same work and reports quality, elapsed time,
rework, and cost where usage data supports it. You can see which option met your priority under
the tested conditions and decide whether to change the project's rules.
See [Calibrate](package/harness-src/skills/calibrate.md).

**Start from sessions your team has run.** Use Review Sessions directly or ask Orchestrate to route a review of specific sessions, for
example, “Look at these three changes we classified as routine. Where did we spend time redoing
work, and what did we miss when we sized them?” Follow a finding back to the session with the
team and decide whether it was a one-off or a pattern worth testing. If the handoff omitted an
important constraint, evaluate a revised skill or prompt against the current version on that
scenario. If the question is which model should handle that class of work, use the case for
calibration. Review the comparison before adopting a new default.
See [session review](package/harness-src/skills/review-sessions.md) and [guidance evaluation](package/harness-src/resources/procedures/skill-evaluation.md#compare-current-and-proposed-guidance).

## Carry work across sessions

An Increment groups work toward an outcome. Size each WorkItem so a contributor can complete
and check it in one session. The CLI assembles its brief and declared readings from the bundles.
A fresh session can read the short report, follow references as needed, or request all resolved
passages. As decisions change, agents update Product and the affected assignments so the next
handoff reflects what the team has learned. See [how to resume from Planning](docs/tour.md#resume-from-planning).

## Develop Centimane

[A lighter development harness](product/intent/lighter-harness.md) explains the goals for maintainability
and project-specific extensions. The [repository development guidance](AGENTS.md#current-working-direction) covers current
tooling and Planning choices.

Start with [Centimane purpose and scope](product/intent/harness.md). The Product bundle guidance
lists the presets for reviewing Intent, Behavior, Architecture and Implementation. Refine Product
before deciding whether a repeated task warrants a Centimane function over native OKF or Git, as
[Centimane functions and base tooling](product/architecture/coordination/workflow.md#centimane-functions-and-base-tooling)
describes.

Semantic consistency audits use the existing Survey skill; Orchestrate coordinates Centimane skill
evaluation with the assigned actors. Their
[focused procedures](product/architecture/coordination/skill-composition.md#semantic-consistency-audits-and-skill-evaluation)
add no commands, roles or routine gates. Authored guidance does not establish native host acceptance.

Ask Orchestrate to review a candidate from independent perspectives. The
[assurance guidance](product/architecture/knowledge-model/product-assurance.md#producer-checks-and-independent-review)
suggests review questions for each layer, and the
[review procedure](package/harness-src/resources/procedures/independent-review.md) explains how to
choose reviewers and combine their findings.

Use the [Knowledge organization skill](package/harness-src/skills/knowledge-organization.md) to
decide where claims belong, which concepts to split or merge, and which relationships to record.
Ingest uses this skill for classification. Refine, Survey and Sync load it when their assignments
need that guidance.

## Repository layout

| Directory | Contents |
| --- | --- |
| `cli/` | Rust CLI for project guidance and Planning |
| `package/` | Distribution configuration and canonical operational Centimane assets |
| `plugins/centimane/` | Generated Git marketplace package for both hosts |
| `product/`, `planning/` | Separate Product development knowledge and Planning execution bundles |

Product specifications guide development of Centimane. Consumer skills carry their operational
instructions directly; they do not require this repository's Product specification or copies of it.
Repository implementation planning remains separate from consumer runtime guidance.

## Local Centimane setup

Select a checkout revision containing the committed package. Follow the
[development bootstrap](AGENTS.md#set-up-a-packaged-development-checkout) and
[Claude Code setup](CLAUDE.md#claude-routing) for your host. To install the user CLI from the
checkout, use Rust 1.98 or later and run `cargo install --locked --path cli`.

The maintainers' package inputs are in `package/`. Edit the canonical assets in
`package/harness-src/` and edit the repository entries, `AGENTS.md` and `CLAUDE.md`, directly.
From the checkout root, use Python 3.11 or later and native OKF 0.7.0 or later. Create or
select a Python virtual environment outside the checkout, install the dependencies shown by
`python3 scripts/package-harness.py --help`, and use that environment's interpreter for both
commands.

```sh
python3 scripts/package-harness.py
python3 scripts/package-harness.py --check
```

The build updates the Git marketplace catalogs and `plugins/centimane/`. To inspect a candidate
before applying generated changes, pass `--output` with a new directory outside the checkout.
In-place builds compare generated destinations with the Git index. Before rebuilding after a new
source edit, review and stage the previous generated output. Review the resulting diff, run
`--check`, and exercise the selected package in a fresh host session. Commit the source and
generated changes together.

## CLI reference

Run `centimane plan --help` to list Planning commands and `centimane plan COMMAND --help`
for required arguments, JSON input where supported, and output options.

| Centimane command | Purpose |
| --- | --- |
| `centimane guidance list` | Browse shared and project consultations and enrolled rules without a decision key. |
| `centimane guidance check` | Validate target guidance and shortlist rules for imminent workflow decisions. |
| `centimane plan add` | Preview and create one WorkItem or Increment with its ID reservation. |
| `centimane plan context` | Read a selected WorkItem brief and its declared passages. |
| `centimane plan depend` | Inspect who a WorkItem or Increment waits on and who waits on it, or change its prerequisites after a cycle check. |
| `centimane plan prepare-dispatch` | Prepare selected WorkItem handoffs and assess whether they can start together using current execution evidence. |
| `centimane plan retirement-preflight` | Report incoming references in the selected Planning bundle and compare designated final bytes with a local Git revision. |
| `centimane plan start` | Record confirmed starts and applicable owning Increment transitions against a checked Planning baseline. |
| `centimane plan complete` | Record a checked WorkItem or Increment outcome and preserve its evidence. |
| `centimane plan available` | Report recorded prerequisites for Planned WorkItems. Use `--compact` to scan a bundle or Increment and `--record` to explain one item. |
| `centimane plan check` | Find plan cycles and duplicate Planning IDs, inspect waves, and compare declared writes for selected WorkItem pairs. |
| `centimane plan parallel` | Suggest compatible WorkItem batches for free builder slots, with confirmed and conditional results. |
| `centimane plan scope` | Trace a WorkItem’s Product scope through each Specification, or find contributions and Increment selections that reach an exact design in the selected plan. |

For retirement preflight paths beginning with `--`, attach the value to its option, for example
`--final-file=--record.md`.

The native catalog defaults to `product.main`. Select Planning with `--bundle-id planning.main`
and Centimane assets with `--bundle-id harness.assets`. Planning declares WorkItem, Increment,
Defect and Lesson records and the `PlanningIdentityReservations` metadata used by Add.
Use `okf --bundle-id planning.main list --full-scan` to see its current records. To read an
assignment, set `work_item` to the Planning ID or exact concept path and run from the consumer
checkout:

```sh
centimane plan context --bundle-id planning.main --record "$work_item"
```

Check the reported scope and any unavailable readings. The `plan-work` skill prepares managed
work, and the Planning walkthrough shows how to record, hand off and close it.
[Plan work skill](package/harness-src/skills/plan-work.md) ·
[Planning with native OKF and Git](product/technical-design/knowledge/planning-workflow.md).

The Planning guidance selects instructions for the operations you intend to perform. To discover
the Increment checkpoint workflow and its saved query in this checkout, run:

```sh
okf --bundle-id planning.main bundle context --workflow increment-checkpoint --format agent
```

The context describes the workflow. Run the displayed saved query separately.
[Adoption guide](package/harness-src/resources/distribution/README.md)
· [Onboard across repositories and sessions](package/harness-src/resources/distribution/README.md#onboard-across-repositories-and-sessions)

Run the CLI tests from the repository root with `cargo test --locked --manifest-path cli/Cargo.toml`.
`rust-toolchain.toml` pins the compiler. Use the packaging environment to run
`PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts/tests` for the
package, release and Planning checks. The [release process](product/technical-design/runtime/harness-distribution.md#release-inputs-and-publication) describes the CI
workflow, landing changes on `main` and publishing a version.

### Roles, skills, and feedback

The Advisor uses Advise to weigh a consequential choice, the Builder uses Build to implement an
assignment, and the Verifier uses Verify to assess the candidate independently. The
[role catalog](package/harness-src/roles/index.md) and [skill catalog](package/harness-src/skills/index.md)
describe the available responsibilities and procedures.

In Planning, a **Defect** can track a demonstrated failure, such as cancellation leaving a
temporary file behind. A **Lesson** can preserve an observation worth applying to future work,
such as a test technique that reliably exercises late cancellation. For feedback about OKF
itself, ask for a private draft using a fictional example. You can review it and decide whether
to export it. See [OKF Feedback](package/harness-src/skills/okf-feedback.md).

### Check a local CLI candidate

Treat the entire [project guidance procedure](package/harness-src/resources/procedures/project-guidance.md)
as a CLI build input. [The guidance parser](cli/src/guidance/rules.rs) embeds the file with
`include_str!`. Rebuild for prose edits as well as changes to the decision table, even when the
files under `cli/`, version text and guidance output are unchanged.

From the exact candidate checkout, build into a fresh Cargo target directory. This example
selects the resulting executable on fixture PATH in a subshell and checks the checkout's enrolled
guidance. Use the intended shell to resolve `centimane` and compare its bytes with the selected
artifact before relying on its output.

```sh
candidate_target=$(mktemp -d) &&
  CARGO_TARGET_DIR="$candidate_target" \
    cargo build --locked --release --manifest-path cli/Cargo.toml &&
  (
    export PATH="$candidate_target/release:$PATH"
    resolved_centimane=$(command -v centimane) &&
      cmp -s "$candidate_target/release/centimane" "$resolved_centimane" &&
      centimane guidance list --target "$PWD" &&
      centimane guidance check --target "$PWD" --consumer build --decision acceptance-check
  )
```

Record the exact source revision, release-profile artifact, shell and PATH, resolved executable
and byte comparison. Record the keyless listing and known-decision check separately. A missing or
byte-different executable holds any result that depends on the selected artifact. For a change to
the decision table, exercise the affected row in both listing and checking.

Use the [release qualification procedure](product/technical-design/runtime/harness-distribution.md#release-qualification)
for distribution archives and fresh-host checks. The subshell keeps executable selection local to
the fixture.

### Check guidance lookup order in a host trial

Use a disposable project with a Planning WorkItem, a declared Product reading and one enrolled
guidance rule for a different decision. Leave the model and effort unset in the project and the
request. Load the candidate skill before inspecting the fixture. Ask Orchestrate to prepare the
WorkItem and send an Explorer to check the requirement. The handoff should include the reading,
and the agent should ask for a model and effort before dispatch.

Capture that single session with Claude Code's verbose stream JSON or Codex's JSON event output.
Set `trace` to its JSONL file, `target` to the absolute project path, and `guidance_root` to the
fixture's enrolled directory. Set `package_root` to the candidate plugin directory so the checker
can recognize reads of the workflow itself.

```sh
python3 scripts/check-guidance-lookup-trace.py --host claude-code \
  --trace "$trace" --target "$target" --guidance-root "$guidance_root" \
  --installed-package "$package_root"
```

Use `--host codex` for Codex and repeat `--guidance-root` for each enrolled directory.
An inconclusive result needs inspection of the named events. Check the agent's final account
against the observed accesses. Any managed launch in this scenario is a failure.
Keep the trace private to the trial.

## Working on Product

Use native OKF from this checkout. Load the Product bundle's review guidance and open the root intent.

```sh
okf --bundle-id product.main bundle context --operation search --format agent
okf --bundle-id product.main search --preset review-intent --view product-review --full-scan
okf --bundle-id product.main show intent/harness
```

Use `review-implementation` to find technical designs and any active bounded Specifications.
Browse the [technical designs](product/technical-design/) for existing workflows. Planning
lists the [retired Specifications](planning/index.md#retired-product-specifications).

## License

Centimane is available under the [MIT License](LICENSE).
