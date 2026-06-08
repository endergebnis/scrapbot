# Contributing

Hey, thanks for being here. Adding to scrapbot is straightforward — it's a flat enum dispatch, so the surface area is tiny.

## Adding a module

1. Create `src/modules/your_module.rs`. Your struct should implement these methods (see `ping.rs` for a worked example):
   - `name() -> &'static str`
   - `validate() -> Result<(), ModuleError>`
   - `handles(command_name: &str) -> bool`
   - `register_commands(ctx: &Context)` — async
   - `execute(ctx: &Context, command: &CommandInteraction) -> Result<(), ModuleError>` — async

2. In `src/modules/mod.rs`, add your variant to `ModuleKind` and a match arm to every dispatch method.

3. In `src/main.rs`, add your module to the `candidates` array.

4. Run `cargo build --release` and `cargo clippy -- -D warnings`. If it's green, you're good.

## Performance rules

- No `.clone()` in hot paths. Borrow or use `Cow<str>`.
- String constants are `&'static str`. Don't allocate `String` for things that never change.
- Call `.with_capacity()` on any `Vec` or `String` that grows.
- Keep module structs small — ideally a single cache line (64 bytes).
- `#[inline]` on dispatch methods, `#[cold]` on error paths.

## Style

- `cargo fmt` before committing.
- Log with `tracing` macros, not `println!` or `log`.
- Slash commands only. Embeds only. No plain-text messages.

## License

By contributing, you agree that your code will be licensed under MIT.
