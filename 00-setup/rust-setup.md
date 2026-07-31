# Rust Setup

## Learning objectives

- Install Rust via rustup
- Create and run a Cargo project
- Enable rust-analyzer in your editor
- Understand edition and toolchain basics

---

## Concept

| Tool | Role | Analogy |
|------|------|---------|
| **rustup** | Toolchain installer/manager | SDKMAN / pyenv |
| **rustc** | Compiler | `javac` / `go tool compile` |
| **cargo** | Build, run, test, deps | Maven + npm + go |
| **crates.io** | Package registry | Maven Central / PyPI |

Cargo is the center of gravity. You rarely invoke `rustc` directly.

---

## Comparison table

| Task | Java | Python | Go | Rust |
|------|------|--------|-----|------|
| Install | JDK | pyenv | go install | **rustup** |
| Project file | pom.xml | pyproject | go.mod | **Cargo.toml** |
| Run | mvn exec | python | go run | **cargo run** |
| Test | surefire | pytest | go test | **cargo test** |
| Fmt | spotless | black | gofmt | **cargo fmt** / rustfmt |
| Lint | checkstyle | ruff | vet | **cargo clippy** |

---

## Install

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# restart shell or: source "$HOME/.cargo/env"

rustc --version
cargo --version
rustup component add clippy rustfmt rust-analyzer
```

Windows: use `rustup-init.exe` from https://rustup.rs and install the MSVC build tools when prompted.

---

## Hello Cargo

```bash
cargo new hello_rust
cd hello_rust
cargo run
```

`src/main.rs` is your entry point. Dependencies go in `Cargo.toml` under `[dependencies]`.

---

## Editions

```toml
[package]
edition = "2021"
```

Editions are **opt-in compatibility epochs** — not like Python 2→3 breakage. Code from older editions still compiles; new editions unlock cleaner syntax gradually.

---

## Common pitfalls

| Pitfall | Fix |
|---------|-----|
| `cargo: command not found` | Source `~/.cargo/env`; restart terminal |
| Linking errors on Linux | Install `build-essential` / `gcc` |
| Editor red squiggles everywhere | Install rust-analyzer; open folder at crate root |
| Editing files outside a Cargo project | Prefer `cargo new` even for tiny experiments |
| Using nightly by accident | `rustup default stable` |

---

## Exercises

1. `cargo new temp_conv` and convert °C to °F from CLI args.  
2. Run `cargo clippy` and `cargo fmt`.  
3. Add dependency `regex = "1"` and match a simple pattern.

---

## Try it yourself

```bash
cargo new greet
# edit main to print Hello, {name} from args
cargo run -- Ada
```

---

## Key takeaways

- **rustup + cargo** are the whole toolchain story.  
- Prefer Cargo projects over lone `rustc` files.  
- Clippy + rustfmt are free senior review.

**Next:** [../01-ownership-and-borrowing/README.md](../01-ownership-and-borrowing/README.md)

**Hub:** [learning-path · Ruby & Rust setup](https://github.com/saurabhahuja71/learning-path/blob/main/tracks/ruby-and-rust/00-setup/overview.md)
