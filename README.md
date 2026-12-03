# Programming Language Translations

A collection of programs translated from C, Python, Java, and Go into Rust. The goal is to preserve each program's intended behavior while exploring how the same ideas are expressed across different languages.

## Supported languages

- **C**, **Python**, **Java**, and **Go**: original programs.
- **Rust**: translated implementations.

Each language directory contains a README describing what belongs there. No example programs are included in this repository scaffold.

## Repository structure

```text
programming_languages/
├── c/                      # Original C programs
├── python/                 # Original Python programs
├── java/                   # Original Java programs
├── go/                     # Original Go programs
├── rust/                   # Rust translations and Cargo project
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── src/
│       └── main.rs
└── .github/
    └── workflows/
        └── rust.yml        # Rust formatting, check, test, and lint CI
```

## Prerequisites

- A stable [Rust toolchain](https://www.rust-lang.org/tools/install), including Cargo.
- Git to clone the repository.

## Run Rust programs

From the repository root:

```sh
cd rust
cargo run
```

As translations are added, run an individual binary with Cargo's `--bin` option if the project contains multiple binaries.

## Run tests

From the `rust/` directory:

```sh
cargo test
```

GitHub Actions also checks formatting, compilation, tests, and Clippy on pushes and pull requests.

## Contributing

- Keep each original program in its matching source-language directory.
- Add the corresponding Rust translation under `rust/`.
- Preserve the original program's behavior and document meaningful differences or language-specific assumptions.
- Keep changes focused, format Rust code with `cargo fmt`, and run `cargo test` and `cargo clippy -- -D warnings` before opening a pull request.
- Do not commit credentials, private keys, or local environment files.

## License

No license has been selected for this repository yet. A `LICENSE` file should be added once the project owner chooses the terms; until then, do not assume the contents are licensed for reuse.
