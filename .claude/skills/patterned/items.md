# Items

An item is one Markdown file: a choice, a pattern or a layer. This file defines what all items share: the name, the frontmatter, the parts and the texts. [choices.md](choices.md), [patterns.md](patterns.md) and [layers.md](layers.md) define for each kind when to write it, and its path and id. The items of the library show whole item files. [examples.md](examples.md) defines the executable example of an item, and [checks.md](checks.md) lists the candidates for `checked-by`.

## Name

1. The name of an item ends with a hyphen and the ecosystem, for example `terse-docs-rust`. An item with the ecosystem `any` has no suffix, for example `ste`.
2. Folder and file names are kebab-case.
3. A rename is a new item, so choose the name when you create the item.

## Frontmatter

Each item file starts with a YAML frontmatter. Write the keys in alphabetical order, and quote a value that contains `: `. The table shows the keys of each kind.

| Key | Choice | Pattern | Layer |
|---|---|---|---|
| `authors` | optional | optional | optional |
| `checked-by` | optional | optional | optional |
| `contexts` | optional | optional | optional |
| `description` | mandatory | mandatory | mandatory |
| `ecosystem` | mandatory | mandatory | mandatory |
| `example` | optional | mandatory | optional |
| `version` | mandatory | mandatory | mandatory |

1. `authors`, a list of strings. Each string names one author in any form, the original author first. For a new item, take the first entry from `git config user.name`. For a change, add the current user at the end if the list does not hold that user.
2. `checked-by`, a list of strings. The commands or lint names that fail on a violation, for example `cargo deny check bans`. An item that only review enforces has no `checked-by`. [checks.md](checks.md) lists the candidates.
3. `contexts`, a list of strings. The domains where the item was initially applied to, as lowercase kebab-case keywords, for example `fintech`. Propose the domain of the current project, and let the user confirm it.
4. `description`, a string: one paragraph of Markdown. One or two sentences: what the item does, then optionally when to choose it. Add the "when" only for a condition that an agent can check in the project, for example "Choose it when a Rust project has many tests, or slow or flaky ones." For an item that fits each project of its ecosystem, state the benefit instead: "…, so that <benefit>."
5. `ecosystem`, one of `rust` or `any`. The technical context of the item: a language and its tools. Use `any` only when the item holds in each ecosystem, for example a style of writing.
6. `example`, one of `testing` or `style-transfer`. Set it only when the item has an executable example, as [examples.md](examples.md) defines. The value states the purpose of the executable example:
   1. `testing`: the executable example shows that the item works, also with later releases of its tools, for example that each check of `checked-by` finds a violation.
   2. `style-transfer`: the executable example is also a template.
7. `version`, a number. A new item starts at 1. A release of the crate raises the version by one for each item that changed since the last release, also for a change of the frontmatter only. Before the first release, each item stays at 1.

## Sectioning (ordered)

1. **Frontmatter**, as "Frontmatter" above defines.
2. **Title**, the H1 heading.
3. **Intro**, the first block after the title: a flat numbered list that starts at 1, with the rules of the item, where each item of the list is one paragraph.
   1. Choice: each item of the list becomes one bullet of the rules in the topic file. A topic file shows the bullets of a choice in one section, under a heading with its title and its id. A bullet can thus refer to the title and to the bullets before it.
   2. Pattern: with `example: style-transfer`, the list holds only the rules that the executable example cannot show, for example a condition or a limit of scope.
   3. Layer: the first item of the list names the place of the layer: a crate or a folder. The other items state the rules of the layer, also the rules for the rest of the application and for its checks.
4. **Detail**, optional: all blocks after the intro, up to the first reserved section. For an item with `example: style-transfer`, the detail repeats no part of the executable example: no files and no code of an application.
   1. Choice: a choice without `checked-by` states what a reviewer looks for.
   2. Pattern or layer: without `example: style-transfer`, show the paths of the files that an application creates as a tree in a `text` code block. A layer does this only when its intro does not make its files clear.
5. **Reserved sections**, as H2 headings in the order of "Reserved sections" below, each at most once and each with text. After the first reserved section, each H1 or H2 heading is a reserved section.

## Reserved sections

| Section | Choice | Pattern | Layer |
|---|---|---|---|
| `## Invariant` | no | optional | optional |
| `## Review` | no | mandatory | mandatory |
| `## Rationale` | optional | optional | optional |
| `## Misapplications` | optional | optional | optional |
| `## Setup` | optional | optional | optional |
| `## Teardown` | optional | optional | optional |
| `## Changelog` | optional | optional | optional |

1. `## Invariant`: one statement that holds in each project that applies the item, for example "Each transport crate has exactly one direct dependent among the members of the workspace: its client crate."
2. `## Review`: a numbered list of the parts of an application that need human judgment. When each part is mechanical, write "None.".
3. `## Rationale`: the reason for the item. Its first sentence is the reviewability anchor: what a reviewer can rely on in each project that applies the item. When the item has `checked-by`, the anchor also states what the check enforces.
4. `## Misapplications`: applications of the whole item in a context where it does not fit. Give each one in one or two sentences, with its reason and the item to use instead, if one exists. A wrong application of a single rule is no misapplication: make that rule more precise. Write the section only when a misapplication is likely, and neither the description nor the knowledge of the model prevents it.
5. `## Setup`: the actions that a project does once to adopt the item. Write it only when such an action exists.
6. `## Teardown`: the actions that undo the setup. Write it only when the setup leaves something to undo.
7. `## Changelog`: one H3 heading for each version that needs a changelog text. The heading is the version number, and the numbers ascend from 2 to `version`. Write a changelog text only when a project that applied the old version must react to these changes. For a pattern or a layer, the changelog text also states how to change the existing applications.

## Texts

1. Write only what adds value beyond the knowledge of the model.
2. State the target behavior. A ban is valid only as a hard guardrail, and then it comes together with the target behavior.
3. Each link is an absolute URL that starts with `https://`, because the generator moves the texts to other folders.
4. An HTML comment is for humans, and the generated files do not contain it. Put each comment on a line of its own, or after the text of a line. Two blocks must stay apart also without their comments. An item file holds no other raw HTML.
5. If code can show a specific assertion about an item, the validator test tests it. A comment in the test states the assertion, in place of a text in the rationale.
