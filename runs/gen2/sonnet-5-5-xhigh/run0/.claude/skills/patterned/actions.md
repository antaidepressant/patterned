<!-- NOTE: standin until the CLI is done -->

# Actions

Each section is one action on the items of the project. Each new or changed item file goes through the gate. The user commits all changes.

## Gate

Show the whole item file to the user, and ask them to accept it. Apply each correction, and show the file again. Done when the user accepts or rejects the item.

## Create

The project gets an item.

### Library item

1. Add the id to the list of its kind in `patterned.toml`: `choices`, `patterns` or `layers`. When the file or the list is missing, create it first, for example with `patterns = []`.
2. When the item has a `## Setup`, show the setup text to the user. After the user agrees, do its actions. Then put REVIEW markers as "Apply", step 7, describes.

### New item

Follow "Add a library item" in "Library". After the user accepts, do the steps of "Library item" for the new id.

## Read

To show the selection, read `patterned.toml`. To show an item, read its file. For a list of the library, use the index at the end of SKILL.md.

## Update

Follow "Change a library item" in "Library".

## Delete

The project drops an item.

1. Delete the id from `patterned.toml`.
2. When the item has a `## Teardown`, show the teardown text to the user. After the user agrees, do its actions.

## Library

Only in the patterned repository (its `Cargo.toml` has `name = "patterned"`). In another project, a change to the library is a pull request to patterned, and patterned has no public repository yet: tell the user.

### Add a library item

1. Write the item in `library/choices/`, `library/patterns/` or `library/layers/` of this skill folder. It follows [items.md](items.md) and the file of its kind: [choices.md](choices.md), [patterns.md](patterns.md) or [layers.md](layers.md). Make the texts general, so that they name no path and no term of the project. Done when each part of the format has a decided value or is left out on purpose.
2. For a choice with a topic that the library does not have, tell the user that the `Topic` enum in `src/items/topic.rs` needs a variant with its globs and its intro.
3. When the item has the key `example`, write its executable example as [examples.md](examples.md) describes. Done when `mise run examples/<ecosystem>` passes, for example `mise run examples/rust`.
4. Go through the gate.
5. After the user accepts, add the entry of the item to the index at the end of SKILL.md.
6. Run `cargo build`: `build.rs` checks the format of each library item. Done when the build passes.

### Change a library item

Change its file in `library/` of this skill folder, and go through the gate. [items.md](items.md) gives the version rule. Update its entry in the index at the end of SKILL.md. When the item has the key `example`, update the executable example, and run `mise run examples/<ecosystem>`. Run `cargo build`. Done when both pass.

### Delete a library item

1. Delete its file in `library/` of this skill folder.
2. When the item has the key `example`, delete its executable example, and delete its path from `members` in the `Cargo.toml` of its workspace.
3. Delete its entry in the index at the end of SKILL.md.
4. Run `cargo build`. Done when the build passes.

<!-- Throwaway: the stand-in for the topic files of the CLI in the static phase (ADR 0004). When `sync` writes the topic files and the skill (patterned ticket cli/11), delete this section and step 1 of "Before a change" in SKILL.md. -->

## Apply

1. Read `patterned.toml`. When it is missing or empty, no item is selected, and this action is done.
2. For each selected id, decide from its index entry or its frontmatter whether the item fits the task.
3. Read the whole file of each item that fits. When the item has `example: style-transfer`, also read its executable example, at the path that [examples.md](examples.md) gives.
4. Follow the intro of each item that you read as a rule. Use its detail and its rationale for the cases that the rule does not decide.
5. At each HINT place of an executable example, act by the kind of the part that the HINT marks. Copy no HINT and no REVIEW marker of the example into the application.
   1. A part that the item does not define: use the choice of the project, or plain Rust when the project has no such choice.
   2. A part that only the executable example has: leave it out.
   3. A part of the item that the executable example does not use: keep it.
6. A `#[cfg(feature = "hint-<crate>")]` or `#[cfg_attr(feature = "hint-<crate>", …)]` only marks a part of an integration in an executable example. Never copy the gate into the application. When the project uses the crate that names the feature, keep the part, and add each other crate of the feature. When the project does not use that crate, delete the part. Keep a gate, as `feature = "<crate>"`, only in a crate that must build with and without the integration. An example is a shared domain crate for a server and a WebAssembly target.
7. For a pattern or a layer, put a REVIEW marker at the start of each part of the application that its `## Review` lists. A REVIEW marker is a comment `REVIEW <n>: <one-sentence summary>` in the comment syntax of the file, for example `// REVIEW 3: …` in Rust or `<!-- REVIEW 3: … -->` in Markdown. `<n>` is 1 plus the highest marker number in the project.
8. Two selected items can contradict each other for the task. Then follow the rule of the project that decides the conflict, for example in `CLAUDE.md`. When the project has no such rule, tell the user, and name both rules. After the user decides, record the decision as a rule of the project. The library does not reconcile items.

Done when each selected item is read or ruled out for the task.
