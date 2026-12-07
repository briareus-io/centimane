---
type: Guidance
title: Investigation procedure
description: Trace behavior and distinguish competing causal explanations with bounded evidence.
---
# Investigation procedure

Use this procedure when the assignment needs a causal explanation of behavior. Bound the question by
the observed symptom, expected behavior and relevant configuration, input and revision. Identify
where the expectation comes from; if it is unclear or contradictory, report that gap rather than
assuming the implementation defines it. A request to explain behavior may have no defect.

## Trace and discriminate

Develop plausible competing hypotheses before settling on a cause. Follow the relevant path from
entry through the decision that selects behavior, its effect on state or output, and the observer
that reports it. Follow callers, configuration and dependencies where they could change that path;
mark boundaries that were not examined. A log, test assertion or UI is an observer, and can itself
misrepresent or miss the underlying effect.

Choose an observation that would differ between hypotheses. For example, a missing notification
could result from a filter rejecting an event, delivery failing, or the display hiding a delivered
notification. Inspecting the filter alone cannot distinguish the latter two. Trace the event and
selected configuration to the delivery boundary, then compare delivery evidence with the display's
input. A bounded probe with a known matching event can distinguish a filter decision from an absent
input, provided the probe reaches the same relevant path. Stop expanding the investigation when the
available evidence answers the question at the requested scope; if it cannot discriminate, retain
the alternatives and say what observation would.

**Hypothetical, unexecuted example:** A notification should appear for a matching event. Suppose a
probe follows one event under the reported configuration, and its identifiers connect the filter,
delivery and display observations. The table illustrates how those observations would distinguish
explanations; it is not evidence that any particular system was run.

| Hypothesis | Distinguishing observation | What would remain unestablished |
| --- | --- | --- |
| Filter rejects the event | The event reaches the filter and is rejected under the selected rule. | Why the rule or event has that value; behavior for other events. |
| Delivery fails | The filter accepts the event, but delivery records a failure for it. | Whether display would render a successfully delivered event; other delivery attempts. |
| Display hides delivered content | Delivery and display input both contain the event, but the display omits it. | The cause of the omission or behavior in other clients. |

If only filter acceptance were observed, delivery failure and display omission would remain
possible. A missing delivery record alone is ambiguous until the observation channel and its scope
are known to capture the relevant event. Report the supported conclusion with those limits, rather
than selecting a cause merely because it seems likely.

## Evidence and handoff

Separate what source inspection predicts from what actually executed. Identify source locations and
revision, inputs and configuration, probe method and observed result; do not describe an unexecuted
path as an observation. Explain the supported mechanism, alternatives still possible, affected
consumers and material limits, including unavailable evidence or differences between the probe and
the reported setting. Hand implementation repairs to Builder and durable Product meaning gaps to the
responsible Product writer. Investigation alone neither changes authority nor supplies an
independent verification result.
