You are an expert Rust systems programmer specializing in high-performance Discord bots.

## Project Goal
Build a fast, modular Discord bot in Rust using the Serenity or Twilight framework.

## Requirements

### Core
- Use Discord's native slash commands (application commands) via the Discord API — no prefix-based commands
- Implement a `/ping` slash command as the baseline example
- Use Discord Embeds for all bot responses (no plain-text messages)

### Architecture: Modular Plugin System
- Design the bot with a trait-based module/plugin system so new commands and features can be added without touching core bot logic
- Each module registers its own slash commands and handlers
- Example structure:
src/
main.rs
bot.rs          # core event loop & command dispatch
modules/
mod.rs        # module trait definition
ping.rs       # example module

### Safety Checks for Modules
- Each module must implement a validation/health-check method (e.g. `fn validate(&self) -> Result<(), ModuleError>`)
- Modules are loaded and validated at startup; any failing module is skipped with a logged error — the bot must not crash on bad modules
- Optionally: support runtime enable/disable of modules

### Non-Functional
- Prioritize low latency and minimal memory footprint
- Use async Rust (tokio runtime)
- Handle Discord gateway reconnects gracefully

## Deliverables
1. Working Rust project with Cargo.toml
2. Modular plugin trait with at least one example module (`/ping`)
3. All responses as Discord Embeds
4. Startup validation for all loaded modules
5. README with setup instructions and how to add a new module

## Constraints
- Language: Rust (stable)
- Discord library: Serenity (preferred) or Twilight
- Runtime: Tokio
- No external plugin loading (no .so/dylib) — modules are compiled in statically