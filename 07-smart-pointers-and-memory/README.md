# 07 — Smart Pointers and Memory

## Learning objectives

- Use `Box`, `Rc`, `Arc`, `RefCell` for the right reasons
- Explain interior mutability
- Recognize reference cycles and `Weak`
- Map to Java references, Python refcount, Go pointers

---

## Concept

| Pointer | Owns? | Shared? | Thread-safe? | Mutability |
|---------|-------|---------|--------------|------------|
| **`Box<T>`** | yes | no | yes (if T is) | via ownership / mut |
| **`Rc<T>`** | shared ownership | single-thread | no | only with interior mut |
| **`Arc<T>`** | shared ownership | multi-thread | yes | with Mutex/RwLock often |
| **`RefCell<T>`** | borrow rules at **runtime** | — | no | interior mutability |

**Interior mutability**: mutate through a shared reference when the type proves safety (runtime borrow flags for `RefCell`, atomics/mutexes for multi-thread).

```rust
// Linked list-ish recursive type needs Box for known size
enum List {
    Cons(i32, Box<List>),
    Nil,
}
```

---

## Comparison table

| Idea | Java | Python | Go | Rust |
|------|------|--------|-----|------|
| Heap alloc | `new` | always objects | pointers/escape | **Box** / Vec / String |
| Shared ownership | GC refs | refcount+GC | GC refs | **Rc/Arc** |
| Mutability | free | free | free | default immutable |
| Runtime borrow check | — | — | — | **RefCell** |

---

## Examples

```bash
cd 07-smart-pointers-and-memory/examples && cargo run
```

---

## Common pitfalls

1. **`Rc` across threads** — use `Arc`.  
2. **`RefCell` borrow panics** — runtime equivalent of borrow checker; still can panic.  
3. **`Rc` cycles leak** — break with `Weak`.  
4. **Boxing everything** — only when you need heap/indirection/recursion.  
5. **Thinking `RefCell` is free mutability** — single-threaded only; prefer redesign first.

---

## Exercises

1. Build a recursive `List` with `Box`.  
2. Share a graph node with `Rc<RefCell<_>>` (single-thread).  
3. Explain when you'd pick `Arc<Mutex<T>>` vs channels.

Solutions: [`../solutions/07-smart-pointers/`](../solutions/07-smart-pointers/)

---

## Try it yourself

Implement a simple tree where children are `Vec<Rc<Node>>` and parent is `Weak<Node>`.

---

## Key takeaways

- `Box` for heap & recursive types.  
- `Rc`/`Arc` for shared ownership.  
- `RefCell` for interior mutability (single-thread).  
- Prefer simple ownership graphs; smart pointers are tools, not defaults.

**Next:** [../projects/README.md](../projects/README.md)
