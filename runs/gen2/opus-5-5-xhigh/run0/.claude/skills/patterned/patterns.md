# Patterns

A pattern is an item, as [items.md](items.md) defines it: types and a filesystem layout for a recurring problem. A pattern has a singular name, for example `adapter-rust`.

## When to write a pattern

Structure the code or the plan roughly through patterns and layers. Each part that no pattern or layer covers is a candidate for a new item. Do this at any point of a task: before the code, after the code, or in an existing project.

The point in time is free. The review is fixed: each new or changed pattern goes through "Gate" in [actions.md](actions.md).

## Path and id

1. A pattern is `library/patterns/<name>.md` in this skill folder.
2. The id is the name, without `.md`: `adapter-rust`. The id is also an entry of the list `patterns` in `patterned.toml`.
3. A pattern has no topic and no group.
