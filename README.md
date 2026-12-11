# patterned (A1)

In Remedy's "CONTROL Resonant" game, you fight (amongst other things) "patterned entities" to regain proverbial control (over Manhattan Island). This project here is a public experiment with slightly different aims:

1. Be less visually spectacular (sadly)
2. Regain control (over your codebase, not Manhattan) by introducing patterns

What is control in this context, what are patterns and why are they useful? According to my Mac's `Dictionary` app, _control_ is (among other things) "the ability to manage a machine, vehicle, or other moving object". The keyword here is _manage_.

AI is extremely capable today and progress is only accelerating. This makes it rational to delegate a lot of the _responsibility_ (in the [RACI](https://en.wikipedia.org/wiki/Responsibility_assignment_matrix) sense of the word) of writing code to agents. However, agents cannot be _accountable_ for code today. If that were the case, agents would need to write perfect code and the organisation using them would be contractually able to lean on the agent vendors to take the legal fallout for any failures.

It seems unlikely to me that _this_ part of the AI revolution will take place in the near future.

The solution (to regain control) I'm proposing is to change the focus of any software factory / agentic production system from merely delivering a solution to a streamlined _review_ process. Right now this experiment targets _applications_ (not libraries) written in Rust.

It works as follows.

Applications should be built almost exclusively on top of _items_ that come from the library of patterned (or are local to the project). Items come in three kinds:

1. _Choices_ are smaller, cross-cutting concerns such as testing tools or strategies, documentation strategies etc.
2. _Patterns_ are a combination of file structure, naming and type conventions
3. _Layers_ describe the organisation of patterns in and through crates

Items have metadata that describe when to use them, how to enforce them, how to add (and remove) them and how to migrate between changes. Items are defined with a high level of human attention and define specifically what areas should receive human review attention.

The development process uses items like this:

1. The agent roughly structures the solution through patterns and layers, and identifies missing items (if applicable)
2. The agent builds out these items in an ideation session with the human reviewer
3. The agent implements the solution through choice, pattern and layer application, and annotates the review areas with `REVIEW` markers
4. Choices often surface during the implementation, and the agent proposes them as new items after the fact
5. The human reviews the annotated areas

The order is flexible: step 1 also works after the code is written, for example in a brownfield project. The only fixed rule is that humans review all items, to make sure that they are useful and well designed.

By building applications from well-thought-out, contextualized, documented and reusable items (choices, patterns and layers), this experiment aims to bring back control to humans in the loop.

## Status

This is still an experiment. My success condition is that this will work like a fuzzy application framework. Less strict (bad) but a lot easier to develop in the sense of less abstract, less difficult to reconcile various parts of it (good).

If everything goes right applications built this way are built on top of well-thought-out abstractions (playing to the strength of the respective ecosystem) and are (therefore - which is another speculation) easier to review.

Relatively large parts of the item details (but not the examples themselves) are A2. I want to keep it like that until the experiment actually works (or not). If it works I think it's worthwhile to move all item details to A1 with heavy agent review input.

## Directory structure

Items are bundled with the cli crate, which shares a workspace with the formatting crate. `patterned sync` copies the skill, including the whole library and the examples, into the `.claude/skills/patterned/*` folder and synthetically builds one rules file per topic, `.claude/rules/patterned/$topic.md`.

The content of those topic files consists of frontmatter metadata (such as [globs](https://code.claude.com/docs/en/memory#path-specific-rules) in the `paths` key) taken from the formatting crate's topic metadata, and a heading with the title and the id of each selected item, followed by its intro paragraph enumeration. The enumeration is slightly changed to contain markdown links to the item file in the skill folder (that an agent can choose to follow).

In detail, the directory structure looks like this:

1. `skills/patterned/examples-$ecosystem/*`
2. `skills/patterned/library/choices/$topic/$name-$ecosystem.md`
3. `skills/patterned/library/choices/$topic/$group/$name-$ecosystem.md`
4. `skills/patterned/library/patterns/$name-$ecosystem.md`
5. `skills/patterned/library/layers/$name-$ecosystem.md`

The examples contain _executable_ examples. The `example` key of an item states their purpose: `testing` examples demonstrate that the item works, and `style-transfer` examples also serve as templates when an agent applies the item. They are grouped by ecosystem (e.g. `rust` or `any`) in order to facilitate workspace style dependency management (e.g. using `cargo`) which helps reduce compile times and disk usage.

The library contains items structured by type (choice, pattern or layer). Choices are also structured by topic (e.g. `code-style`), and the name of any item is suffixed by its ecosystem, except for the ecosystem `any` (e.g. `writing-style/ste`). Topics are part of a managed vocabulary list in the formatting crate.

Choices can also be _grouped_. A project selects at most one choice of a group.
