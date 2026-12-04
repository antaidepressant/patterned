---
name: patterned
description: Records the conventions of a project as patterned items, and selects items for the project. Use when the user states a convention that holds beyond the current change ("always", "never", a review comment that states a rule, "make this a rule"), asks which item fits a convention, or asks to add, remove or change an item. Prefer it to a memory when the convention is about the code or the workflow of the repository.
---

# patterned items

An item is a convention in one Markdown file. A choice is the only kind of item so far.

1. *Library:* `library/choices/` in this skill folder. The index at the end of this file lists it.
2. *Selection:* `patterned.toml` at the root of the project, for example `choices = ["terse-docs-rust", "mod-files/self-named-rust"]`. An item is selected when its id is in this list.
3. *Paths:* the id leaves out the topic. The item `mod-files/self-named-rust` of the topic `code-style` is `library/choices/code-style/mod-files/self-named-rust.md`.

## Before a change

1. *Apply.* Read [actions.md](actions.md), and follow "Apply".
2. *Discover.* Compare the task with each item that the project does not select. When an item fits, propose it to the user. When the user accepts, add it as [actions.md](actions.md), "Create", describes. Done when each unselected item is proposed or ruled out.

## A stated convention

The user states a convention, or picks a candidate from the end-of-task list. Take one convention at a time through these steps.

1. *Classify.* A choice is a convention that a project can select, for example a tool or a rule of code style. A pattern defines types and a filesystem layout for a recurring problem. A layer is a part of the code with a fixed place in the dependency graph. For a pattern or a layer, tell the user that patterned does not support them yet (patterned ticket v1/06), and stop.
2. *Find.* Compare the convention with each index entry. Done when you know which item matches it, or that none does.
   1. The matching item is selected: tell the user, and stop.
   2. The matching item is not selected: propose it to the user. When the user accepts, add it as [actions.md](actions.md), "Create", describes.
   3. A selected item contradicts the convention: name that item, and offer to delete it or to update it as [actions.md](actions.md) describes.
   4. No item matches: create a new item as [actions.md](actions.md), "Create", describes.

## Other requests

To create, read, update or delete an item, or to change the library, read [actions.md](actions.md), and follow the section for the request.

## Index

The library, by topic. Each entry is an H4 heading with the id of the item, linked to the item file. The description of the item is below the heading.

### code-style

#### [`associated-functions-rust`](library/choices/code-style/associated-functions-rust.md)

Puts each Rust function into an impl of a type, so that a reviewer reads each function together with the state and the name of its type.

#### [`declaration-order-rust`](library/choices/code-style/declaration-order-rust.md)

Sorts the declarations of each Rust module by kind and then by name, so that each declaration has exactly one place.

#### [`mod-files/self-named-rust`](library/choices/code-style/mod-files/self-named-rust.md)

Puts each Rust module into `<name>.rs`, also when it has submodules, so that each file name is the name of its module.

### dependencies

#### [`dependency-declarations-rust`](library/choices/dependencies/dependency-declarations-rust.md)

Declares each Rust dependency where it is used, with the lowest version that the code needs. CI builds against the committed `Cargo.lock`, so that `Cargo.toml` holds the minimums, and `Cargo.lock` holds the concrete versions.

### docs

#### [`terse-docs-rust`](library/choices/docs/terse-docs-rust.md)

Keeps the Rust docs short and tested, and allows a plain comment only as a NOTE, a FIXME or a SAFETY comment, so that a reviewer finds a comment only where the code surprises.

#### [`writing-style/ste`](library/choices/docs/writing-style/ste.md)

Writes each text in ASD-STE100 Simplified Technical English, so that each sentence has one reading and each term has one meaning.

### process

#### [`a-levels`](library/choices/process/a-levels.md)

Labels each commit with the level of human attention in a Git trailer, so that a reviewer knows how much attention a change has received.

### testing

#### [`verbatim-tests-rust`](library/choices/testing/verbatim-tests-rust.md)

Shows the output of suitable Rust functions verbatim in doctests or unit tests, so that a reviewer sees what a function does before the reviewer reads its body.
