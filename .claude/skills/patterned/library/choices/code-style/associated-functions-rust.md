---
authors:
  - Joern Barthel
contexts: [fintech]
description: Puts each Rust function into an impl of a type, so that a reviewer reads each function together with the state and the name of its type.
ecosystem: rust
version: 1
---

# Associated functions

1. Put each Rust function into an impl of a type. Keep the state that a function reads or changes in the fields of a type, and make the function a method of that type, with a receiver such as `&self`. Strongly prefer such a method to a function that gets its state through its arguments. A function without a receiver fits mainly as a constructor: a function that returns `Self`, `Option<Self>` or `Result<Self, _>`. When a trait such as `From`, `TryFrom` or `Display` fits, implement the trait.
2. Write a free Rust function only where the language or a macro requires one, for example `main`, a `#[test]` function or a `#[proc_macro]` function. A function pointer needs no free function, because a path such as `Money::parse` coerces to a `fn` pointer.
3. When the arguments of a Rust function form a concept of the domain without a type, create the type, and put the function into its impl. Do not create a type without fields only to hold functions.

A reviewer looks for a free function outside the cases of rule 2, for an associated function on a type whose state it does not use, and for a function without a receiver that is no constructor.

## Rationale

In each project, each function outside a few entry points belongs to a named type, so a reviewer reads an algorithm together with the state that it uses. A free function hides this context: its arguments show the data, but not the type that keeps the invariants.
