---
authors:
  - Joern Barthel
contexts: [fintech]
description: Wraps each confidential value of a Rust crate in `Confidential<T, C>`, which prints a placeholder with the classification `C` in place of the value, and zeroizes the value on drop. Choose it when a Rust crate holds secrets or personal data.
ecosystem: rust
example: style-transfer
version: 1
---

# Confidential value

1. Wrap each confidential value of the crate in `Confidential`, with the classification that names the reason for its confidentiality. Wrap the whole value of a field, also a collection, not each element.
2. For a type of the crate, derive `ZeroizeOnDrop`, not `Zeroize`. Never implement `ZeroizeOnDrop` by hand: it is a marker trait, and it zeroizes nothing itself. Derive no `Debug` for a type of the crate inside `Confidential`. The value then prints only through `Confidential`. Put `Zeroizing` around the whole value of a field, for example `Zeroizing<Option<String>>`. Hold a value of another crate without `Zeroize` in a type that `zeroize` supports, for example `String`. Parse it into the type of the other crate only where the code uses it.
3. Implement no trait for `Confidential` apart from the traits of the executable example, and no `Drop`. The comparison of some classifications, for example a secret, must take constant time. For such a classification, implement `PartialEq` only through `ConstantTimeEq` of the crate `subtle`. Without `subtle`, give such a classification no `PartialEq`. Write no function apart from `as_confidential_inner` and `into_confidential_inner` that returns the value of a `Confidential` or a reference to it. Pass the `Confidential` to the function that needs the value. Hash the value through `as_confidential_inner`.
4. Implement no `Serialize` and no `Deserialize` for `Confidential`. An input or output type reads and writes a `Confidential` field only through an adapter of the project. The adapter calls `as_confidential_inner`, and its read errors show the placeholder in place of the value, if the value appears there. Derive `Serialize` for a type with a `Confidential` field only when two conditions are true. The type is an output type, and the code builds the type where it writes.

## Invariant

Only `as_confidential_inner` and `into_confidential_inner` give out the value of a `Confidential`.

## Review

1. Each value that the crate wraps in `Confidential`, and its classification. Each confidential value that stays without `Confidential`.
2. Each new classification.
3. Each call of `as_confidential_inner` and `into_confidential_inner`: the value goes into no output that its classification forbids, for example a log.
4. Each adapter of rule 4: its read errors show the placeholder in place of the value.
5. Each field with an adapter of rule 4: the serde output, for example a database or a request, can hold a value of its classification.
6. Each type inside `Confidential`: a derived `ZeroizeOnDrop`, no hand-written impl, and no `#[zeroize(skip)]`.

## Rationale

In each project, a reviewer finds each confidential value by its type. The reviewer finds each place that reads the value by the names `as_confidential_inner` and `into_confidential_inner`. Each other output of the value shows only the placeholder. Examples are a log line through `Debug` or `Display`, a panic message and a `tracing` field with `?` or `%`. `Display` exists only when the value has one, so `Confidential` adds no text form to a value. An error that holds a `Confidential` shows only the placeholder too. The read errors of an adapter must do the same, because the error of serde quotes the input.

A `Serialize` that writes the placeholder puts the placeholder into a database or a request, and no error shows it. Thus serde writes the value only through an adapter on an output type. The derive of `Serialize` fails for each other type with a `Confidential` field. A domain type that holds a `Confidential` thus never writes the value by accident, also not inside another type. The classification names the reason, so a search for `Pii` lists the personal data of a crate.

`Confidential` relies on `ZeroizeOnDrop` of its value: the value zeroizes itself on drop, also after `into_confidential_inner`. A derived `ZeroizeOnDrop` adds no public method, so a type with invariants keeps them. `zeroize` makes a best effort: a move copies the bytes on the stack, and a buffer that grows leaves its old allocation unchanged. Deserialization also leaves copies that no drop zeroizes. These copies are the input, the buffers of serde for escape sequences, `untagged` and `flatten`, and a value whose deserialization fails partway.
