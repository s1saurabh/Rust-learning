# 05 — Collections and Iterators

## Learning objectives

- Use `Vec`, `HashMap`, `HashSet` effectively
- Chain iterator adapters (`map`, `filter`, `collect`)
- Understand ownership: `iter` vs `iter_mut` vs `into_iter`
- Map to Java Streams, Python iterators, Go range, Ruby Enumerable

---

## Concept

Rust iterators are **lazy** and zero-cost abstractions (after monomorphization). Pipelines look like Ruby/Java streams but respect ownership.

```rust
let v: Vec<_> = data.iter().filter(|x| **x > 0).map(|x| x * 2).collect();
```

| Method | Yields | Consumes collection? |
|--------|--------|----------------------|
| `.iter()` | `&T` | no |
| `.iter_mut()` | `&mut T` | no |
| `.into_iter()` | `T` | yes |

---

## Comparison table

| Idea | Java | Python | Go | Ruby | Rust |
|------|------|--------|-----|------|------|
| List | ArrayList | list | slice | Array | **Vec** |
| Map | HashMap | dict | map | Hash | **HashMap** |
| Pipeline | Stream | generator | for | Enumerable | **Iterator** |
| Eager/lazy | lazy streams | lazy gens | eager loops | eager (lazy opt) | **lazy** |

---

## Examples

```bash
cd 05-collections-and-iterators/examples && cargo run
```

---

## Common pitfalls

1. **Forgetting `collect`** — adapters are lazy; nothing runs until consumed.  
2. **Fighting borrow in loops** — use indices carefully or restructure.  
3. **`HashMap` key must be `Eq + Hash`** — derive them.  
4. **Cloning in hot loops** — prefer references.  
5. **Using `for i in 0..len` always** — iterators are often clearer and as fast.

---

## Exercises

1. Word count: `&str` → `HashMap<String, usize>`  
2. Filter even squares of 1..=20 into a `Vec`  
3. Implement sum via `fold` / `sum`

Solutions: [`../solutions/05-iter/`](../solutions/05-iter/)

---

## Try it yourself

Read lines from a string; return top-N most common words.

---

## Key takeaways

- Iterators are lazy pipelines with ownership-aware flavors.  
- `collect` is the common terminator.  
- Vec/HashMap cover 90% of needs.  
- Idiomatic Rust leans on iterators over manual index soup.

**Next:** [../06-concurrency-and-async/README.md](../06-concurrency-and-async/README.md)
