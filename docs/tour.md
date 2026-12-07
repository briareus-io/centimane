# Follow a feature from request to closure

Imagine someone using your software asks, “Can I cancel a long-running operation?” This browser
tour follows that hypothetical request through Product and Planning. The links open the guidance
and specifications Centimane uses in its own repository.

## Elicit the outcome

Ask what the person needs to happen when they cancel. Suppose they explain that they want to stop
waiting and keep their original file safe. That gives the team an intent. Whether to keep partial
output is still an open question for the owner.

## Refine the product knowledge

Suppose the owner decides that cancelling should discard partial output. The Product bundle can
now connect four decisions that someone implementing the change will need.

| Layer | Decision for this feature |
| --- | --- |
| Intent | Let people stop an operation they no longer need while protecting their original file. |
| Behavior | Cancelling leaves the original intact and discards partial output. |
| Architecture | The worker owns temporary output. The caller can request cancellation. |
| Technical design | Write to a temporary file. Delete it on cancellation and rename it on success. |

Start with the decisions the next change depends on. Centimane describes this principle in
[Refine what’s needed next](../product/intent/principles/refine-whats-needed-next.md).

## Plan the handoff

Suppose one contributor owns the worker and another owns the caller. Record the assignments in
Planning and point them to the Product design for cancellation. The caller's contributor can
recover the agreed interface in a fresh session. Both contributors can find the same behavior
when deciding what to test. See [Assign, hand off and resume](../product/technical-design/knowledge/planning-workflow.md#assign-hand-off-and-resume).

If the project uses Guidance, the agent coordinating the work can consult the repository's rules
when choosing a model for each assignment. Centimane's own checkout has examples for
[task complexity](../guidance/task-complexity.md) and [model selection](../guidance/model-selection.md).

You can ask for a different level of detail in Product and Planning. For example:

> Keep the cancellation design focused on the caller and worker interfaces. In each WorkItem
> that touches cleanup, name the function to change and the test that demonstrates safe cleanup.

For a recurring preference, ask the agent to capture it in Guidance and check its enrollment.
The CLI identifies rules for the workflow decision. The agent reads the applicable rule and
applies it when writing the design or preparing the handoff. Inspecting the next handoff lets
you see whether it contains the detail you asked for.

### Choose what can start together

Suppose the Planner has identified three WorkItems: implement cleanup in the worker, add tracing for
cancellation in that same worker, and display the outcome in the caller. Ask the Orchestrator,
“Which can we start together, and what would block the rest?”

The two worker items both declare changes to the same file. The caller item declares separate
files and appears ready. Before assigning it, the Orchestrator asks the Explorer to trace how
the caller learns that a write finished. The Explorer finds that the existing interface reports
only that the worker stopped. The caller needs a way to distinguish cancellation from success.

The Architect can refine that interface with the agreed behavior in view. The Planner records
the caller's prerequisite and splits out its display tests, which can use a simulated result.
The Orchestrator can now dispatch the worker change and the display tests together, then hand off
caller integration once the worker exposes the result. The remaining worker edit waits until
the shared file is free. The revised plan gives the next session both the order and its reason.

## Execute and check the change

Implement the worker and caller changes. Cancel an operation partway through and inspect both
the original file and the output directory. Now suppose testing exposes a case the team never
settled: what should the caller report if cancellation arrives just after the worker has
published the result?

## Sync the docs

Take that question to the owner. Suppose they decide that a published result counts as success.
Suppose only the worker's test records that answer. The next agent could follow the caller's
original brief, report “cancelled,” and invite the user to retry an operation that already
succeeded.

Sync carries the decision to the places that next agent will read. Record the late-cancellation
rule in Product behavior and explain in the design when the result becomes final. Trace the
Planning references to both assignments. Record what the worker test actually verified, then
revise the caller's open item to require reporting success in this case. The handoff now tells
the next contributor exactly which behavior still needs implementation and verification.
See [Trace the effect of a change](../package/harness-src/skills/sync.md#trace-the-effect).

## Resume from Planning

Suppose one session finishes the worker change and another will pick up the caller. Record the
worker outcome and the revised cancellation decision before handing off. Size the caller's item
around one observable result: it reports success when cancellation arrives after publication.
That gives the next session a clear place to stop and check its work.

In the project checkout, substitute the registered Planning bundle ID and the saved record IDs:

```sh
centimane plan available --bundle-id BUNDLE_ID --increment INCREMENT_ID --compact
centimane plan context --bundle-id BUNDLE_ID --record WORK_ITEM_ID
```

The first command shows prerequisite status for planned items in the Increment. After selecting
an item and checking who owns it, use the second command to assemble its context. The default
report includes the brief and short passages, with commands to open deferred readings. Add
`--full` to see every resolved passage together. Check any reported missing reading before
relying on the handoff. When preparing an item, declare the readings its next contributor needs.

The same handoff works during a long run. If your host supports a hook after context compaction,
you can configure it to reload the active item's context using its saved IDs. Resume that item
from its recorded state. Once it is complete, consult the Increment for the next one. Keeping
decisions, progress, and dependencies current gives that hook something useful to recover.

## Close the work

Record which checks passed and the revision that contains the change. Once dependent work has
the evidence it needs, completed Planning records can be retired under the project's closure
procedure. The cancellation decision stays available in Product for the next feature that uses
the worker. See [Close](../package/harness-src/skills/close.md).

To try this with your own software, [start with what you know about your project](getting-started.md).
