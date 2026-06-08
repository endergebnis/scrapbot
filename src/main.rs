use std::process;
use tracing::{info, error, warn};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};
use modules::ModuleKind;
use crate::modules::ping::Ping;

mod bot;
mod modules;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    tracing_subscriber::registry()
        .with(fmt::layer().compact())
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    if let Err(e) = dotenvy::dotenv() {
        if !e.not_found() {
            warn!(error = %e, "Failed to parse .env file");
        }
    }

    let token = match std::env::var("DISCORD_TOKEN") {
        Ok(t) if !t.is_empty() => t,
        _ => {
            error!("DISCORD_TOKEN not set");
            process::exit(1);
        }
    };

    // --- Module loading with validation ---
    let candidates: [ModuleKind; 1] = [ModuleKind::Ping(Ping::new())];

    let mut validated = Vec::with_capacity(candidates.len());
    for m in candidates {
        let name = m.name();
        match m.validate() {
            Ok(()) => {
                validated.push(m);
                info!(module = name, "validated");
            }
            Err(e) => warn!(module = name, error = %e, "skipped"),
        }
    }

    if validated.is_empty() {
        warn!("No modules loaded");
    }

    let bot = bot::Bot::new(validated);

    // Tight tokio runtime: I/O-bound workload, small stack to save RSS
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(16)
        .thread_stack_size(2 * 1024 * 1024) // 2 MiB instead of default 8 MiB
        .enable_all()
        .build()
        .expect("tokio runtime");

    rt.block_on(async {
        if let Err(e) = bot.run(&token).await {
            error!(error = %e, "Bot crashed");
            process::exit(1);
        }
    });
}
