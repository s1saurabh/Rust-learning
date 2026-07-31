# 01 — Ownership and Borrowing

## Learning objectives

- Explain ownership, move semantics, and dropping
- Borrow immutably and mutably with confidence
- Read lifetime error messages without panic
- Map the model to Java/Python/Go GC references

> This is the chapter that makes or breaks Rust. Slow down. Re-type examples. Celebrate compiler errors — they are the curriculum.

---

## Concept (for GC veterans)

In Java/Python/Go/Ruby, many variables can point at the same heap object; the GC cleans up later.

In Rust, **every value has one owner**. Assigning a non-`Copy` value **moves** it; the old name is invalid. When the owner leaves scope, Rust calls `Drop` and frees resources **immediately**.

```text
Owner dies → value dies.
Want to share? Borrow (&T) or clone.
Want shared mutation across threads? That's later (Arc/Mutex).
```

### The three rules

1. Each value has a single owner.  
2. Only one owner at a time.  
3. When the owner goes out of scope, the value is dropped.

### Borrowing rules

1. Many immutable refs `&T` **or** one mutable ref `&mut T`.  
2. Refs must not outlive the data (lifetimes).

---

## Comparison table

| Idea | Java | Python | Go | Rust |
|------|------|--------|-----|------|
| Aliasing | free | free | free | controlled |
| Mutation + aliasing | free | free | free | exclusive `&mut` |
| Free memory | GC | GC | GC | drop at scope end |
| Null refs | null | None | nil | `Option` (later) |
| Deep copy | clone APIs | copy / deepcopy | assignment copies values | `.clone()` explicit |

---

## Why it works this way

Rust wants **memory safety without GC pauses** and **data-race freedom**. The borrow checker is a static proof that:

- no use-after-free  
- no double-free  
- no simultaneous mutable aliasing  

You pay at compile time instead of at 3am in production.

---

## Examples

```bash
cd 01-ownership-and-borrowing/examples
cargo run --bin move_semantics
cargo run --bin borrowing
cargo run --bin slices_and_lifetimes
```

| Bin | Topic |
|-----|--------|
| `move_semantics` | moves vs Copy |
| `borrowing` | & / &mut |
| `slices_and_lifetimes` | string slices + lifetime intro |

---

## Common pitfalls

1. **Trying to use a value after move** — borrow or clone.  
2. **Holding an immutable ref while mutably borrowing** — end the immutable borrow first (scope it).  
3. **Cloning everything** — compiles but misses the point; borrow first.  
4. **Thinking `&String` and `&str` are the same** — prefer `&str` in APIs.  
5. **Fighting the compiler without reading the full error** — `cargo` errors often suggest the fix.  
6. **Go map reference instincts** — Rust moves are closer to transferring unique ownership.

---

## Exercises

1. Write `fn total_length(a: &str, b: &str) -> usize` without taking ownership.  
2. Fix a function that tries to return a reference to a local `String` (don't — return `String`).  
3. Explain why `i32` is `Copy` but `String` is not.

Solutions: [`../solutions/01-ownership/`](../solutions/01-ownership/)

---

## Try it yourself

Implement a `first_word(s: &str) -> &str` that returns the first whitespace-separated word (classic book exercise).

---

## Key takeaways

- Ownership replaces GC bookkeeping with compile-time rules.  
- Prefer borrowing over cloning; prefer `&str` over `&String`.  
- Lifetimes describe **relationships between borrows**, not "how long in milliseconds."  
- If it compiles in safe Rust, a whole class of bugs is gone.

**Next:** [../02-structs-enums-and-pattern-matching/README.md](../02-structs-enums-and-pattern-matching/README.md)
