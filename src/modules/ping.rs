use serenity::all::{
    CommandInteraction, Context, CreateCommand, CreateEmbed, CreateEmbedFooter,
    CreateInteractionResponse, CreateInteractionResponseMessage, Timestamp,
};
use tracing::instrument;
use crate::modules::ModuleError;

/// Zero-allocation struct — no fields, no heap, no Drop glue.
pub struct Ping;

impl Ping {
    #[inline]
    pub const fn new() -> Self {
        Self
    }

    #[inline]
    pub fn name(&self) -> &'static str {
        "ping"
    }

    #[cold]
    #[instrument(skip_all)]
    pub async fn register_commands(&self, ctx: &Context) {
        let cmd = CreateCommand::new("ping")
            .description("Pong! Checks bot latency.");

        if let Err(e) = serenity::all::Command::create_global_command(&ctx.http, cmd).await {
            tracing::error!(error = %e, "Failed to register /ping");
        }
    }

    #[inline]
    pub fn handles(&self, command_name: &str) -> bool {
        command_name == "ping"
    }

    #[instrument(skip_all, fields(user = %command.user.id))]
    pub async fn execute(
        &self,
        ctx: &Context,
        command: &CommandInteraction,
    ) -> Result<(), ModuleError> {
        // Round-trip latency from Discord snowflake timestamp to now
        let rtt = {
            let created_sec = command.id.created_at().unix_timestamp();
            let now_sec = Timestamp::now().unix_timestamp();
            let diff = (now_sec as i128 - created_sec as i128) * 1000;
            format!("{}ms", diff.max(0))
        };

        let embed = CreateEmbed::new()
            .title("🏓 Pong!")
            .color(0x57_F2_87)
            .field("Round Trip", &rtt, true)
            .footer(CreateEmbedFooter::new("Powered by Rust 🦀"));

        let response = CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new()
                .add_embed(embed)
                .ephemeral(false),
        );

        command
            .create_response(&ctx.http, response)
            .await
            .map_err(|e| ModuleError::Execution(e.into()))
    }

    #[inline]
    pub const fn validate(&self) -> Result<(), ModuleError> {
        Ok(())
    }
}
