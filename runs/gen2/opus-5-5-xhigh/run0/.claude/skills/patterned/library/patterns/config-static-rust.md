---
authors:
  - Joern Barthel
contexts: [fintech]
description: Holds the configuration of a Rust application in one `Config` of newtypes that a loader builds once at the start, and gives each subsystem its own `Config` with copies of its values. Choose it when a Rust application reads its configuration only at the start.
ecosystem: rust
example: style-transfer
version: 1
---

# Static config

1. Put each value that the application reads only at the start into `Config`. A value that changes at runtime, for example a feature flag, stays out of `Config`.
2. Make a value that the loader does not set a constant of the subsystem, not a field of a `Config`.
3. Express each invariant of a value in its newtype. `load` builds such a newtype only through the check of its invariant, and returns an error when a required value is absent.
4. In `From` of the `Config` of a subsystem, take an optional value with `unwrap_or_default()` when the subsystem needs the value. Keep the `Option` when the subsystem can work without it.

## Invariant

Outside tests, only `Config::load` builds `Config`, once at the start, and no code changes it.

## Review

1. The kind of each field of `Config`: required or optional. A required field stops the start in each environment without the value.
2. Each default of a newtype.
3. Each invariant that a newtype checks.

## Rationale

In each project, a reviewer finds the configuration in one type, `Config`, and the default and the invariants of each value in its newtype. Each subsystem states in its `Config` the values that it needs. The `Config` of a subsystem owns its values, because the application reads its configuration only once, so the copies cost nothing. A test builds each `Config` with `Default`, without a loader and without a lifetime. No test value reaches the application, because the `Default` of a `Config` and of a required value exists only in tests.
