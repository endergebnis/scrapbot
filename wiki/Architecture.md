# Architecture

Scrapbot is three files that matter and one enum that does everything.

## The big picture

```
DISCORD GATEWAY
      │
      ▼
┌─────────────┐
│   main.rs   │  tokio runtime (2 workers, 2 MiB stacks), mimalloc, .env loading
└──────┬──────┘
       │
       ▼
┌─────────────┐
│   bot.rs    │  Serenity EventHandler — ready() and interaction_create()
└──────┬──────┘
       │
       ▼
┌─────────────────┐
│  ModuleKind     │  enum with one variant per module
│  ├─ Ping        │
│  ├─ YourModule  │  ← add new ones here
│  └─ ...         │
└─────────────────┘
       │
       ▼
┌─────────────────┐
│  ping.rs        │  implements name(), validate(), handles(), execute()
│  your_module.rs │
└─────────────────┘
```

## ModuleKind — the dispatch enum

This is the core of the architecture. Instead of `Box<dyn Module>` (which requires a vtable lookup and a heap allocation), every module is a variant on a plain enum:

```rust
pub enum ModuleKind {
    Ping(Ping),
    MyModule(MyModule),
}
```

Each dispatch method in `ModuleKind` is a `match` with one arm per variant:

```rust
impl ModuleKind {
    pub fn handles(&self, command_name: &str) -> bool {
        match self {
            Self::Ping(m) => m.handles(command_name),
            Self::MyModule(m) => m.handles(command_name),
        }
    }
}
```

Because the enum is `#[inline]` and the match arms are trivial, LLVM inlines the entire dispatch chain into the caller. An interaction goes from the gateway to your module's `execute()` with zero indirection.

## Validation at startup

When the bot starts:

1. `main.rs` builds an array of candidate modules.
2. Each module's `validate()` is called. If it returns `Err`, the module is dropped with a warning log.
3. Validated modules are passed to `Bot::new()`.
4. `bot.rs` calls `register_commands()` on every validated module during the `ready` event.
5. The bot enters the event loop. Every interaction hits `interaction_create()`, which does a linear scan over `self.modules` calling `handles()`.

The linear scan is intentionally simple. For a bot with 5–30 modules, a flat `&str` comparison in a small `Vec` is faster than a `HashMap` lookup (no hashing, no collision resolution, no allocation, fits in L1 cache).

## Why not a trait?

Rust traits with async methods require `async_trait` (which boxes futures) or nightly features. Both add overhead. An enum with explicit match arms compiles to a jump table — the compiler knows exactly which function is being called for each variant, so it can inline, constant-propagate, and dead-code-eliminate per variant.

## The event loop

`bot.rs` implements Serenity's `EventHandler` trait:

```
ready()
  └─ for each module: register_commands()  ← cold, runs once

interaction_create()
  └─ filter: only Interaction::Command
  └─ find module: linear scan over modules.handles(name)
  └─ call module.execute()
  └─ log errors, never crash
```

That's the whole bot. No middleware, no hooks, no plugin loader.
