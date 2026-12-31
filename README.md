# patterned ([A1](https://a-levels.antaidepressant.com/))

<img align="right" src="https://raw.githubusercontent.com/antaidepressant/patterned/main/.github/patterned-crab-512.png" alt="A crab in a knitted sweater with a repeating pattern" width="256">

[![ci](https://github.com/antaidepressant/patterned/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/antaidepressant/patterned/actions/workflows/ci.yml?query=branch%3Amain)

This is an _experimental_ software factory setup.

Its hypothesis is the following:

1. If we build applications by rigorously applying repeating conventions, we produce more uniform applications
2. Uniform applications are easier to review by humans
3. Organisations will need to preserve the ability for human review in the future

Right now this experiment targets _applications_ (not libraries) written in Rust, with Claude Code as the harness.

## Architecture

Applications should be built almost exclusively on top of _items_ that come from the library of `patterned`. Items come in three kinds:

1. _Choices_ are smaller, cross-cutting concerns such as testing tools or strategies, documentation strategies etc.
2. _Patterns_ are a combination of file structure, naming and type conventions
3. _Layers_ describe the organisation of patterns in and through crates

Items have metadata that describes when to use them, how to enforce them, how to add (and remove) them and how to migrate between changes. Items are defined with a high level of human attention. Patterns and layers also define specifically what areas should receive human review attention.

The development process uses items like this:

1. Architecture: the agent roughly structures the solution through patterns and layers, and identifies missing items (if applicable)
2. Before implementation: if parts of the proposed solution have no fitting items, they are built in a generalizable, re-usable way with a high level of human attention
3. Implementation: the agent implements the solution through item application, and annotates the review areas with `REVIEW` markers
4. After implementation: new choices often surface during the implementation, and the agent proposes them as new items after the fact
5. Review: a human reviews the annotated areas

The order is flexible: step 1 also works after the code is written, for example in a brownfield project. The only fixed rule is that humans review all items, to make sure that they are useful and well designed.

## Status

This is still an experiment. My success condition is that this will work like a fuzzy application framework. Less strict (bad) but a lot easier to develop in the sense of less abstract, less difficult to reconcile various parts of it (good).

If everything goes right, applications built this way are built on top of well-thought-out abstractions (playing to the strength of the respective ecosystem) and are (therefore - which is another speculation) easier to review.

Relatively large parts of the item details (but not the examples themselves) are [A2](https://a-levels.antaidepressant.com/). I want to keep it like that until the experiment actually works (or not). If it works I think it's worthwhile to move all item details to A1 with heavy agent review input.
