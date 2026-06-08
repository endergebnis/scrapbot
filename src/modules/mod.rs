use serenity::all::{Context, CommandInteraction};
use crate::modules::ping::Ping;

/// Error type for module validation and execution failures.
#[derive(Debug)]
#[allow(dead_code)] // Validation variant used by module authors
pub enum ModuleError {
    Validation(&'static str),
    Execution(anyhow::Error),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Validation(msg) => write!(f, "validation: {msg}"),
            Self::Execution(err) => write!(f, "execution: {err}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Zero-cost enum dispatch — each variant wraps a module.
/// New modules add a variant here and to every match arm below.
pub enum ModuleKind {
    Ping(Ping),
}

impl ModuleKind {
    #[inline]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Ping(m) => m.name(),
        }
    }

    #[inline]
    pub fn validate(&self) -> Result<(), ModuleError> {
        match self {
            Self::Ping(m) => m.validate(),
        }
    }

    #[inline]
    pub async fn register_commands(&self, ctx: &Context) {
        match self {
            Self::Ping(m) => m.register_commands(ctx).await,
        }
    }

    #[inline]
    pub fn handles(&self, command_name: &str) -> bool {
        match self {
            Self::Ping(m) => m.handles(command_name),
        }
    }

    #[inline]
    pub async fn execute(
        &self,
        ctx: &Context,
        command: &CommandInteraction,
    ) -> Result<(), ModuleError> {
        match self {
            Self::Ping(m) => m.execute(ctx, command).await,
        }
    }
}

pub mod ping;
