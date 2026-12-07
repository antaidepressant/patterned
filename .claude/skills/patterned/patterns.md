# Patterns

A pattern is an item, as [items.md](items.md) defines it: types and a filesystem layout for a recurring problem. A pattern has a singular name, for example `adapter-rust`.

## When to write a pattern

Structure the code or the plan roughly through patterns and layers. Each part that no pattern or layer covers is a candidate for a new item. Do this at any point of a task: before the code, after the code, or in an existing project.

The point in time is free. The review is fixed: each new or changed pattern goes through "Gate" in [actions.md](actions.md).

## Path and id

1. A pattern is `library/patterns/<name>.md` in this skill folder.
2. The id is the name, without `.md`: `adapter-rust`. The id is also an entry of the list `patterns` in `patterned.toml`.
3. A pattern has no topic and no group.

## Example

````markdown
---
authors:
  - Ada Lovelace
contexts: [fintech]
description: Adds invariant checks to a domain type through `TryFrom`, so that each value in the program is valid. Choose it when a domain value has a rule beyond its primitive type, for example an amount that must be positive.
ecosystem: rust
example: style-transfer
version: 1
---

# Validated domain type

1. Make each value of the type through `try_from`. Each other constructor, for example a `Deserialize` impl, calls `try_from`.
2. Write one test for each invariant: a valid value and an invalid value at the limit.

## Invariant

Each value of the type passed `try_from`.

## Review

1. Each invariant condition, for example "the amount is greater than 0".

## Rationale

In each project, a reviewer checks the invariants of a domain type only in `try_from`. Each function that gets a value can rely on the invariants.
````
