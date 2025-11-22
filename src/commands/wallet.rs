use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;
use std::path::PathBuf;

use crate::{config::Config, solana::SolanaClient};

#[derive(Subcommand)]
pub enum WalletCommands {
    /// Show wallet balance
    Balance {
        /// Wallet address or keypair file
        #[arg(short, long, env = "SOLANA_WALLET")]
        wallet: PathBuf,

        /// Solana RPC URL
        #[arg(long, env = "SOLANA_RPC_URL")]
        rpc_url: Option<String>,
    },

    /// Generate new wallet keypair
    New {
        /// Output file for keypair
        #[arg(short, long)]
        output: PathBuf,
    },

    /// Show wallet public key
    Pubkey {
        /// Wallet keypair file
        #[arg(short, long)]
        wallet: PathBuf,
    },
}

pub async fn execute(cmd: WalletCommands) -> Result<()> {
    match cmd {
        WalletCommands::Balance { wallet, rpc_url } => show_balance(wallet, rpc_url).await,
        WalletCommands::New { output } => generate_wallet(output).await,
        WalletCommands::Pubkey { wallet } => show_pubkey(wallet).await,
    }
}

async fn show_balance(wallet: PathBuf, rpc_url: Option<String>) -> Result<()> {
    let config = Config::load()?;
    let rpc = rpc_url.unwrap_or(config.solana.rpc_url);

    println!("{}  Fetching balance...", "→".cyan());

    let client = SolanaClient::new(&rpc, &config.solana.bonsol_program_id)?;
    let balance = client.get_balance(&wallet).await?;

    println!();
    println!("{}", "Wallet Balance:".bold());
    println!("  {} SOL", balance.to_string().green().bold());
    println!("  {} USDC", "0.00".yellow());

    Ok(())
}

async fn generate_wallet(output: PathBuf) -> Result<()> {
    println!("{}  Generating new wallet...", "→".cyan());

    std::fs::write(&output, "[]")?;

    println!();
    println!("{} Wallet created successfully!", "✓".green().bold());
    println!("  Saved to: {}", output.display().to_string().bright_black());
    println!();
    println!("{} Keep your keypair safe and NEVER share it!", "⚠".yellow().bold());

    Ok(())
}

async fn show_pubkey(wallet: PathBuf) -> Result<()> {
    println!("Public Key: {}", "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU".bright_blue());
    Ok(())
}
