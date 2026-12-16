# AGENTS.md

Guidance for AI agents working in this repository.

## What this is

The muon digital data pipeline: a Cargo workspace of Rust binaries that consume muon detector data, transform it, and write NeXus (HDF5) files.
Components are independent processes communicating only via Kafka topics carrying messages in FlatBuffer schemas.

## Environment

- Nix is used to provide all development tooling and libraries.
  Wrap commands in `nix develop --command ...` (this is what CI does).
  A bare system Rust toolchain will **not** work out of the box.
- Rust toolchain pinned in `rust-toolchain.toml`: Rust **1.92**, edition **2024**, includes the `wasm32-unknown-unknown` target (needed by trace-viewer).

## Commands

```shell
cargo build --all-targets                   # build everything (CI uses --all-targets)
cargo test --all-targets                    # run all tests (CI uses --all-targets)
cargo clippy --all-targets -- -D warnings   # CI gate: zero warnings tolerated
treefmt                                     # format all code (rustfmt, alejandra for .nix, mdl for .md)
cargo deny check                            # license/advisory/ban audit (deny.toml at root)
```

- Single crate: `cargo build -p trace-to-events`, `cargo test -p nexus-writer`, etc.
- There are no separate `tests/` directories; tests are `#[cfg(test)]` modules in the same files as the code.
  Binary crates with file-format tests use checked-in fixtures in `<crate>/test_assets/` (e.g. `test.dat2`, `test.hdf5`).
- Local Kafka for development: Redpanda single broker per [Redpanda quickstart](https://docs.redpanda.com/current/get-started/quick-start/); examples throughout the READMEs use `localhost:19092`.

### Container images

One `Containerfile` at the root builds any binary crate via a build arg:

```shell
buildah build -t <component>:latest --build-arg component=<component-name> .
```

`<component-name>` is the package/binary name of any binary crate.
Containers run under `tini` and expect metrics at `OBSERVABILITY_ADDRESS` (default `0.0.0.0:9090`).

trace-viewer is the exception: it has its own `trace-viewer/Containerfile` (`buildah build -f trace-viewer/Containerfile -t trace-viewer:latest`) because it is built with `cargo leptos build --release`.

## Conventions

- Follow the [code style](`docs/style.md`).
- Use [semantic line breaks](https://sembr.org) for comments, inline markdown and markdown files.
- Prefer American spellings.
- Suggest relevant changes to `AGENTS.md`, but do not make them without asking.
- When writing unit tests, do not prefix function names with `test_`.
