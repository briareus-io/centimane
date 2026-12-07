---
type: Principle
title: Architecture and Implementation
description: >-
  Record design-shaping technology choices and shared guarantees in Architecture and map
  their implementation to code and configuration in a TechnicalDesign.
refinement: Sketched
layer: Architecture
status: draft
---
# Architecture and Implementation

Use Architecture to capture decisions that another component, consumer or replacement implementation
must honor. When a technology, runtime, framework or protocol shapes the design, name it and explain
the reason for the choice and what depends on it. An Option can own a choice when it belongs to a
Dimension. A Contract can specify exact names, meanings and bounds when parties rely on them.

In the Implementation layer, use a TechnicalDesign to explain how the agreed implementation fulfills
those decisions. Identify the relevant repositories, packages, modules, source interfaces and
configuration. If a change to the implementation would alter an architectural constraint or
guarantee, refine the affected Architecture concept before carrying the change into the
implementation target.

## Workflow placement

When proposing to place a new workflow in an existing component, explain how it fits that
component's responsibility and compare the nearest credible placement. Walk a representative request
through the public entry point for each option. Identify what the caller must know to invoke or
route the request and what the receiving component must know to carry it out. Record the placement
decision and the reason that makes it preferable under the applicable constraints.

## Placement examples

| Scenario | Architecture | Implementation |
| --- | --- | --- |
| Supervision and recovery | Each import job runs under a supervisor. The supervisor owns restart decisions and isolates each job failure from sibling jobs. | The supervisor module, child specifications and restart settings that implement the recovery policy. |
| Event delivery | Consumers can receive an event more than once. Every delivery of the same event carries the same `event_id` so consumers can deduplicate it. | The schema file, package that assigns event IDs and transaction that records a processed ID together with the consumer's update. |
| Shared runtime | Extensions run on the JVM because the host loads them in-process through an existing Java interface. The requirement applies to every extension provider. | The package that defines the interface, the loader class and the build configuration that produces a compatible artifact. |
| Public protocol | A successful cancellation acknowledgment guarantees that processing has stopped. Clients can then release reserved resources. | The endpoint handler, the worker call that confirms termination and the test that checks acknowledgment timing. |
| Data ownership | The ledger service is the sole writer of ledger entries. Reporting reads a projection that can lag behind committed entries. | The repository with the projection worker, the tables it updates and the polling interval setting. |
