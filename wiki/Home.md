# scrapbot

> A stupidly fast Discord bot that fits in 200 MB of RAM and runs on CPU cycles you'll never notice.

Scrapbot is a modular slash-command Discord bot written in Rust. It's built to be lean, predictable, and trivial to extend.

**Why scrapbot?**

- **Zero-cost dispatch.** Every module is an enum variant — no `Box<dyn Trait>`, no vtable, no dynamic allocation on the interaction path. The compiler inlines the whole chain.
- **Runs on nothing.** 2 worker threads, 2 MiB stacks, mimalloc. Steady state under 200 MB.
- **One file per module.** Add `your_module.rs`, add a match arm, done. No config, no registration boilerplate, no DI framework.
- **Embeds only.** Every response is a Discord embed. No raw text, no surprises.

## Who is this for?

People who want a Discord bot that does exactly what they tell it to, doesn't randomly eat 500 MB of RAM, and doesn't require reading three layers of abstraction to add a new command.

## What can it do right now?

`/ping` — returns round-trip latency in an embed. That's it. But the architecture is the point.

## Where to go next

- [[Adding a Module]] — write your first command in 5 minutes
- [[Architecture]] — how the enum dispatch, validation, and event loop fit together
- [[Performance]] — how the bot stays under 200 MB and why each choice matters
