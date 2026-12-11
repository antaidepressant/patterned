---
authors:
  - Joern Barthel
description: Declares each Rust dependency where it is used, with the lowest version that the project needs. CI builds against the committed `Cargo.lock`, so that `Cargo.toml` holds the minimums, and `Cargo.lock` holds the concrete versions.
ecosystem: rust
version: 1
---

# Dependency declarations

1. Declare a Rust dependency in the `Cargo.toml` of the member that uses it. Declare a Rust dependency of two or more members in `[workspace.dependencies]`, and inherit it in each of these members with `workspace = true`. When only one member still uses a workspace dependency, move its declaration back into the `Cargo.toml` of that member.
2. Declare each Rust dependency with the lowest version that the project needs, as major and minor, for example `syn = "3.0"`. The project needs a version when its code uses that version, or when another of its dependencies requires it: `serde_with = "3.0"` requires `serde` 1.0.157 or newer. Add the patch only when the project needs a patch release, for example `serde = "1.0.157"`, and for each `0.0.z` crate. Raise the version only when the project needs a newer release. `Cargo.lock` holds the concrete versions.
3. Commit the `Cargo.lock` of each Rust project. In CI and in release builds, pass `--locked` to each Cargo command that builds, runs or tests.

Rule 1 counts members, not tables. Each dependency table of a member counts: `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]` and `[target.'cfg(…)'.dependencies]`. A path dependency on another member counts too.

A workspace entry holds the source and the version only. Each member states its own `features` and `default-features`. A member can switch off the default features of a workspace entry only in edition 2024, with Rust 1.99 or newer.

`cargo add <crate>` writes the newest version with three parts. Pass the version instead: `cargo add <crate>@<major>.<minor>`.

Cargo reads a version without an operator as a caret requirement, so neither `"3.0"` nor `"3.0.0"` pins a version. Both accept each release from 3.0.0 to below 4.0.0. Below 1.0.0, the minor is the limit: `"0.1"` accepts each `0.1.z`.

`--locked` makes Cargo fail when `Cargo.lock` is missing, or when Cargo would change it. On a local machine, leave it out, because each change of a `Cargo.toml` needs a change of `Cargo.lock`. Cargo has no config key and no environment variable for `--locked`, so the reviewer checks each Cargo command in CI for it.

No command checks rules 1 and 2. The reviewer checks the place and the form of each new declaration, and that each raise of a version comes with code or a dependency that needs it. To find the lowest versions, run `cargo +nightly update -Z direct-minimal-versions` in a copy of the project, and build and test each combination of the features there. When the resolver or the build fails, raise the failing dependency in the copy until both pass.

## Rationale

In each project, CI builds the concrete versions of the committed `Cargo.lock`, and `Cargo.toml` holds no concrete version that repeats an old state of `Cargo.lock`. The reviewer finds the dependencies of a member in its own `Cargo.toml`, and in the workspace only those that members share.

Note that currently no check tests the minimums: a version that is too low causes no error, because each build uses `Cargo.lock`. The Cargo Book describes a CI check with `-Z direct-minimal-versions`, but that flag needs a nightly toolchain.

The Cargo Book recommends to "specify all three components" ([Recommendations](https://doc.rust-lang.org/cargo/reference/resolver.html#recommendations)). Two parts differ from it in form only: Cargo resolves `"3.0"` like `"3.0.0"`, and the version is still the minimum that the Cargo Book asks for. A third part shows that the project needs that patch release.

## Setup

1. Commit `Cargo.lock`, and delete it from `.gitignore`.
2. Add `--locked` to each Cargo command in CI and in release builds that builds, runs or tests.
3. Move each declaration as rule 1 describes.
4. Shorten each version to major and minor, except for `0.0.z` crates. `Cargo.lock` keeps the concrete versions, so the builds do not change.
