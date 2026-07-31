# 03 — Traits and Generics

## Learning objectives

- Write traits and implement them for types
- Use generics with trait bounds
- Understand associated types vs generic parameters
- Map to Java interfaces, Python Protocols, Go interfaces

---

## Concept

**Traits** define shared behavior (like interfaces), but can also provide default methods and be implemented for types you don't own (orphan rules apply).

**Generics** write code over many types without runtime boxing (unless you use `dyn Trait`).

```rust
fn notify(item: &impl Summary) { ... }
fn notify<T: Summary>(item: &T) { ... } // equivalent shape
```

**Associated types** (e.g. `Iterator::Item`) fix a type inside the trait implementation — cleaner than extra generic params when there's one natural choice.

---

## Comparison table

| Idea | Java | Python | Go | Rust |
|------|------|--------|-----|------|
| Interface | interface | Protocol/ABC | interface | **trait** |
| Generics | `<T>` | typing | type params | `<T>` |
| Default methods | default | mixin | — | default in trait |
| Dynamic dispatch | interfaces | duck + ABC | interfaces | `dyn Trait` |
| Static dispatch | generics | — | generics | monomorphized generics |

---

## Examples

```bash
cd 03-traits-and-generics/examples && cargo run
```

---

## Common pitfalls

1. **Orphan rule** — can't impl foreign trait for foreign type.  
2. **`dyn Trait` needs indirection** — `Box<dyn Trait>` or `&dyn Trait`.  
3. **Over-bounding** — only require traits you call.  
4. **Go interface empty interface** — prefer generics/`impl Trait` over `Box<dyn Any>`.  
5. **Confusing associated type with generics** — associated type = chosen by impl; generic = chosen by caller.

---

## Exercises

1. Trait `Area` with `fn area(&self) -> f64` for Circle and Rectangle.  
2. Generic `largest<T: PartialOrd + Copy>(list: &[T]) -> T`.  
3. Implement `Display` for a small struct.

Solutions: [`../solutions/03-traits/`](../solutions/03-traits/)

---

## Try it yourself

Define `trait Repository { type Item; fn get(&self, id: u64) -> Option<Self::Item>; }`.

---

## Key takeaways

- Traits = behavior contracts + abstraction boundary.  
- Generics monomorphize — fast, may increase code size.  
- `impl Trait` in args is ergonomic sugar for bounds.  
- Associated types simplify traits like Iterator.

**Next:** [../04-error-handling-with-result-option/README.md](../04-error-handling-with-result-option/README.md)
