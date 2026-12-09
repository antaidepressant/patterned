---
authors:
  - Joern Barthel
checked-by:
  - cargo deny --all-features check bans
  - clippy::disallowed_methods
  - clippy::disallowed_types
contexts: [fintech]
description: Holds the clients of a Rust application in `crates/clients/`, with one crate for each transport, such as HTTP or TLS. Choose it when several parts of an application share one transport, or when a transport needs its own policy, for example its own roots.
ecosystem: rust
version: 1
---

# Clients

1. Put the code of the layer into the directory `crates/clients/`. The crate `clients` in this directory holds the code that two transports share, for example the trust. Create this crate only when a second transport needs the code. This crate holds no client and depends on no transport crate.
2. Give each transport one client crate in a subdirectory, for example `crates/clients/http` with the name `clients-http`. Each client crate holds one client type. The client holds the policy of its transport, for example the trust, the TLS settings, the timeouts and the middleware. The rest of the application depends directly on each client crate that it uses.
3. Limit the clients layer to the management of connectivity. Put no logic and no implementation of a specific API into the layer, for example no endpoint, no domain type and no credentials of an API.
4. Hand out reference-counted instances of each client to the rest of the application. A crate of the application can opt out of shared infrastructure of a client on demand, for example a cache. It cannot opt out of the policy of the transport.
5. Declare each transport crate only in its client crate, for example `reqwest` in `clients-http`. A crate that only _configures_ a transport, for example `rustls`, is not a transport crate. Re-export it, so that the rest of the application uses its types through the re-export. When the macros of a transport crate name their own crate, for example `sqlx`, the client crate also re-exports the root of the transport crate (`pub use sqlx::*;`). Each crate of the application that uses these macros then declares the client crate under the name of the transport crate, for example `sqlx = { package = "clients-postgres", … }`.
6. Give out only types of the client crate that carry the policy, for example its own request builder. Never give out a type of a transport crate that holds or returns a client, for example `reqwest_middleware::ClientWithMiddleware` or `reqwest_middleware::RequestBuilder`.
7. Set each feature of a transport crate in its client crate, also a feature that only one crate of the application needs, for example `json` of `reqwest-middleware`.
8. Give each transport crate its entries in both checks, as the detail describes.

A client can hold these parts of the policy of its transport. Select only the parts that the project needs.

Potential settings of the transport:

1. the trust: the roots, pinned certificates, a client identity for mutual TLS and revocation lists;
2. the TLS versions and the cipher suites;
3. the timeouts and the limits of the connection pool;
4. a redirect policy, a proxy, a DNS resolver or fixed addresses for hosts;
5. the protocol, for example HTTP/2 only, compression and no cookie store.

Middleware:

1. tracing and metrics, and the propagation of a trace context or a deadline;
2. security headers;
3. retries and a circuit breaker;
4. a rate limit;
5. an allowlist of hosts;
6. a limit of the response size;
7. the redaction of secrets in logs;
8. an HTTP cache;
9. record and replay of fixtures, behind a Cargo feature that only dev-dependencies enable.

These checks enforce the layer:

1. `cargo deny --all-features check bans` finds each other crate that depends directly on a transport crate. Give each transport crate that the layer declares an entry in `[bans] deny` of `deny.toml`, also a crate that wraps another transport crate. Its `wrappers` list its client crate and each crate outside the workspace that depends directly on it, for example `reqwest-middleware` or `reqwest-retry` for `reqwest`.
2. `clippy::disallowed_methods` and `clippy::disallowed_types` find each place that builds or holds a bare client of a transport crate, also through the re-export. List each constructor of a client in `disallowed-methods` of `clippy.toml`, also a free function such as `reqwest::get`. List each type of a bare client and of its builder in `disallowed-types`, because `disallowed-methods` cannot name an impl of `Default`. Each client crate gets `#![expect(clippy::disallowed_methods, clippy::disallowed_types, reason = "the clients layer builds each client")]` at its root.

For `reqwest` with `reqwest-middleware`, `deny.toml`:

```toml
[bans]
deny = [
  { crate = "reqwest", wrappers = ["clients-http", "reqwest-middleware"] },
  { crate = "reqwest-middleware", wrappers = ["clients-http"] },
]
```

And `clippy.toml`:

```toml
disallowed-methods = [
  { path = "reqwest::Client::builder", reason = "the clients layer builds each client" },
  { path = "reqwest::Client::new", reason = "the clients layer builds each client" },
  { path = "reqwest::ClientBuilder::new", reason = "the clients layer builds each client" },
  { path = "reqwest::get", reason = "the clients layer builds each client" },
]
disallowed-types = [
  { path = "reqwest::Client", reason = "the clients layer builds each client" },
  { path = "reqwest::ClientBuilder", reason = "the clients layer builds each client" },
  { path = "reqwest_middleware::ClientBuilder", reason = "the clients layer builds each client" },
  { path = "reqwest_middleware::ClientWithMiddleware", reason = "the clients layer builds each client" },
]
```

## Invariant

Each transport crate has exactly one direct dependent among the members of the workspace: its client crate.

## Review

1. Each setting of the policy of a transport, for example the roots and the minimum TLS version.
2. Each middleware, and its position in the stack.
3. Each crate outside the workspace in the `wrappers` of a transport crate, for example an SDK of one API with its own transport.
4. The lists in `disallowed-methods` and `disallowed-types`: they hold each way to build a bare client of a transport crate.

## Rationale

In each project, a reviewer finds the policy of each transport only in its client crate. `cargo deny --all-features check bans` enforces that no other crate depends directly on a transport crate, and `clippy::disallowed_methods` and `clippy::disallowed_types` enforce that no other crate builds or holds a bare client. The rest of the application thus holds no client of a transport crate, and all crates that use one transport share one policy. The `Cargo.toml` of each crate shows the transports that the crate uses, and the crate compiles only these transports. A change of the policy, for example a new root certificate, changes one crate.

## Misapplications

1. A client of one API, for example of Stripe or of GitHub, is not a member of the clients layer, because it implements an API.

## Setup

When the project is a single package, make it a workspace first, with the package as a member. Create one client crate in `crates/clients/` for each transport, and add each crate to `members` in the `Cargo.toml` of the workspace. Add the entries of both checks to `deny.toml` and to `clippy.toml` at the root of the workspace. Set `disallowed_methods = "deny"` and `disallowed_types = "deny"` in `[workspace.lints.clippy]` of the `Cargo.toml` of the workspace, and add `[lints] workspace = true` to each member. Add `cargo deny --all-features check bans` to the checks of the project, and run clippy for all features, so that both checks also find a dependency behind a feature.

## Teardown

Copy each client, with its policy and the code of `clients` that it uses, into each crate that uses the client. Delete the directory `crates/clients/` and the entries of its crates in `members`. Delete the entries of the transport crates from `deny.toml` and from `clippy.toml`, and delete the lint levels of `disallowed_methods` and `disallowed_types`. Delete `deny.toml` or `clippy.toml` when the file is empty. When `deny.toml` has no other entry, delete `cargo deny --all-features check bans` from the checks of the project.
