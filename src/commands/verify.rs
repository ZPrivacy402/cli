use anyhow::Result;
use clap::Args;
use colored::Colorize;
use std::path::PathBuf;

use crate::prover::{Proof, ZKProver};

#[derive(Args)]
pub struct VerifyArgs {
    /// Path to proof JSON file
    #[arg(short, long)]
    pub proof: PathBuf,

    /// Verify on-chain via Bonsol (Solana)
    #[arg(long)]
    pub on_chain: bool,

    /// Solana RPC URL (if on-chain verification)
    #[arg(long, env = "SOLANA_RPC_URL")]
    pub rpc_url: Option<String>,
}

pub async fn execute(args: VerifyArgs) -> Result<()> {
    println!("{}", "┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓".blue());
    println!("{}", "┃   zk-STARK Proof Verification          ┃".blue().bold());
    println!("{}", "┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛".blue());
    println!();

    let proof_json = std::fs::read_to_string(&args.proof)?;
    let proof: Proof = serde_json::from_str(&proof_json)?;

    println!("{}  Loading proof...", "→".cyan());
    println!("   Proof Size: {} bytes", proof.stark_proof.len().to_string().yellow());
    println!("   Security Level: {} bits", proof.proof_metadata.security_level);
    println!();

    println!("{}", "Public Inputs:".bold());
    println!("  Risk Score: {}", proof.public_inputs.risk_score);
    println!("  Approval Status: {}", if proof.public_inputs.approval_status { "APPROVED".green() } else { "REJECTED".red() });
    println!("  Timestamp: {}", proof.public_inputs.timestamp);
    println!("  Transaction Hash: {}", proof.public_inputs.transaction_hash.bright_blue());
    println!();

    if args.on_chain {
        println!("{}  Verifying on-chain via Bonsol...", "→".cyan());
        let rpc_url = args.rpc_url.unwrap_or_else(|| "https://api.devnet.solana.com".to_string());
        println!("   RPC: {}", rpc_url.bright_black());
        
        let verifier = ZKProver::new(128, 27, 8, 20);
        let on_chain_valid = verifier.verify_on_chain(&proof, &rpc_url).await?;

        if on_chain_valid {
            println!();
            println!("{}", "✓ On-chain verification PASSED".green().bold());
        } else {
            println!();
            println!("{}", "✗ On-chain verification FAILED".red().bold());
            std::process::exit(1);
        }
    } else {
        println!("{}  Verifying proof locally...", "→".cyan());
        
        let verifier = ZKProver::new(
            proof.proof_metadata.security_level,
            27,
            8,
            20,
        );
        let valid = verifier.verify_proof(&proof).await?;

        if valid {
            println!();
            println!("{}", "✓ Proof verification PASSED".green().bold());
            println!();
            println!("{}", "Verification Details:".bold());
            println!("  Soundness Error: {}", proof.proof_metadata.soundness_error.yellow());
            println!("  Post-Quantum Secure: {}", "YES ✓".green());
            println!("  Trusted Setup Required: {}", "NO ✓".green());
        } else {
            println!();
            println!("{}", "✗ Proof verification FAILED".red().bold());
            println!();
            println!("{} Invalid proof or corrupted data", "⚠".yellow());
            std::process::exit(1);
        }
    }

    Ok(())
}
