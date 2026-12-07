# Executable examples

An executable example is a working application of one item. Write one for a choice only for a purpose of the key `example` that [items.md](items.md) defines. An executable example of a choice applies no other item, if possible.

1. The executable example is `examples-<ecosystem>/<path>/` in this skill folder. For a choice, `<path>` is the path of the item file below `library/choices/`, without `.md`, for example `examples-rust/code-style/declaration-order-rust/`. For a pattern, `<path>` is `pattern/<id>`, and for a layer, `<path>` is `layer/<id>`, also when the intro of the layer names another place, for example `examples-rust/pattern/config-static-rust/`. The package name is the id, with `-` in place of each `/`. It is a member of the workspace `examples-rust/Cargo.toml`, and it takes `edition` and `publish` from the workspace.
2. The executable example applies the item. For an item with `depends-on-layer`, it uses the executable examples of these layers as path dependencies.
3. For each part that the item does not define, the executable example uses plain Rust, because each project makes its own choice there: for example a plain `enum` as the error type, not `thiserror`. A comment `// HINT: <context>` at the start of such a part states which project choice the plain code stands for. A HINT also marks a part that only the executable example has, and states that an application has no such part. A HINT also marks a part of the item that the executable example does not use, for example a constant that no code reads.
4. When the library has a group for that choice, the HINT names the group, for example `// HINT: plain error enum; the choice of the project from the group errors replaces it`.
5. The HINT comments are the only comments in the executable example.
6. The executable example has a test only when a rule of the item asks for one, because the style of tests is a choice of each project. Exception: a validator test can show that the item works, for example that each check of `checked-by` finds a violation, or that an invariant of the item holds.
   1. In a library, the validator test is an integration test in `tests/`.
   2. In a binary, the validator test is the module `validate` in `src/validate.rs`. `main.rs` declares it last, with `#[cfg(test)]` and a HINT (rule 3).
7. An application of the item contains neither the validator test nor its dev-dependencies.
8. The executable example works: `cargo build`, `cargo clippy` and each command of `checked-by` pass.
