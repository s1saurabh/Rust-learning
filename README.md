# Rust Learning (Rust From Scratch)

> Ownership, traits, and fearless concurrency for engineers who already know Java, Python, or Go.  
> GitHub: **[saurabhahuja71/Rust-learning](https://github.com/saurabhahuja71/Rust-learning)**  
> Sister repo: **[ruby-from-scratch](https://github.com/saurabhahuja71/ruby-from-scratch)** · Path hub: **[learning-path](https://github.com/saurabhahuja71/learning-path)**  
> Track map & comparisons: [learning-path/tracks/ruby-and-rust](https://github.com/saurabhahuja71/learning-path/tree/main/tracks/ruby-and-rust)

Rust is the language that refuses to let your bugs ship. There is no GC, no data races in safe code, and a compiler that reads like a pedantic senior pair-programmer.

This curriculum assumes you already know how to program. We spend our energy on **ownership**, **traits**, **Result/Option**, iterators, async, and smart pointers — the concepts that feel alien coming from GC languages.

---

## Prerequisites

- Comfortable in Java, Python, Go, or similar
- Terminal + Git + editor with **rust-analyzer** recommended
- See [00-setup/rust-setup.md](./00-setup/rust-setup.md)

---

## How to use this repository

1. Complete setup (`rustup`, `cargo`)  
2. Chapters **in order** — ownership first is non-negotiable  
3. Type examples; read every compiler error  
4. Exercises before `solutions/`  
5. Ship a project from `projects/`  

### Suggested pace

| Pace | Schedule |
|------|----------|
| **Intensive** | 1 chapter/day; re-read ownership if needed (~2–3 weeks) |
| **Steady** | Ownership week + one chapter every 2–3 days (~5 weeks) |
| **After Ruby** | Follow hub Option A |

---

## Table of contents

| # | Chapter | Run |
|---|---------|-----|
| 0 | [Setup](./00-setup/rust-setup.md) | `rustc --version` |
| 1 | [Ownership & borrowing](./01-ownership-and-borrowing/README.md) | `cargo run` in chapter examples |
| 2 | [Structs, enums, match](./02-structs-enums-and-pattern-matching/README.md) | `cargo run` |
| 3 | [Traits & generics](./03-traits-and-generics/README.md) | `cargo run` |
| 4 | [Result & Option](./04-error-handling-with-result-option/README.md) | `cargo run` |
| 5 | [Collections & iterators](./05-collections-and-iterators/README.md) | `cargo run` |
| 6 | [Concurrency & async](./06-concurrency-and-async/README.md) | `cargo run` |
| 7 | [Smart pointers & memory](./07-smart-pointers-and-memory/README.md) | `cargo run` |
| P | [Projects](./projects/README.md) | `cargo run` per project |

---

## Learning path link

→ **[learning-path · Ruby & Rust track](https://github.com/saurabhahuja71/learning-path/tree/main/tracks/ruby-and-rust)**  
→ Hub home: **[saurabhahuja71/learning-path](https://github.com/saurabhahuja71/learning-path)**

Compare with Ruby: **[ruby-from-scratch](https://github.com/saurabhahuja71/ruby-from-scratch)**

---

## How to run examples

Each chapter with code has a small Cargo project under `examples/` or is a multi-bin crate.

```bash
# Ownership chapter
cd 01-ownership-and-borrowing/examples
cargo run --bin move_semantics
cargo run --bin borrowing

# Projects
cd projects/cli-todo && cargo run -- list
cd projects/grep-lite && cargo run -- error Cargo.toml
cd projects/async-fetcher && cargo run
```

**Edition:** 2021 (compatible with newer editions as they stabilize). Prefer a recent stable toolchain (1.70+).

---

## Repository layout

```text
rust-from-scratch/
├── README.md
├── 00-setup/
├── 01-ownership-and-borrowing/ … 07-smart-pointers-and-memory/
├── projects/
├── solutions/
└── .gitignore
```

---

## Contribution

See [CONTRIBUTING.md](./CONTRIBUTING.md).

## Author

**Saurabh Ahuja** ([@saurabhahuja71](https://github.com/saurabhahuja71))

- Website: [www.onenova.in](http://www.onenova.in)
- Learning hub: [learning-path](https://github.com/saurabhahuja71/learning-path)
- LinkedIn: [saurabhahuja71](https://linkedin.com/in/saurabhahuja71)

## License

MIT
