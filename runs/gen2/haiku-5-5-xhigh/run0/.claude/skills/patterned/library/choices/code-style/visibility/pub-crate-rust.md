---
authors:
  - Joern Barthel
checked-by:
  - unreachable_pub
contexts: [fintech]
description: Gives each Rust item the narrowest visibility that its uses need, so that each bare `pub` marks an item that other crates use.
ecosystem: rust
version: 1
---

# Minimum visibility with `pub(crate)`

1. Give each Rust item, struct field and associated item of an inherent impl the narrowest visibility that its uses need. Select it from this list, from narrow to wide: private, `pub(super)`, `pub(in <path>)`, `pub(crate)`, `pub`. The list does not hold `pub(self)`, which is the same as private. In `pub(in <path>)`, `<path>` starts with `crate::` and names a module above the parent of the module that holds the item. When two forms make an item visible in the same modules, write the later form of the list.
2. In a Rust library target, give a bare `pub` only to an item that other crates use. This rule also holds inside a private module. Other crates use an item through a path from the crate root, also through a `pub use`, or through a public signature, for example a sealed trait. Other crates include the integration tests, benches, examples, binaries and doctests of the package, and the expansion of each `#[macro_export]` macro.
3. Other crates cannot use the items of a Rust binary target, so give each of its items at most `pub(crate)`.

`unreachable_pub` misses these cases, so they need review:

1. A visibility that is wider than the uses need, for example a `pub(crate)` item that only its own module uses. `unreachable_pub` flags only a bare `pub`, and it proposes only `pub(super)` or `pub(crate)`.
2. A `pub` field of a Rust struct that other crates cannot reach. `unreachable_pub` does not flag fields.
3. A bare `pub` in a binary target: at the crate root, or in a module that the crate root reaches through `pub mod` declarations only.
4. Rust code behind a `cfg` that the checks do not enable, for example a feature.
5. A `#[macro_export]` macro, because it is public API, and `unreachable_pub` does not check macros.

Each new bare `pub` in a library target changes the public API, so it needs review.

When an item needs a bare `pub` only with a feature, for example for a `#[cfg(feature = "<name>")] pub use`, put `#[cfg_attr(not(feature = "<name>"), expect(unreachable_pub, reason = "<why>"))]` on the item.

## Rationale

In a Rust library target, rustc rejects each bare `pub` that other crates cannot reach, so each bare `pub` marks an item for other crates. Fields and code behind a disabled `cfg` need review. A reviewer reads the visibility of each Rust item from its declaration, and does not follow the module path or the `pub use` declarations. When a module becomes `pub`, its `pub(crate)` items stay inside the crate.

## Setup

Add `unreachable_pub = "deny"` to `[lints.rust]` in `Cargo.toml`. Run `cargo fix --all-targets --all-features --allow-dirty`. `cargo fix` changes each bare `pub` that other crates cannot reach to `pub(super)` or `pub(crate)`, except a bare `pub` that a macro generates. Change such a bare `pub` by hand. Then make each Rust item and each struct field narrower where its uses allow it, as rule 1 describes.

## Teardown

Delete `unreachable_pub` from `[lints.rust]`. Delete each `expect(unreachable_pub, …)`.
