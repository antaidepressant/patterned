# Layers

A layer is an item, as [items.md](items.md) defines it: a part of the code with a fixed place in the dependency graph. A layer has a plural name, for example `clients-rust`.

## When to write a layer

Structure the code or the plan roughly through patterns and layers. Each part that no pattern or layer covers is a candidate for a new item. Do this at any point of a task: before the code, after the code, or in an existing project.

The point in time is free. The review is fixed: each new or changed layer goes through "Gate" in [actions.md](actions.md).

## Path and id

1. A layer is `library/layers/<name>.md` in this skill folder.
2. The id is the name, without `.md`: `clients-rust`. The id is also an entry of the list `layers` in `patterned.toml`.
3. A layer has no topic and no group.

## Open (v1/06)

1. A key for the place of the layer, so that a generated check can read it.
2. The dependencies on external crates, for example through `wrappers` of `cargo deny`.
