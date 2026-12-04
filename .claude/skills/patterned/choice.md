# Choice

A choice is one Markdown file. This file defines when to write a choice, its path, its parts and the rules for its texts.

## When to write a choice

A choice records a decision that no item covers yet. Write it at any point of a task:

1. A decision often comes up during the implementation. Mark it with a REVIEW marker, and list it as a candidate at the end of the task.
2. When the plan already shows the decision, propose the choice before you write the code.

The point in time is free. The review is fixed: each new or changed choice goes through "Gate" in [actions.md](actions.md).

<!-- NOTE: not sure about Gate yet -->

## Path and id

1. A choice is `library/choices/<topic>/<name>.md` in this skill folder.
2. A choice in a group adds the group folder: `<topic>/<group>/<name>.md`.
3. The name ends with a hyphen and the ecosystem, for example `terse-docs-rust`. A choice with the ecosystem `any` has no suffix, for example `writing-style/ste`.
4. The id is the path below the topic folder, without `.md`: `terse-docs-rust`, `writing-style/ste`. The id is also the key in `patterned.toml`. A rename is a new choice, so choose the name and the group when you create the choice.
5. Folder and file names are kebab-case.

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

## Parts, in order

1. **Frontmatter**, YAML, as [frontmatter.md](frontmatter.md) defines.
2. **Title**, the H1 heading.
3. **Intro**, the first block after the title: a flat numbered list where each item is one paragraph. Each item becomes one bullet of the rules.
4. **Detail**, optional: all blocks after the intro, up to the first reserved section. A choice without `checked-by` states what a reviewer looks for.
5. **Reserved sections**, optional, as H2 headings in this order, each at most once and each with text. After the first reserved section, each H1 or H2 heading is a reserved section.
   1. `## Rationale`: the reason for the choice. Its first sentence is the reviewability anchor: what a reviewer can rely on in each project that applies the choice. When the choice has `checked-by`, the anchor also states what the check enforces.
   2. `## Misapplications`: applications of the whole choice in a context where it does not fit. Give each one in one sentence, with its reason and the item to use instead, if one exists. A wrong application of a single rule is no misapplication: make that rule more precise. Write the section only when a misapplication is likely, and neither the description nor the knowledge of the model prevents it.
   3. `## Setup`: the actions that a project does once to adopt the choice. Write it only when such an action exists.
   4. `## Teardown`: the actions that undo the setup. Write it only when the setup leaves something to undo.
   5. `## Changelog`: one H3 heading for each version that needs a changelog text. The heading is the version number, and the numbers ascend from 2 to `version`. Write a changelog text only when a project that applied the old version must react to these changes.

Each link is an absolute URL, because the generator moves the texts to other folders. An HTML comment is for people, and the generated files do not contain it.

## Executable example

Follow "Executable example" in [frontmatter.md](frontmatter.md).

## Texts

1. Write only what adds value beyond the knowledge of the model.
2. A topic file shows the bullets of a choice in one section, under a heading with its title and its id. A bullet can thus refer to the title and to the bullets before it.
3. State the target behavior. A ban is valid only as a hard guardrail, and then it comes together with the target behavior.
