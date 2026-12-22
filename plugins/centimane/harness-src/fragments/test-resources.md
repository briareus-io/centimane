---
type: Fragment
title: Resource limits for checks
description: Keep timing investigations from disrupting the development machine.
sources:
- id: procedure-validation
  resource: okf://harness.assets/resources/procedures/validation.md
---
Obtain explicit owner authorization before generating artificial system-wide load or saturating a
development machine. For timing failures, prefer a controlled delay, a test hook or an isolated
fixture. A separate checkout still shares the machine.
