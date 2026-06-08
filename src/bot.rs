use serenity::all::{Client, Context, EventHandler, GatewayIntents, Interaction, Ready};
use tracing::{info, error, instrument};
use crate::modules::ModuleKind;

/// Holds all loaded (validated) modules and dispatches interactions.
pub struct Bot {
    modules: Vec<ModuleKind>,
}

impl Bot {
    #[inline]
    pub fn new(modules: Vec<ModuleKind>) -> Self {
        Self { modules }
    }

    /// Build and start the Serenity client. Blocks until the bot shuts down.
    pub async fn run(self, token: &str) -> anyhow::Result<()> {
        let intents = GatewayIntents::empty();

        let mut client = Client::builder(token, intents)
            .event_handler(self)
            .await?;

        info!("Bot connected, starting event loop");
        client.start().await?;
        Ok(())
    }
}

#[serenity::async_trait]
impl EventHandler for Bot {
    #[cold]
    #[instrument(skip_all)]
    async fn ready(&self, ctx: Context, ready: Ready) {
        info!(
            user = %ready.user.name,
            guilds = ready.guilds.len(),
            "Online"
        );

        for module in &self.modules {
            if let Err(e) = module.validate() {
                error!(module = module.name(), error = %e, "Validation failed — skipped");
                continue;
            }
            module.register_commands(&ctx).await;
        }
    }

    #[instrument(skip_all)]
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        let command = match interaction {
            Interaction::Command(cmd) => cmd,
            _ => return,
        };

        let name = &command.data.name;
        // Zero-cost linear scan: the modules Vec is small, inlining wins over hashing.
        let module = self.modules.iter().find(|m| m.handles(name));

        match module {
            Some(m) => {
                if let Err(e) = m.execute(&ctx, &command).await {
                    error!(module = m.name(), user = %command.user.id, error = %e, "Command failed");
                }
            }
            None => {
                tracing::warn!(command = name, "No handler");
            }
        }
    }
}
