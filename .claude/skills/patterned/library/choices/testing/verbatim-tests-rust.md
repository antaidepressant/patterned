---
authors:
  - Joern Barthel
checked-by:
  - cargo test
contexts: [fintech]
description: Shows the output of suitable Rust functions verbatim in doctests or unit tests, so that a reviewer sees what a function does before the reviewer reads its body.
ecosystem: rust
version: 1
---

# Verbatim tests

1. Give each suitable Rust function a verbatim test: a test that shows the output of the function for given inputs. Write each expected output as a value in the assertion, for example `assert_eq!(slug("Hello World"), "hello-world");`, and not as a computation or as a check such as `is_ok()`.
2. A Rust function is suitable for a verbatim test when each argument and each expected output fits into a short line. When the output also depends on state, such as `self`, the test must build the state in a few lines, for example with `Default::default()`. When the type of the state has no such constructor, add one, for example a `Default` implementation. Parsers, formatters, conversions and calculations often fit. Exception: a Rust function whose body is only a `match` from each variant of an enum to a constant value, for example the name of the variant, is not suitable, because the `match` already shows each output.
3. Write the verbatim test of a function of the public API of a Rust library target as a doctest in the doc comment of the function. Write the verbatim test of each other Rust function as a unit test in the `#[cfg(test)]` module of its file. Name this unit test `verbatim_<type>_<function>`, for example `verbatim_money_parse` for `Money::parse`, or `verbatim_<function>` for a free function.
4. Show each meaningful case of a Rust function in its verbatim test, with one assertion for each case. A case is a class of inputs that the function treats differently, for example a typical input, an edge case or an error. Write no second assertion for a case, because each assertion adds lines that a reviewer reads.

rustdoc compiles each doctest as an external crate, so a doctest can call only the public API of a library target. A doctest on a private function fails with error E0603, and rustdoc runs no doctests of a binary target.

A reviewer looks for a suitable function without a verbatim test, for an expected output that the test computes, for two assertions that show the same case, and for a verbatim test of a function that the exception of rule 2 excludes.

## Rationale

In each project, each suitable function has a verbatim test with its output for each case, and `cargo test` fails when a shown output differs from the real output. A reviewer thus sees what a function does in a few lines, before the reviewer reads its body. The verbatim tests of the public API are part of the docs, so the rendered docs show the same examples. The prefix `verbatim_` lets a reviewer find each verbatim unit test with a search.

## Setup

Make sure that the scripts and CI run the doctests of each library target, with `cargo test` or `cargo test --doc`. Then add a verbatim test to each suitable function.
