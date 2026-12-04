# Frontmatter

Each item file starts with a YAML frontmatter. Choices, patterns and layers use the same keys.

## Keys, in order

Write the keys in alphabetical order.

1. `authors`, optional, a list of strings. Each string names one author in any form, the original author first. For a new item, take the first entry from `git config user.name`. For a change, add the current user at the end if the list does not hold that user.
2. `checked-by`, optional, a list of strings. The commands or lint names that fail on a violation, for example `cargo deny check bans`. An item that only review enforces has no `checked-by`.
3. `contexts`, optional, a list of strings. The domains where the item was applied, as lowercase kebab-case keywords, for example `fintech`. Propose the domain of the current project, and let the user confirm it.
4. `description`, mandatory, a string. One or two sentences: what the item does, then optionally when to choose it. Add the "when" only for a condition that an agent can check in the project, for example "Choose it when a Rust project has many tests, or slow or flaky ones." For an item that fits each project of its ecosystem, state the benefit instead: "…, so that <benefit>."
5. `ecosystem`, mandatory, one of `rust` or `any`. The technical context of the item: a language and its tools. Use `any` only when the item holds in each ecosystem, for example a style of writing.
6. `example`, optional, one of `testing` or `style-transfer`. Set it only when the item has an executable example, as "Executable example" below defines. The value states the purpose of the executable example:
   1. `testing`: the executable example shows that the item works, also with later releases of its tools, for example that each check of `checked-by` finds a violation.
   2. `style-transfer`: the executable example is also a template. The agent reads it when it applies the item.

   A pattern and a layer always have the key.
7. `version`, mandatory, a number. A new item starts at 1. A change raises it by one, also a change of the frontmatter only. Raise it once for each change, when the user confirms that the change is ready.

Quote a value that contains `: `.

## Candidates for `checked-by`

Select the check by what the rule enforces.

### Any

#### Code style and the use of APIs

1. `ast-grep scan` with rules at `severity: error`, for a rule on the syntax of some folders only. ast-grep does not resolve names, types or macros.

### Rust

#### Code style and the use of APIs

1. a rustc or clippy lint that `[lints]` in `Cargo.toml` sets to `deny`, directly or through `[workspace.lints]` with `[lints] workspace = true`, for example `clippy::unwrap_used`;
2. `clippy::disallowed_methods`, `clippy::disallowed_types`, `clippy::disallowed_fields` or `clippy::disallowed_macros`, set to `deny` like above, with a `reason` for each entry of `disallowed-methods`, `disallowed-types`, `disallowed-fields` or `disallowed-macros` in `clippy.toml`;
3. a lint of a dylint library, for a rule that clippy cannot express.

#### Dependencies between layers

1. one crate for each layer: a test in the `xtask` crate that reads `cargo metadata` and checks the dependencies between the crates;
2. one module for each layer: a test with archaven;
3. no cycles between modules: `cargo modules dependencies --acyclic`.

#### External dependencies

1. the Cargo lints `cargo::unused_dependencies` and `cargo::missing_lints_inheritance`, set to `deny` in `[lints.cargo]` like above;
2. `cargo shear --deny-warnings`, also for unused dev-dependencies, which `cargo::unused_dependencies` does not check;
3. `cargo deny check bans`. The `wrappers` key of a `[bans] deny` entry lets only the named crates depend directly on the banned crate, for example only the crate of one layer on a database client.

#### File layout

1. the clippy lints for the files of modules, set to `deny` like above: `clippy::mod_module_files` or `clippy::self_named_module_files`, and `clippy::inline_modules`. With `self_named_module_files`, `clippy::definition_in_module_root` keeps each definition out of `mod.rs`;
2. source files that no module uses: `cargo shear --deny-warnings` for the workspace, or `cargo modules orphans --deny` for one package;
3. a test in the `xtask` crate that checks the names and the places of files, like the `filenames` and `tests_placement` checks of the rustc tidy tool.

## Executable example

An executable example is a working application of one item. Each pattern and each layer has one. Write one for a choice only for a purpose of the key `example`. An executable example of a choice applies no other item, if possible. Set the key `example` of the item to the purpose of its executable example.

1. The executable example is `examples-<ecosystem>/<path>/` in this skill folder. `<path>` is the path of the item file below `library/choices/`, `library/patterns/` or `library/layers/`, without `.md`, for example `examples-rust/code-style/declaration-order-rust/`. The package name is the id, with `-` in place of each `/`. It is a member of the workspace `examples-rust/Cargo.toml`, and it takes `edition` and `publish` from the workspace.
2. The executable example applies the item. For a pattern with `builds-on`, it also applies the base patterns. For a layer with `depends-on`, it uses the executable examples of these layers as path dependencies.
3. The path of the executable example follows this folder, also for a layer whose intro names another place.
4. For each part that the item does not define, the executable example uses plain Rust, because each project makes its own choice there: for example a plain `enum` as the error type, not `thiserror`. A comment `// NOTE: <context>` at the start of such a part states which project choice the plain code stands for.
5. When the library has a group for that choice, the NOTE names the group, for example `// NOTE: plain error enum; the choice of the project from the group errors replaces it`.
6. The NOTE comments are the only comments in the executable example. When the agent applies the item, it uses the choice of the project at each NOTE place, or plain Rust when the project has no such choice. The application holds no NOTE.
7. The executable example has a test only when a rule of the item asks for one, because the style of tests is a choice of each project. Exception: an integration test in `tests/` can validate that the item works, for example that each check of `checked-by` finds a violation.
8. An application of the item contains neither the validator test nor its dev-dependencies.
9. The executable example works: `cargo build`, `cargo clippy` and each command of `checked-by` pass.
