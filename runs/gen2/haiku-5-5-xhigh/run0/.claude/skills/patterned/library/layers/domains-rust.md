---
authors:
  - Joern Barthel
contexts: [fintech]
description: Holds the domain types and the formats of a Rust application at the bottom of its dependency graph, in the crate `domains` for the shared types and in a private module `domains` for the internal types of a crate.
ecosystem: rust
version: 1
---

# Domains

1. Put each domain type that more than one member of the workspace uses into the member crate `domains` in the directory `domains/`. Create this crate only when a second member needs a domain type.
2. Put each domain type that only one member uses into a private module `domains` (`mod domains;`) of that member, for example a DTO for sqlx.
3. The layer holds only types and formats, for example domain values, their formats, domain structs and enums, DTOs and format adapters. Put domain logic into other modules.
4. The layer sits at the bottom of the dependency graph. The crate `domains` uses no other crate of the workspace, and a module `domains` uses no other module of its crate. Because of this place, keep the dependencies of the crate `domains` as light as possible.

## Invariant

The crate `domains` uses no other crate of the workspace, and each module `domains` uses no other module of its crate.

## Review

1. Each part of the layer: it is a type or a format, not domain logic.
2. The module of each type: it sits at the right place in the module hierarchy.
3. The place of each type: the crate `domains` when more than one member of the workspace uses the type, else the module `domains` of its member.
4. Each new dependency of the crate `domains`: it is light.

## Rationale

In each project, a reviewer finds each domain type and its formats in one of two places: in the crate `domains` for a shared type, or in the module `domains` of a crate for an internal type. The crate `domains` uses no other crate of the workspace, so each crate can depend on it. Each module `domains` follows the same rule inside its crate, so one rule holds for both places. Domain logic, for example a validation, is a different concern, so a change of domain logic changes no file of the layer.

## Setup

Create the module `domains` in each member that has an internal domain type. When a second member needs a domain type, create the crate `domains`, and add it to `members` in the `Cargo.toml` of the workspace.

## Teardown

Move each type and its formats into one module that uses the type, and import it from there in each other user. Delete each module `domains`, the crate `domains` and its entry in `members`.
