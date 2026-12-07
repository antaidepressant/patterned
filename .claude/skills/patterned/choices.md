# Choices

A choice is an item, as [items.md](items.md) defines it: a convention that a project can select, for example a tool or a rule of code style.

## When to write a choice

A choice records a decision that no item covers yet. Write it at any point of a task:

1. A decision often comes up during the implementation. Mark it with a REVIEW marker, and list it as a candidate at the end of the task.
2. When the plan already shows the decision, propose the choice before you write the code.

The point in time is free. The review is fixed: each new or changed choice goes through "Gate" in [actions.md](actions.md).

<!-- NOTE: not sure about Gate yet -->

## Path and id

1. A choice is `library/choices/<topic>/<name>.md` in this skill folder.
2. A choice in a group adds the group folder: `<topic>/<group>/<name>.md`.
3. The id is the path below the topic folder, without `.md`: `terse-docs-rust`, `writing-style/ste`. The id is also the key in `patterned.toml`. The group is part of the id, so a change of the group is a rename, as "Name" in [items.md](items.md) defines.

### Topic

Use a topic folder that exists in the library. A new topic is a new folder.

### Group

A group holds alternatives, and a project selects at most one choice from it. Use a group only when a project can select another choice instead, for example `mod-files/self-named-rust`: a project can put each module with submodules into a `mod.rs` file instead. A group with one choice is valid.

## Example

```markdown
---
authors:
  - Ada Lovelace
checked-by:
  - clippy::unwrap_used
contexts: [cli]
description: Replaces `unwrap()` with `expect()` outside tests, so that each panic states its reason. Choose it for an application whose panics reach users or logs.
ecosystem: rust
version: 1
---

# Expect over unwrap

1. Call `expect("<reason>")` in place of `unwrap()` outside tests.
2. State in the reason why the value is always present.

<!-- A comment is for humans only. Generated files do not contain it. -->

## Rationale

A panic message that states the broken assumption leads to the cause faster than a line number.

## Setup

Add `unwrap_used = "deny"` to `[lints.clippy]` in `Cargo.toml`, and `allow-unwrap-in-tests = true` to `clippy.toml`. Replace each `unwrap()` outside tests.

## Teardown

Delete `unwrap_used` from `[lints.clippy]` and `allow-unwrap-in-tests` from `clippy.toml`.
```
