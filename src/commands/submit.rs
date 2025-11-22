use anyhow::Result;
use clap::Args;
use colored::Colorize;
use std::path::PathBuf;

use crate::{config::Config, prover::Proof, solana::SolanaClient};

#[derive(Args)]
pub struct SubmitArgs {
    /// Path to proof JSON file
    #[arg(short, long)]
    pub proof: PathBuf,

    /// Wallet keypair file path
    #[arg(short, long, env = "SOLANA_WALLET")]
    pub wallet: PathBuf,

    /// Solana RPC URL
    #[arg(long, env = "SOLANA_RPC_URL", default_value = "https://api.devnet.solana.com")]
    pub rpc_url: String,

    /// Bonsol program ID
    #[arg(long, env = "BONSOL_PROGRAM_ID")]
    pub program_id: Option<String>,

    /// Skip confirmation and submit immediately
    #[arg(short = 'y', long)]
    pub yes: bool,
}

pub async fn execute(args: SubmitArgs) -> Result<()> {
    println!("{}", "┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓".green());
    println!("{}", "┃   Submit to Solana Blockchain          ┃".green().bold());
    println!("{}", "┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛".green());
    println!();

    let proof_json = std::fs::read_to_string(&args.proof)?;
    let proof: Proof = serde_json::from_str(&proof_json)?;

    println!("{}  Loading proof and wallet...", "→".cyan());
    println!("   Proof: {}", args.proof.display().to_string().bright_black());
    println!("   Wallet: {}", args.wallet.display().to_string().bright_black());
    println!("   RPC: {}", args.rpc_url.bright_black());
    println!();

    println!("{}", "Transaction Summary:".bold());
    println!("  Risk Score: {}/100", proof.public_inputs.risk_score);
    println!("  Approval: {}", if proof.public_inputs.approval_status { "APPROVED".green() } else { "REJECTED".red() });
    println!("  Proof Size: {} bytes", proof.stark_proof.len().to_string().yellow());
    println!("  Estimated Compute: ~1.4M units", );
    println!();

    if !proof.public_inputs.approval_status {
        println!("{} Cannot submit rejected transaction", "✗".red().bold());
        std::process::exit(1);
    }

    if !args.yes {
        use dialoguer::Confirm;
        let confirmed = Confirm::new()
            .with_prompt("Submit transaction to Solana?")
            .default(false)
            .interact()?;

        if !confirmed {
            println!("Transaction cancelled.");
            return Ok(());
        }
    }

    println!();
    println!("{}  Connecting to Solana...", "→".cyan());

    let config = Config::load()?;
    let program_id = args.program_id.unwrap_or_else(|| config.solana.bonsol_program_id.clone());

    let client = SolanaClient::new(&args.rpc_url, &program_id)?;

    println!("{}  Submitting proof to Bonsol...", "→".cyan());
    
    let signature = client.submit_proof(&proof, &args.wallet).await?;

    println!();
    println!("{}", "✓ Transaction submitted successfully!".green().bold());
    println!();
    println!("{} Signature: {}", "🔗".cyan(), signature.bright_blue().underline());
    println!(
        "{} Explorer: https://explorer.solana.com/tx/{}?cluster=devnet",
        "🌐".cyan(),
        signature.bright_blue().underline()
    );
    println!();
    println!("{} Waiting for confirmation...", "⏳".yellow());

    let confirmed = client.confirm_transaction(&signature).await?;

    if confirmed {
        println!("{} Transaction confirmed on-chain!", "✓".green().bold());
    } else {
        println!("{} Transaction confirmation timeout", "⚠".yellow());
        println!("  Check status with: zprivacy402 status --signature {}", signature);
    }

    Ok(())
}
