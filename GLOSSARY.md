# patterned

An experiment in agent-driven Rust development. Patterns of filesystem layout and types structure the agent's work, so that review splits into pattern design and pattern application.

patterned gives a project static skills and dynamically managed rules. The rules change with what the project selects from the library. The skills do not.

## Language

### Library

**Library**:
The choices, layers and patterns that ship inside the patterned CLI.
_Avoid_: catalog, registry

**Item**:
A choice, a layer or a pattern from the library. Each item has an identifier, for example `p-4711`, and each rule of the item ends with it in brackets.
_Avoid_: entry, element, unit, rule (for an item)

**Choice**:
A convention that a project can select from the library, for example the use of `nextest` or terse documentation. A choice can stand alone or belong to a group.
_Avoid_: option, setting, preset

**Choice file**:
The Markdown file below `items/choices/` that defines one choice: its version, title, intro, detail, setup text, teardown text and changelog texts.
_Avoid_: choice definition

**Group**:
A set of choices from which a project selects at most one, for example the task runners `just` and `mise`.
_Avoid_: category, family

**Topic**:
A subject that collects rules from several choices in specifically named files, for example `testing.md` or `dependencies.md`.
_Avoid_: category, area

**Layer**:
A part of a project's code with a fixed place in the dependency graph. A layer has a plural name: e.g. the "adapters" layer.
_Avoid_: tier, module

**Pattern**:
A definition of types and filesystem layout that solves one recurring problem. A pattern has a singular name: e.g. the "adapter" pattern.
_Avoid_: template, recipe

**Setup text**:
Instructions for the agent that `sync` prints when a project adds an item.
_Avoid_: install text

**Teardown text**:
Instructions for the agent that `sync` prints when a project removes an item.
_Avoid_: uninstall text, removal text

**Changelog text**:
Optional instructions for the agent that belong to one version of an item. `sync` prints them when a project moves past that version.
_Avoid_: upgrade text, migration, changelog instructions

### Generated files

**Topic file**:
The generated rules file of one topic, with the bullets of each selected choice of the topic.
_Avoid_: rule file (for a topic file)

**Detail file**:
The full description of one item. A rules file links to it, and the agent reads it only when a task needs it.
_Avoid_: pattern file

### Project state

**Config file**:
The file of a project that holds the desired state: what the project selects from the library. People and agents edit it.
_Avoid_: manifest, settings
_Name_: `patterned.toml`

**Lock file**:
The file of a project that holds the applied state: what the last `sync` applied, with the versions. Only `sync` writes it.
_Avoid_: state file
_Name_: `patterned.lock`

**Sync**:
The command `patterned sync` that brings the generated files and the lock file to the desired state, and prints the texts of each changed item for the agent.
_Avoid_: apply, generate, update

**Check**:
The command `patterned check` that fails when the config file, the lock file and the generated files disagree.
_Avoid_: verify, lint
