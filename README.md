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
