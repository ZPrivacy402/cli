use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod cli;
mod commands;
mod config;
mod error;
mod prover;
mod risk;
mod solana;
mod utils;

use cli::Cli;

#[tokio::main]
async fn main() -> Result<()> {
    init_logging();

    let cli = Cli::parse();

    match cli.command {
        commands::Commands::Assess(args) => commands::assess::execute(args).await?,
        commands::Commands::Prove(args) => commands::prove::execute(args).await?,
        commands::Commands::Verify(args) => commands::verify::execute(args).await?,
        commands::Commands::Submit(args) => commands::submit::execute(args).await?,
        commands::Commands::Config(args) => commands::config::execute(args).await?,
        commands::Commands::Wallet(args) => commands::wallet::execute(args).await?,
        commands::Commands::Init(args) => commands::init::execute(args).await?,
        commands::Commands::Status(args) => commands::status::execute(args).await?,
    }

    Ok(())
}

fn init_logging() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "zprivacy402=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}
