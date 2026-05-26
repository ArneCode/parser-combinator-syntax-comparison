# Parser combinator syntax comparison

Side-by-side examples of the same small grammars implemented with three Rust parser combinator libraries:

- [nom](https://github.com/rust-bakery/nom) 8
- [chumsky](https://github.com/zesterer/chumsky) 0.13
- [marser](https://github.com/ArneCode/marser) 0.1

Each library has two examples: a minimal dice notation parser and a slightly richer function-signature parser. The goal is to compare how each ecosystem expresses sequencing, repetition, optional parts, and whitespace—not to benchmark performance.

## Examples

| Example | Grammar | Libraries |
|---------|---------|-----------|
| `dice-*` | Dice rolls like `2d6`, `1d20` | nom, chumsky, marser |
| `signature-*` | `fn name(args)->ret` with lowercase idents (`IDENT = [a-z][a-z0-9]*`) | nom, chumsky, marser |

Source files live under [`examples/`](examples/).

## Running

Requires a recent stable Rust toolchain.

Run all examples and their built-in checks:

```bash
cargo run
```

Other CLI commands (implemented in [`src/main.rs`](src/main.rs)):

```bash
cargo run -- list              # list example names
cargo run -- all               # same as default
cargo run -- dice-nom          # run one example
cargo run -- help
```

Run a single example directly:

```bash
cargo run --example signature-chumsky
```

Each example’s `main` runs a few parse assertions and prints a line like `dice-nom: 2 ok` on success.

## AI assistance

AI tools were used while building this repository:
- this README
- **[`src/main.rs`](src/main.rs)** — the CLI that runs examples via `cargo run --example …`
- **`main` functions** in the example files — smoke tests that check sample inputs parse to the expected values
- **Parser implementations** — exploring idiomatic patterns. The example parsers themselves were written to illustrate each library’s style; AI was used to research and refine how to express them well.

If you find any examples that you think are not idiomatic of that library, please open an issue or a PR.