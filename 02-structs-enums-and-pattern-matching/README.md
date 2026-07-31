# 02 — Structs, Enums, and Pattern Matching

## Learning objectives

- Define structs and implement methods with `impl`
- Model data with enums (sum types / ADTs)
- Use `match`, `if let`, and destructuring idiomatically
- Map to Java records/sealed classes, Python dataclasses, Go structs+interfaces

---

## Concept

**Structs** group data (like Go structs / Java records).  
**Enums** in Rust are **tagged unions** — each variant can carry different data. Far more powerful than Java/C enums of integers.

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}
```

**Pattern matching** forces you to handle variants — the compiler checks exhaustiveness.

---

## Comparison table

| Idea | Java | Python | Go | Rust |
|------|------|--------|-----|------|
| Product type | class/record | dataclass | struct | `struct` |
| Sum type | sealed class / Optional | Union | interface + types | **`enum`** |
| Switch | switch / pattern match | match (3.10) | switch | **`match`** |
| Null | null | None | nil | `None` in Option |
| Methods | on class | on class | on type | `impl` blocks |

---

## Examples

```bash
cd 02-structs-enums-and-pattern-matching/examples
cargo run --bin structs
cargo run --bin enums_match
```

---

## Common pitfalls

1. **Treating enums like C enums** — Rust variants are full data types.  
2. **Forgetting `#[derive(Debug)]`** — needed for `{:?}` printing.  
3. **Partial `match` without `_`** — compiler will stop you (good).  
4. **Huge nested matches** — extract functions; use `if let` for one-variant cases.  
5. **Go embedding ≠ inheritance** — Rust has neither classic inheritance nor embedding the same way.

---

## Exercises

1. Model `Shape::Circle { r }` / `Rectangle { w, h }` with an `area()` method.  
2. Parse a simple traffic light enum with `next()`.  
3. Use `match` on `Option` without calling `unwrap`.

Solutions: [`../solutions/02-structs/`](../solutions/02-structs/)

---

## Try it yourself

Build a `Cmd` enum for a CLI (`Add(String)`, `List`, `Done(u32)`) and match in `main`.

---

## Key takeaways

- Structs = data; `impl` = behavior.  
- Enums + match = correct-by-construction state machines.  
- Exhaustiveness is a feature — let it guide design.  
- Prefer enums over boolean soup and null flags.

**Next:** [../03-traits-and-generics/README.md](../03-traits-and-generics/README.md)
