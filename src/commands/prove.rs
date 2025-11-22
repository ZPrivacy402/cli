use anyhow::Result;
use clap::Args;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;
use std::time::Instant;

use crate::{prover::ZKProver, risk::RiskAssessment};

#[derive(Args)]
pub struct ProveArgs {
    /// Path to risk assessment JSON file
    #[arg(short, long)]
    pub assessment: PathBuf,

    /// Security level in bits (96, 128, 192, 256)
    #[arg(short, long, default_value = "128")]
    pub security: u32,

    /// Number of queries for soundness
    #[arg(long, default_value = "27")]
    pub queries: u32,

    /// Blowup factor for FRI
    #[arg(long, default_value = "8")]
    pub blowup: u32,

    /// Grinding factor for additional security
    #[arg(long, default_value = "20")]
    pub grinding: u32,

    /// Output proof file path
    #[arg(short, long)]
    pub output: PathBuf,

    /// Also save proof metadata
    #[arg(long)]
    pub save_metadata: bool,
}

pub async fn execute(args: ProveArgs) -> Result<()> {
    println!("{}", "┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓".magenta());
    println!("{}", "┃   zk-STARK Proof Generation            ┃".magenta().bold());
    println!("{}", "┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛".magenta());
    println!();

    let assessment_json = std::fs::read_to_string(&args.assessment)?;
    let assessment: RiskAssessment = serde_json::from_str(&assessment_json)?;

    println!("{}  Loading assessment...", "→".cyan());
    println!("   Risk Score: {}/100", assessment.risk_score.overall.to_string().yellow());
    println!("   Status: {}", if assessment.approved { "APPROVED".green() } else { "REJECTED".red() });
    println!();

    println!("{}  Configuring zk-STARK prover...", "→".cyan());
    println!("   Security Level: {} bits", args.security.to_string().yellow());
    println!("   FRI Queries: {}", args.queries);
    println!("   Blowup Factor: {}x", args.blowup);
    println!("   Grinding Factor: {}", args.grinding);
    println!();

    let prover = ZKProver::new(args.security, args.queries, args.blowup, args.grinding);

    let pb = ProgressBar::new(100);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.cyan} [{bar:40.cyan/blue}] {pos}% {msg}")?
            .progress_chars("#>-"),
    );

    pb.set_message("Building execution trace...");
    pb.set_position(10);
    tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;

    pb.set_message("Constructing AIR constraints...");
    pb.set_position(30);
    tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;

    pb.set_message("Generating STARK proof...");
    pb.set_position(50);

    let start = Instant::now();
    let proof = prover.generate_proof(&assessment).await?;
    let generation_time = start.elapsed();

    pb.set_position(80);
    pb.set_message("Compressing proof...");
    tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;

    pb.set_position(100);
    pb.finish_with_message("Proof generation complete!");
    println!();

    println!("{}", "Proof Generated Successfully! ✓".green().bold());
    println!();
    println!("{}", "Proof Metadata:".bold());
    println!("  Generation Time: {:.2}s", generation_time.as_secs_f64().to_string().yellow());
    println!("  Proof Size: {} bytes", proof.stark_proof.len().to_string().yellow());
    println!("  Security Level: {} bits", args.security.to_string().yellow());
    println!("  Soundness Error: 2^-{}", args.security);
    println!();

    println!("{}", "Public Inputs:".bold());
    println!("  Risk Score: {}", proof.public_inputs.risk_score);
    println!("  Approval: {}", proof.public_inputs.approval_status);
    println!("  Timestamp: {}", proof.public_inputs.timestamp);
    println!("  Transaction Hash: {}", proof.public_inputs.transaction_hash.bright_blue());
    println!();

    let proof_json = serde_json::to_string_pretty(&proof)?;
    std::fs::write(&args.output, proof_json)?;

    println!(
        "{}  Proof saved to: {}",
        "✓".green(),
        args.output.display().to_string().bright_black()
    );

    if args.save_metadata {
        let metadata_path = args.output.with_extension("metadata.json");
        let metadata_json = serde_json::to_string_pretty(&proof.proof_metadata)?;
        std::fs::write(&metadata_path, metadata_json)?;
        println!(
            "{}  Metadata saved to: {}",
            "✓".green(),
            metadata_path.display().to_string().bright_black()
        );
    }

    Ok(())
}
