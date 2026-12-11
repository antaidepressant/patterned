---
authors:
  - Joern Barthel
checked-by:
  - cargo fmt --check
  - clippy::arbitrary_source_item_ordering
  - clippy::items_after_test_module
contexts: [fintech]
description: Sorts the declarations of each Rust module by kind and then by name, so that each declaration has exactly one place.
ecosystem: rust
example: testing
version: 1
---

# Declaration order

1. Order the items of each Rust module in groups: the `mod` declarations, the `use` declarations, the macros, the constants and statics, the types and traits, the impls, and then the free functions. The test module comes last, under a plain `#[cfg(test)]`.
2. Sort the items of each group in a Rust module by name, except the impls. Split the `use` declarations into the three blocks of rustfmt's `StdExternalCrate`, with a blank line between them: `std`, `core` and `alloc` first, then the external crates and each other path, then `crate`, `self` and `super`. Sort each block in the order of rustfmt.
3. In a Rust module, put the inherent impls first, sorted by the name of their type. Then put the trait impls, sorted by the last segment of the trait path, then by the name of the type, then by the generic arguments as written.
4. Sort the fields of each Rust struct and the variants of each enum by name. In an impl or a trait, put the constants first, then the types, then the functions, each sorted by name.
5. Keep an order that the Rust code or its output depends on, for example the variants under a derived `Ord`, `enum_map::Enum` or `strum::EnumIter`, the fields under a derived `Ord` or a serialization format that follows the field order, or fields whose drop order matters. Put `#[expect(clippy::arbitrary_source_item_ordering, reason = "<why the order matters>")]` on that type. A type with `#[repr(...)]` gets no `#[expect]`, because the lint does not check its fields and variants.

By name means the byte order of the names, as clippy compares them: `MAXIMUM` comes before `MAX_ENTRIES`, and `X10` comes before `X9`. Only the `use` declarations follow the order of rustfmt, which puts `MAX_ENTRIES` and `X9` first.

The checks miss these cases, so they need review:

1. The order of the impls among each other (rule 3). `clippy::arbitrary_source_item_ordering` checks only that the impls follow the types, and only for an impl whose type is a plain path: it skips `impl Display for &Money` and `impl Total for [i64]`.
2. The position of a glob import such as `use super::*;`, of an item whose name starts with `_`, of an item under a plain `#[cfg(test)]`, and of an item from an external macro such as `thread_local!`.
3. The position of the test module. The lint knows the test module only by a plain `#[cfg(test)]`, and it checks the order inside the test module. `clippy::items_after_test_module` misses a test module before a `mod` or before a type with `#[derive]`, and a test module in its own file.
4. The fields and variants of a type with `#[repr(...)]`, the fields of a union, and the fields of an enum variant with named fields.
5. The blocks of rule 2 on a stable toolchain. rustfmt sorts the `use` declarations inside each block, and clippy does not check their order. Only a nightly rustfmt checks the blocks, with `group_imports = "StdExternalCrate"`.

For a test module behind a feature, put `#[cfg(test)]` and `#[cfg(feature = "<name>")]` as two separate attributes on the module.

A module that uses a `macro_rules!` of the same file comes first by rule 1, and the macro must stand before its use. Define such a macro inside the module that uses it. When several modules use it, give it `#[macro_export]`, and call it by its path, for example `crate::cents!(2)`.

## Rationale

In each project, clippy and rustfmt enforce the order of the declarations, so a reviewer does not need to think about an order ever. Only the cases that the checks miss need review. A diff shows only real changes: each new declaration has one place, and no declaration moves.

## Setup

Add `arbitrary_source_item_ordering = "deny"` and `items_after_test_module = "deny"` to `[lints.clippy]` in `Cargo.toml`. Add the lines below to `clippy.toml` and to `rustfmt.toml`. Then sort each Rust module as the rules describe.

`clippy.toml`:

```toml
module-item-order-groupings = [
  ["modules", ["extern_crate", "mod", "foreign_mod"]],
  ["use", ["use"]],
  ["macros", ["macro"]],
  ["global_asm", ["global_asm"]],
  ["UPPER_SNAKE_CASE", ["static", "const"]],
  ["types", ["ty_alias", "enum", "struct", "union", "trait", "trait_alias"]],
  ["impls", ["impl", "test_binder_constraints"]],
  ["lower_snake_case", ["fn"]],
]
module-items-ordered-within-groupings = ["modules", "use", "macros", "global_asm", "UPPER_SNAKE_CASE", "types", "lower_snake_case"]
```

clippy 0.1.100 requires the kind `test_binder_constraints` in this list. An older clippy rejects it: delete it there.

`rustfmt.toml`:

```toml
reorder_imports = true
reorder_modules = true
```

With a nightly rustfmt, also add `group_imports = "StdExternalCrate"` to `rustfmt.toml`. A stable rustfmt ignores this key and prints a warning.

## Teardown

Delete `arbitrary_source_item_ordering` and `items_after_test_module` from `[lints.clippy]`, `module-item-order-groupings` and `module-items-ordered-within-groupings` from `clippy.toml`, and `reorder_imports`, `reorder_modules` and `group_imports` from `rustfmt.toml`. Delete each `#[expect(clippy::arbitrary_source_item_ordering, …)]`.
