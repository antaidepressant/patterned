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

1. Wrap each confidential value of the crate in `Confidential`, with the classification that names the reason for its confidentiality. Wrap the whole value of a field, also an `Option` or a collection, not each element. Wrap a value whose parts all have one classification as one value, for example `address: Confidential<Address, Pii>`. Wrap each confidential field of a struct with mixed parts, not the struct.
2. For a type of the crate as `T`, derive `Zeroize` with the feature `derive` of `zeroize`. Hold a value of a type from another crate without `Zeroize` as a type that `zeroize` can clear, for example `String`. Parse it into the type of the other crate only where the code uses it.
3. Implement no trait for `Confidential` apart from the traits of the executable example, and no `Drop`. For a classification whose comparison must take constant time, for example a secret, implement `PartialEq` only through `ConstantTimeEq` of the crate `subtle`. Write no function apart from `as_confidential_inner` and `into_confidential_inner` that returns the value or a reference to it. Pass the `Confidential` to the function that needs the value. Thus only `into_confidential_inner` moves the value out, and each hash of the value calls `as_confidential_inner`.
4. Derive `Serialize` only for an output type that the code builds where it writes, for example a row of a table. Give each `Confidential` field of an output type `serialize_with` with `serialize_confidential_inner`, and no other serializer.

## Invariant

Only `as_confidential_inner`, `into_confidential_inner` and `serialize_confidential_inner` give out the value of a `Confidential`.

## Review

1. Each value that the crate wraps in `Confidential`, and its classification. Each confidential value that stays without `Confidential`.
2. Each new classification.
3. Each call of `as_confidential_inner` and `into_confidential_inner`: the value goes into no output that its classification forbids, for example a log.
4. Each field with `serialize_confidential_inner`: the serde output, for example a database or a request, can hold a value of its classification.

## Rationale

In each project, a reviewer finds each confidential value by its type, and each place that reads the value by the names `as_confidential_inner`, `into_confidential_inner` and `serialize_confidential_inner`. Each other output of the value, for example a log line through `Debug` or `Display`, a panic message or a `tracing` field with `?` or `%`, shows only the placeholder. The error of `Deserialize` shows only the placeholder too, because the error of serde quotes the input.

A `Serialize` that writes the placeholder puts the placeholder into a database or a request, and no error shows it. Thus serde writes the value only through an output type, and the derive of `Serialize` fails for each other type with a `Confidential` field. A domain type that holds a `Confidential` thus never writes the value by accident, also not inside another type. The classification names the reason, so a search for `Pii` lists the personal data of a crate.

`zeroize` makes a best effort: a move copies the bytes on the stack, and a buffer that grows leaves its old allocation unchanged. Deserialization also leaves copies that no drop zeroizes: the input, the buffers of serde for escape sequences, `untagged` and `flatten`, and a value whose deserialization fails partway.
