# Rust notes

## Where the architecture shows

- **Composition root:** `src/main.rs` and `src/bin/*.rs`, where adapters are constructed
  and handed to the application as trait objects or generic parameters.
- **Workspaces:** the root `Cargo.toml` `[workspace] members`. Crates named after their
  role (`*_domain`, `*_app`, `*_adapter_*`, `*-cli`) map by name; a crate's own
  `Cargo.toml` `[dependencies]` shows its allowed edges.
- **Ports:** traits declared in the core and implemented (`impl Port for Adapter`) in an
  adapter. Zoner records implementations, so `implements:` selectors and the
  `port_has_impl` check see them.
- **Boundaries already declared:** workspace dependency rules in CI (`cargo deny`,
  custom `xtask` layer checks) and ADRs.

## Mapping pitfalls

- `mod` declarations decide which files exist as modules: a file without a `mod`
  declaration is not compiled and is not a dependency.
- `use crate::...` inside `#[cfg(test)]` modules still counts; tests in `tests/` and
  benches are rarely part of a role.
- Macros can hide imports; check the expanded paths the report shows.

## Scaffold stubs

For a folder inside one crate (`src/domain`): create `src/domain/mod.rs` with a doc
comment (not `src/domain.rs`, which sits outside the folder the role selects), and
declare it from `src/lib.rs`, or from the parent folder's `mod.rs` for a nested folder
(`pub mod inbound;` in `src/ports/mod.rs`):

```rust
//! Domain: entities, value objects and domain rules. No IO or adapter imports.
```

```rust
pub mod domain;
```

For a folder that is a crate (`crates/billing/src`): create the crate's `Cargo.toml`
and `src/lib.rs`, and add the crate to the workspace `members`. For a role that selects
by file name (a `file` in the layout), create that file. Binaries go in `src/bin/<name>.rs`
with `fn main()`.

`in` is a Rust keyword (a module named `in` needs `r#in`), so the layouts use `inbound`
and `outbound` (`src/ports/inbound`, `src/adapters/inbound/cli`). `src/lib.rs` and the
`mod.rs` of folders that hold no role of their own (`src/ports/mod.rs`,
`src/adapters/mod.rs`) only declare modules: a greenfield capture maps them to
`bootstrap`. Keep them to `pub mod` lines.
