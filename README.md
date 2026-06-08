# 🦀 scrapbot

> A stupidly fast Discord bot that fits in 200 MB of RAM and runs on CPU cycles you'll never notice.

Scrapbot is a modular slash-command bot built in Rust. It's designed to be lean, predictable, and easy to extend — you add a module, you add a match arm, it compiles, it works.

## Quick start

```bash
git clone https://github.com/endergebnis/scrapbot.git
cd scrapbot
cp .env.example .env       # edit and paste your Discord token
cargo run --release
```

You need a [Discord bot token](https://discord.com/developers/applications). The bot uses slash commands only, so you need the `applications.commands` scope when inviting it.

That's it. The bot connects, validates every module, registers `/ping`, and waits.

## What's inside

```
src/
  main.rs            # tokio runtime, mimalloc, .env loader, module validation
  bot.rs             # Serenity event loop → ModuleKind dispatch (zero-cost enum match)
  modules/
    mod.rs           # ModuleKind enum — add your module variant here
    ping.rs          # example module: /ping with round-trip timing
```

**No dynamic dispatch.** Every module is a variant on the `ModuleKind` enum. The compiler inlines the whole dispatch chain, so adding a module doesn't add indirection — just a match arm.

## Adding a module

1. Create `src/modules/your_module.rs` with a struct and these methods:
   - `name() -> &'static str`
   - `validate() -> Result<(), ModuleError>`
   - `handles(command_name: &str) -> bool`
   - `register_commands(ctx: &Context)` (async)
   - `execute(ctx: &Context, command: &CommandInteraction) -> Result<(), ModuleError>` (async)

2. Open `src/modules/mod.rs` and add a variant to `ModuleKind`, plus a match arm in each dispatch method.

3. Open `src/main.rs` and add your module to the `candidates` array.

4. `cargo build --release` — if it compiles, it's ready.

See `src/modules/ping.rs` for a minimal working example.

## Performance

| thing | number |
|---|---|
| RAM budget | < 200 MB steady state |
| Binary size | ~8 MB stripped |
| Dispatch | zero-cost enum match (no vtable, no boxing) |
| Allocator | mimalloc |
| LTO | fat, single codegen unit |
| Panic | abort |

The tokio runtime is tuned for I/O: 2 worker threads, 2 MiB stack each. Gateway intents are empty — slash commands don't need message content access.

## Environment

| variable | required | what |
|---|---|---|
| `DISCORD_TOKEN` | yes | your Discord bot token |
| `RUST_LOG` | no | tracing verbosity (default: `info`) |

Put them in `.env` or export them.

## License

MIT — do whatever you want.

---

📖 **[Wiki →](wiki/Home.md)** — architecture deep dive, module guide, and performance details.
