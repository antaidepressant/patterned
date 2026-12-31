# The library

How to add, change and delete an item of the library. The library is the source in this repository: `.claude/skills/patterned/library/`. Each new or changed item file goes through "Gate" in `SKILL.md` of the skill `patterned`. The user commits all changes.

## Add a library item

1. Write the item in `library/choices/`, `library/patterns/` or `library/layers/` of the skill folder. It follows `items.md` and the file of its kind: `choices.md`, `patterns.md` or `layers.md`. Make the texts general, so that they name no path and no term of a project. Done when each part of the format has a decided value or is left out on purpose.
2. For a choice with a topic that the library does not have, tell the user that the `Topic` enum in `format/src/topic.rs` needs a variant with its name and its globs.
3. When the item has the key `example`, write its executable example as `examples.md` describes. Done when `mise run check/examples/<ecosystem>` and `mise run test/examples/<ecosystem>` pass, for example `mise run check/examples/rust`.
4. Run `cargo run -p patterned -- sync`, then `cargo run -p patterned -- check`. The build checks the format of each item file, and `sync` adds the item to the index `index.md` of the skill. Done when both pass.
5. Go through the gate.

## Change a library item

1. Change its file in `library/`. `items.md` gives the rule for the version.
2. When the item has the key `example`, change the executable example, and run the mise tasks of step 3 of "Add a library item".
3. Run `cargo run -p patterned -- sync`, then `cargo run -p patterned -- check`. Done when both pass.
4. Go through the gate.

## Delete a library item

1. Delete its file in `library/`.
2. When the item has the key `example`, delete its executable example, and delete its path from `members` in the `Cargo.toml` of its workspace.
3. Run `cargo run -p patterned -- sync`, then `cargo run -p patterned -- check`. Done when both pass. In each project, the next `sync` deletes the item file and the example. Its teardown text waits for #12.
