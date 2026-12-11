---
authors:
  - Joern Barthel
contexts: [fintech]
description: Makes each business value of a Rust crate a newtype with invariants, and converts it from and to raw forms only through named formats. Choose it when a Rust crate reads or writes business values, for example amounts or IBANs.
ecosystem: rust
example: style-transfer
version: 1
---

# Domain value

1. Make each business value of the crate a domain value: a newtype that implements `Value`. Pass the domain value, not its inner value, through the structs and functions of the crate.
2. `new` checks only invariants: conditions that depend only on the inner value. A check that needs a configuration, a state or another value is a validation. Put each validation into the code that holds its context, not into the domain value or a format. `new` changes no value: it rejects each value that is not canonical.
3. Implement no way in or out of a domain value apart from `new`, `get`, `into_inner` and the formats. Thus implement no `From`, `Into`, `TryFrom`, `AsRef`, `Deref`, `Display`, `FromStr`, `Serialize`, `Deserialize` or `Default` for it. The only exception is a `From` of a format adapter, for example one for sqlx. A domain value that is not `Copy` gets `ExposeValue` only when code must move its inner value out.
4. Convert a domain value from or to a raw form only through a format. Call `new` directly only with a canonical inner value of the program, for example a constant. Only a raw form, a format adapter such as `Serde<F>` or `View`, and a DTO implement `Serialize` or `Deserialize`. A DTO holds no raw form as a field.
5. A guard is a check of a format that rejects a value in one direction. Give a format a guard in each direction where it cannot hold each value. A format that loses precision on purpose is a lossy format. A lossy format states the loss in its name and implements only `Encode`.
6. Derive `Default` only for a format without fields, so that `Serde<F>` builds the whole format. Implement no `Default` for an enum that selects a format at runtime. Give no DTO field a `View` of such an enum. The type of each DTO field thus names one format.
7. An output DTO that outlives its domain struct owns its domain values. An output DTO that never outlives it can borrow them through `View` fields.
8. Test each guard with an accepted and a rejected value at its limit. Test each normalization of a `decode`, and a round trip of each format with both directions. Use the test style of the project.

## Invariant

Each domain value passed `new` of its type, and only `get`, `into_inner` and the formats read its inner value.

## Review

1. Each business value that stays a primitive type.
2. Each invariant in `new`: it depends only on the inner value.
3. Each normalization in a `decode`.
4. Each guard and its limit, and the name of each lossy format.
5. The format of each DTO field: the raw form that the other side of the API reads or writes.
6. Each call of `get` and `into_inner` outside a format: the code drops the domain type there.
7. Each call of `new` outside a format: its inner value is canonical, and it comes from no input.

## Rationale

In each project, a reviewer finds the invariants of a domain value in its `new`. The reviewer finds each raw form of the value in a format with a name, for example `Decimal` or `Print`. The type of each DTO field names its format, so the DTO shows the raw form of an API.

A format lives outside the module of its domain value. Thus the compiler stops a format from a read or a write of the private field. Each `decode` calls `new`, so no format skips an invariant. `new` only checks, so the canonical form has one spelling. Each normalization of an input sits in the `decode` of a format with a name.

`Display` exists only for a format whose `encode` cannot fail, so no text output hides a guard. A lossy format has no `Decode`, so no input loses precision without an error.

`new` is the only way in, not `TryFrom<Inner>`. The argument of `new` has one type, so type inference works, for example for `Euro::new(text.parse()?)`. A domain value without invariants needs no exception for the clippy lint `infallible_try_from`. A `TryFrom` would also let a library build a domain value without a format, for example through `TryFromInto` of `serde_with`.

A library that needs a `TryFrom`, for example sqlx with its field attribute `try_from`, gets it from a format adapter, as serde gets `Serde<F>`. A spike with sqlx 0.8.6 read `#[sqlx(try_from = "Sql<Euro, Decimal>")] amount: Euro`, where `Sql<T, F>` decodes the column through the format. Each domain value needs one `impl<F> From<Sql<Euro, F>> for Euro`, because E0210 blocks a blanket impl. sqlx still calls `try_from` through the blanket impl of std, and `From` avoids the lint `infallible_try_from`. A nullable column needs a second adapter, for example `SqlOption<T, F>`, and `View` can implement `sqlx::Encode` for the output. The adapter decodes inside `sqlx::Decode` and rejects NULL itself. In sqlx 0.8.6, a failing `try_from` turns each error into the text "unprintable error: (unprintable type)". Also, sqlx-sqlite reads NULL as `0` or `""`.

`get` and `into_inner` are the only ways out, and each one is a visible call. With `AsRef` or `Into`, a domain value could enter a generic API without a call. An example is a function with an `impl AsRef<str>` parameter. That API then gets only the inner value, and the code loses the domain type there.

<!-- NOTE: `const` constructors are out of scope for now. On stable Rust 1.98.1, a trait method cannot be `const`, and a value with a heap allocation, for example a `String` that is not empty, has no `const` form. A later version can give each qualifying type a `const fn` with its invariant check, which `new` calls, and a macro that evaluates this function in a `const { }` block, so that a literal that breaks an invariant is a compile error. -->
