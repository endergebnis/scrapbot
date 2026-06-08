# Adding a Module

This takes about 5 minutes. You write one Rust file, add a match arm in two places, and compile. No config files, no registration boilerplate.

## Step 1: Write your module

Create `src/modules/your_module.rs`. Your struct needs five methods and one async method:

```rust
use serenity::all::{Context, CommandInteraction, CreateCommand, CreateEmbed,
    CreateEmbedFooter, CreateInteractionResponse, CreateInteractionResponseMessage};
use crate::modules::ModuleError;

pub struct MyModule;

impl MyModule {
    pub const fn new() -> Self { Self }

    pub fn name(&self) -> &'static str { "my-module" }

    pub fn handles(&self, cmd: &str) -> bool { cmd == "mycommand" }

    pub fn validate(&self) -> Result<(), ModuleError> { Ok(()) }

    // cold path — only runs once on startup
    #[cold]
    pub async fn register_commands(&self, ctx: &Context) {
        let cmd = CreateCommand::new("mycommand")
            .description("Does something useful");
        serenity::all::Command::create_global_command(&ctx.http, cmd).await.ok();
    }

    // hot path — runs on every interaction
    pub async fn execute(
        &self, ctx: &Context, command: &CommandInteraction
    ) -> Result<(), ModuleError> {
        let embed = CreateEmbed::new()
            .title("It works!")
            .color(0x57_F2_87);

        let response = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new().add_embed(embed)
        );

        command.create_response(&ctx.http, response).await
            .map_err(|e| ModuleError::Execution(e.into()))
    }
}
```

## Step 2: Add a variant to `ModuleKind`

Open `src/modules/mod.rs`. Add your import and a variant:

```rust
// at the top
pub mod ping;
pub mod your_module;          // ← add this

// in the ModuleKind enum
pub enum ModuleKind {
    Ping(Ping),
    MyModule(MyModule),       // ← add this
}

// then add a match arm in EVERY dispatch method:

// name()
MyModule(m) => m.name(),

// validate()
MyModule(m) => m.validate(),

// register_commands()
MyModule(m) => m.register_commands(ctx).await,

// handles()
MyModule(m) => m.handles(command_name),

// execute()
MyModule(m) => m.execute(ctx, command).await,
```

That's one line per method. The compiler will yell at you if you miss one.

## Step 3: Register it in `main.rs`

```rust
use crate::modules::your_module::MyModule;
// ...
let candidates = [
    ModuleKind::Ping(Ping::new()),
    ModuleKind::MyModule(MyModule::new()),  // ← add this
];
```

## Step 4: Build

```bash
cargo build --release
```

Zero warnings, it compiles, it's deployed. The bot validates your module at startup. If `validate()` returns an error, the module is skipped — the bot keeps running.

## Performance notes

- Your struct should be small. If it's just marker methods with no state (like `Ping`), it's a zero-sized type — costs nothing.
- `handles()` is called on every interaction. Make it fast: compare an `&str`, return a bool. No allocations.
- `execute()` is the hot path. No `.clone()`, no `String` allocations for static text. Use `&'static str` for titles, descriptions, error messages.
- `register_commands()` is `#[cold]` — the compiler moves it out of the hot icache region.
