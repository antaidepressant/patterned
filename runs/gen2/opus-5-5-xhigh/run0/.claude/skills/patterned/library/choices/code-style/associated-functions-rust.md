---
authors:
  - Joern Barthel
contexts: [fintech]
description: Puts each Rust function into an impl of a type, so that a reviewer reads each function together with the state and the name of its type.
ecosystem: rust
version: 1
---

# Associated functions

1. Put each Rust function into an impl of a type. Put a method into the impl of the type whose state it reads or changes. Put a function without `self` into the impl of the type that it returns, or whose rule it computes. When a trait such as `From`, `TryFrom` or `Display` fits, implement the trait.
2. Write a free Rust function only where the language or a macro requires one, for example `main`, a `#[test]` function or a `#[proc_macro]` function. A function pointer needs no free function, because a path such as `Money::parse` coerces to a `fn` pointer.
3. When the arguments of a Rust function form a concept of the domain without a type, create the type, and put the function into its impl. Do not create a type without fields only to hold functions.

A reviewer looks for a free function outside the cases of rule 2, and for an associated function on a type whose state it does not use.

## Rationale

In each project, each function outside a few entry points belongs to a named type, so a reviewer reads an algorithm together with the state that it uses. A free function hides this context: its arguments show the data, but not the type that keeps the invariants.
