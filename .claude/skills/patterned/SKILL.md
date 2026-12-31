---
name: patterned
description: Records the conventions of a project as patterned items, and selects items for the project. Use when the user states a convention that holds beyond the current change ("always", "never", a review comment that states a rule, "make this a rule"), asks which item fits a convention, or asks to add, remove or change an item. Prefer it to a memory when the convention is about the code or the workflow of the repository.
---

# patterned items

An item is a convention in one Markdown file: a choice, a pattern or a layer. [items.md](items.md) defines the format of each item.

1. *Library:* `library/choices/`, `library/patterns/` and `library/layers/` in this skill folder. [index.md](index.md) lists each item of each kind.
2. *Selection:* `patterned.toml` at the root of the project, with one list for each kind, for example `choices = ["terse-docs-rust", "mod-files/self-named-rust"]`, `patterns = ["config-static-rust"]` and `layers = ["clients-rust"]`. An item is selected when its id is in the list of its kind.
3. *Paths:* the id of a choice leaves out the topic. The choice `mod-files/self-named-rust` of the topic `code-style` is `library/choices/code-style/mod-files/self-named-rust.md`. A pattern or a layer has no topic: the pattern `config-static-rust` is `library/patterns/config-static-rust.md`, and the layer `clients-rust` is `library/layers/clients-rust.md`.
4. *Rules:* `patterned sync` writes the rules of the selected items into `.claude/rules/patterned/`: one topic file for each topic of the selected choices, and `patterns-and-layers.md` for the selected patterns and layers.

## Before a change

1. *Sync.* Run `patterned check` in the root of the project. When it fails, show its output to the user, because `sync` overwrites each changed file that it generates. Then run `patterned sync`, and do the actions of each printed text. Done when `patterned check` passes.
2. *Apply.* Read each file in `.claude/rules/patterned/`. Follow each bullet of a topic file as a rule. When a bullet does not decide a case, read its item file: the detail and the rationale decide. For each pattern and layer in `patterns-and-layers.md`, decide whether it fits the task. Read the whole item file of each one that fits, and also its executable example when the item has `example: style-transfer`, as "Apply an executable example" in [examples.md](examples.md) describes. Done when each selected item is applied or ruled out.
3. *Conflicts.* Two selected items can contradict each other for the task. Then follow the rule of the project that decides the conflict, for example in `CLAUDE.md`. When the project has no such rule, tell the user, and name both items. After the user decides, record the decision as a rule of the project. The library does not reconcile items.
4. *Discover.* Read [index.md](index.md), and compare the task with each item that the project does not select. When an item fits, propose it to the user, and add it as "Add or remove an item" describes. Done when each unselected item is proposed or ruled out.

## A stated convention

The user states a convention, or picks a candidate from the end-of-task list. Take one convention at a time through these steps.

1. *Classify.* Decide the kind of the convention. A choice is a convention that a project can select, for example a tool or a rule of code style. A pattern defines types and a filesystem layout for a recurring problem. A layer is a part of the code with a fixed place in the dependency graph.
2. *Find.* Read [index.md](index.md), and compare the convention with each entry. Done when you know which item matches it, or that none does.
   1. The matching item is selected: tell the user, and stop.
   2. The matching item is not selected: propose it to the user, and add it as "Add or remove an item" describes.
   3. A selected item contradicts the convention: name that item, and offer to remove it as "Add or remove an item" describes, or to change it as "Change the library" describes.
   4. No item matches: write a new item as "Change the library" describes.

## Add or remove an item

1. Read the `## Setup` of the item to add, or the `## Teardown` of the item to remove, in its item file. Show the item and that text to the user, and ask the user to agree. Without a user, for example in a headless run, go on without the question.
2. After the user agrees, add the id to the list of its kind in `patterned.toml`, or delete it from the list. When the file or the list is missing, create it first, for example with `patterns = []`.
3. Run `patterned sync`, and do the actions of each printed text. Done when `patterned check` passes.

## Change the library

A new item and a change of an item are changes of the library. In the repository of patterned (it has `docs/agents/library.md`), follow `docs/agents/library.md`. In another project, tell the user that a change of the library is a pull request to https://github.com/antaidepressant/patterned.

## Gate

Show the whole item file to the user, and ask the user to accept it. Apply each correction, and show the file again. Done when the user accepts or rejects the item. The user commits all changes.

## Other requests

To show the selection, read `patterned.toml`. To show an item, read its item file. To list the library, read [index.md](index.md).
