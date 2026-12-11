# Candidates for `checked-by`

This file lists the candidates for the key `checked-by` that [items.md](items.md) defines. Select the check by what the rule enforces.

## Any

### Code style and the use of APIs

1. `ast-grep scan` with rules at `severity: error`, for a rule on the syntax of some folders only. ast-grep does not resolve names, types or macros.

## Rust

### Code style and the use of APIs

1. a rustc or clippy lint that `[lints]` in `Cargo.toml` sets to `deny`, directly or through `[workspace.lints]` with `[lints] workspace = true`, for example `clippy::unwrap_used`;
2. `clippy::disallowed_methods`, `clippy::disallowed_types`, `clippy::disallowed_fields` or `clippy::disallowed_macros`, set to `deny` like above, with a `reason` for each entry of `disallowed-methods`, `disallowed-types`, `disallowed-fields` or `disallowed-macros` in `clippy.toml`;
3. a lint of a dylint library, for a rule that clippy cannot express.

### Dependencies between layers

1. one crate for each layer: a test in the `xtask` crate that reads `cargo metadata` and checks the dependencies between the crates;
2. one module for each layer: a test with archaven;
3. no cycles between modules: `cargo modules dependencies --acyclic`.

### External dependencies

1. the Cargo lints `cargo::unused_dependencies` and `cargo::missing_lints_inheritance`, set to `deny` in `[lints.cargo]` like above;
2. `cargo shear --deny-warnings`, also for unused dev-dependencies, which `cargo::unused_dependencies` does not check;
3. `cargo deny check bans`. The `wrappers` key of a `[bans] deny` entry lets only the named crates depend directly on the banned crate, for example only the crate of one layer on a database client.

### File layout

1. the clippy lints for the files of modules, set to `deny` like above: `clippy::mod_module_files` or `clippy::self_named_module_files`, and `clippy::inline_modules`. With `self_named_module_files`, `clippy::definition_in_module_root` keeps each definition out of `mod.rs`;
2. source files that no module uses: `cargo shear --deny-warnings` for the workspace, or `cargo modules orphans --deny` for one package;
3. a test in the `xtask` crate that checks the names and the places of files, like the `filenames` and `tests_placement` checks of the rustc tidy tool.
