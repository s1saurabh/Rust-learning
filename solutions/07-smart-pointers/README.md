# Smart pointer solutions

See `07-smart-pointers-and-memory/examples/src/main.rs` for:

- Recursive `List` with `Box`
- `Rc` shared ownership
- Parent/child with `Weak` to avoid cycles

When to choose `Arc<Mutex<T>>` vs channels:

- **Channels** when you can transfer ownership of messages (clearer graphs).
- **Arc\<Mutex\>** when many tasks must mutate the same structure in place.
