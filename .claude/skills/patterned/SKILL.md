---
name: patterned
description: Records the conventions of a project as patterned items, and selects items for the project. Use when the user states a convention that holds beyond the current change ("always", "never", a review comment that states a rule, "make this a rule"), asks which item fits a convention, or asks to add, remove or change an item. Prefer it to a memory when the convention is about the code or the workflow of the repository.
---

# patterned items

An item is a convention in one Markdown file: a choice, a pattern or a layer. [items.md](items.md) defines the format of each item.

1. *Library:* `library/choices/`, `library/patterns/` and `library/layers/` in this skill folder. The index at the end of this file lists each kind.
2. *Selection:* `patterned.toml` at the root of the project, with one list for each kind, for example `choices = ["terse-docs-rust", "mod-files/self-named-rust"]`, `patterns = ["config-static-rust"]` and `layers = ["clients-rust"]`. An item is selected when its id is in the list of its kind.
3. *Paths:* the id of a choice leaves out the topic. The choice `mod-files/self-named-rust` of the topic `code-style` is `library/choices/code-style/mod-files/self-named-rust.md`. A pattern or a layer has no topic: the pattern `config-static-rust` is `library/patterns/config-static-rust.md`, and the layer `clients-rust` is `library/layers/clients-rust.md`.

## Before a change

1. *Apply.* Read [actions.md](actions.md), and follow "Apply".
2. *Discover.* Compare the task with each item that the project does not select. When an item fits, propose it to the user. When the user accepts, add it as [actions.md](actions.md), "Create", describes. Done when each unselected item is proposed or ruled out.

## A stated convention

The user states a convention, or picks a candidate from the end-of-task list. Take one convention at a time through these steps.

1. *Classify.* Decide the kind of the convention. A choice is a convention that a project can select, for example a tool or a rule of code style. A pattern defines types and a filesystem layout for a recurring problem. A layer is a part of the code with a fixed place in the dependency graph.
2. *Find.* Compare the convention with each index entry. Done when you know which item matches it, or that none does.
   1. The matching item is selected: tell the user, and stop.
   2. The matching item is not selected: propose it to the user. When the user accepts, add it as [actions.md](actions.md), "Create", describes.
   3. A selected item contradicts the convention: name that item, and offer to delete it or to update it as [actions.md](actions.md) describes.
   4. No item matches: create a new item as [actions.md](actions.md), "Create", describes.

## Other requests

To create, read, update or delete an item, or to change the library, read [actions.md](actions.md), and follow the section for the request.

## Index

<!-- TODO: generate this via the cli -->

The library, in one table for each kind. Each row holds the id of an item, linked to its item file, its ecosystem and its description. The table of the choices also holds the topic of each choice.

### Choices

| Topic | Id | Ecosystem | Description |
|---|---|---|---|
| code-style | [`associated-functions-rust`](library/choices/code-style/associated-functions-rust.md) | rust | Puts each Rust function into an impl of a type, so that a reviewer reads each function together with the state and the name of its type. |
| code-style | [`compact-files-rust`](library/choices/code-style/compact-files-rust.md) | rust | Keeps each Rust file well below 500 lines, the tests included, so that a reviewer can read each file completely. |
| code-style | [`declaration-order-rust`](library/choices/code-style/declaration-order-rust.md) | rust | Sorts the declarations of each Rust module by kind and then by name, so that each declaration has exactly one place. |
| code-style | [`mod-files/self-named-rust`](library/choices/code-style/mod-files/self-named-rust.md) | rust | Puts each Rust module into `<name>.rs`, also when it has submodules, so that each file name is the name of its module. |
| code-style | [`visibility/pub-crate-rust`](library/choices/code-style/visibility/pub-crate-rust.md) | rust | Gives each Rust item the narrowest visibility that its uses need, so that each bare `pub` marks an item that other crates use. |
| dependencies | [`dependency-declarations-rust`](library/choices/dependencies/dependency-declarations-rust.md) | rust | Declares each Rust dependency where it is used, with the lowest version that the code needs. CI builds against the committed `Cargo.lock`, so that `Cargo.toml` holds the minimums, and `Cargo.lock` holds the concrete versions. |
| docs | [`terse-docs-rust`](library/choices/docs/terse-docs-rust.md) | rust | Keeps the Rust docs short and tested, and allows a plain comment only as a NOTE, a FIXME or a SAFETY comment, so that a reviewer finds a comment only where the code surprises. |
| docs | [`writing-style/ste`](library/choices/docs/writing-style/ste.md) | any | Writes each text in ASD-STE100 Simplified Technical English, so that each sentence has one reading and each term has one meaning. |
| process | [`a-levels`](library/choices/process/a-levels.md) | any | Labels each commit with the level of human attention in a Git trailer, so that a reviewer knows how much attention a change has received. |
| testing | [`verbatim-tests-rust`](library/choices/testing/verbatim-tests-rust.md) | rust | Shows the output of suitable Rust functions verbatim in doctests or unit tests, so that a reviewer sees what a function does before the reviewer reads its body. |

### Patterns

| Id | Ecosystem | Description |
|---|---|---|
| [`confidential-value-rust`](library/patterns/confidential-value-rust.md) | rust | Wraps each confidential value of a Rust crate in `Confidential<T, C>`, which prints a placeholder with the classification `C` in place of the value, and zeroizes the value on drop. Choose it when a Rust crate holds secrets or personal data. |
| [`config-static-rust`](library/patterns/config-static-rust.md) | rust | Holds the configuration of a Rust application in one `Config` of newtypes that a loader builds once at the start, and gives each subsystem its own `Config` with copies of its values. Choose it when a Rust application reads its configuration only at the start. |
| [`domain-value-rust`](library/patterns/domain-value-rust.md) | rust | Makes each business value of a Rust crate a newtype with invariants, and converts it from and to raw forms only through named formats. Choose it when a Rust crate reads or writes business values, for example amounts or IBANs. |

### Layers

| Id | Ecosystem | Description |
|---|---|---|
| [`clients-rust`](library/layers/clients-rust.md) | rust | Holds the clients of a Rust application in `crates/clients/`, with one crate for each transport, such as HTTP or TLS. Choose it when several parts of an application share one transport, or when a transport needs its own policy, for example its own roots. |
| [`domains-rust`](library/layers/domains-rust.md) | rust | Holds the domain types and the formats of a Rust application at the bottom of its dependency graph, in the crate `domains` for the shared types and in a private module `domains` for the internal types of a crate. |
