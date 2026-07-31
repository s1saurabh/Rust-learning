# 04 — Error Handling with Result and Option

## Learning objectives

- Use `Option` for absence and `Result` for recoverable errors
- Propagate errors with `?`
- Design custom error types
- Map to exceptions (Java/Python/Ruby) and Go `error`

---

## Concept

```rust
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
```

- **`None`** is not an error — it's missing data.  
- **`Err`** is a failure that callers should handle.  
- **`panic!` / `unwrap`** are for bugs or examples, not library boundaries.

The `?` operator: early-return `Err` (or `None` in Option-returning fns) after converting via `From`.

---

## Comparison table

| Idea | Java | Python | Go | Rust |
|------|------|--------|-----|------|
| Absence | Optional / null | None | zero / ok | **Option** |
| Error value | exceptions | exceptions | `error` | **Result** |
| Propagate | throw | raise | `if err != nil` | **`?`** |
| Must handle | checked (some) | no | convention | types force care |

---

## Examples

```bash
cd 04-error-handling-with-result-option/examples && cargo run
```

---

## Common pitfalls

1. **`unwrap()` in library code** — return `Result` instead.  
2. **Using `Option` for errors** — loses error context; use `Result`.  
3. **Stringly-typed errors only** — fine for small CLIs; apps want structured errors (`thiserror`).  
4. **Ignoring `Result` with `let _ = ...`** — compiler warns; handle it.  
5. **Expecting exceptions** — change mental model; signatures document failure.

---

## Exercises

1. `fn parse_port(s: &str) -> Result<u16, String>`  
2. Chain file read + parse with `?` in `main -> Result<(), Box<dyn Error>>`  
3. Convert `Option` to `Result` with `ok_or`

Solutions: [`../solutions/04-errors/`](../solutions/04-errors/)

---

## Try it yourself

Write a config loader that returns custom `ConfigError` for missing file vs bad JSON (use `serde_json` optionally later; string parse is fine).

---

## Key takeaways

- `Option` ≠ `Result`.  
- `?` is the ergonomic partner of Go's err checks.  
- Panic for bugs; Result for reality.  
- Error types are part of your API design.

**Next:** [../05-collections-and-iterators/README.md](../05-collections-and-iterators/README.md)
