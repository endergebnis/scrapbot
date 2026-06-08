# Performance

Scrapbot is built to stay under 200 MB of RAM at steady state. Every design choice is made with that ceiling in mind.

## Current numbers

| metric | value |
|---|---|
| Binary size | ~8 MB (stripped, LTO-fat) |
| RAM target | < 200 MB steady state |
| Threads | 2 tokio workers + a few I/O driver threads |
| Stack per thread | 2 MiB (default is 8 MiB) |

## Zero-cost dispatch

No `Box<dyn Trait>`, no `async_trait` boxing. The `ModuleKind` enum compiles to a jump table. An interaction goes from gateway → dispatch → your `execute()` with zero allocations and one predictably-branchable match.

## Allocator

[mimalloc](https://github.com/microsoft/mimalloc) is set as the global allocator. It's faster than the system allocator for short-lived allocations (which is most of what a Discord bot does — allocate a response, send it, drop it).

```rust
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
```

## Release profile

```toml
[profile.release]
opt-level = 3      # max optimization
lto = "fat"        # cross-crate inlining
codegen-units = 1  # single compilation unit for max inlining
panic = "abort"    # no unwind tables, smaller binary
strip = "symbols"  # remove debug symbols
```

## Tokio tuning

```rust
tokio::runtime::Builder::new_multi_thread()
    .worker_threads(2)             // Discord bots are I/O bound
    .max_blocking_threads(16)      // default is 512, we don't need that many
    .thread_stack_size(2 * 1024 * 1024)  // 2 MiB instead of 8 MiB saves ~12 MiB RSS
```

## Hot/cold code separation

- `#[cold]` on `register_commands()` and `ready()` — the compiler moves these out of the hot icache region, so the interaction pipeline stays dense.
- `#[inline]` on every dispatch method — `handles()`, `name()`, `validate()` are all single-digit instructions, so inlining is always a win.

## What we avoid

| thing | why |
|---|---|
| `async_trait` | boxes every future. The enum dispatch doesn't need it. |
| `Box<dyn Trait>` | vtable + heap allocation per module. Not needed. |
| `String` for constants | `&'static str` is zero-cost. All command names, descriptions, embed titles live in `.rodata`. |
| `HashMap` for command dispatch | Hashing is more expensive than a linear `&str == &str` scan across 5–30 items. |
| `Arc<Mutex<T>>` | No shared mutable state in the current design. If added later, prefer `AtomicBool` or `tokio::sync::RwLock`. |
| Large stack frames | Keep module structs under 64 bytes (one cache line). `Ping` is literally zero bytes. |

## How to profile

```bash
# CPU profiling
samply record -- cargo run --release

# Heap profiling
cargo run --release &
heaptrack -p $!

# Benchmark (requires nightly)
cargo +nightly bench
```

## Adding state to a module

If your module needs shared state (e.g., a database connection or a cache), store it in the module struct:

```rust
pub struct DatabaseModule {
    pool: sqlx::PgPool,  // heap-allocated, but only once
}
```

The struct is stored inline in the `ModuleKind` enum. If it's larger than a few words, box the internals:

```rust
pub struct LargeModule {
    inner: Box<LargeModuleData>,  // 8 bytes on the stack, rest on the heap
}
```

This keeps the enum discriminant small and the match fast.
