use clap::Parser;

use crate::commands::Commands;

#[derive(Parser)]
#[command(
    name = "zprivacy402",
    version,
    author,
    about = "ZPrivacy402 Risk Engine CLI - Secure AI Agent Payments on Solana",
    long_about = "A command-line interface for assessing transaction risk, generating zk-STARK proofs, \
                  and submitting verified transactions to Solana blockchain.\n\n\
                  Features:\n  \
                  • Real-time risk assessment with TRUSTLINE guards\n  \
                  • Post-quantum secure zk-STARK proof generation\n  \
                  • On-chain verification via Bonsol\n  \
                  • Multi-profile configuration management\n  \
                  • Comprehensive transaction auditing"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Use custom configuration file
    #[arg(short, long, global = true, env = "ZPRIVACY402_CONFIG")]
    pub config: Option<String>,

    /// Output format (json, table, compact)
    #[arg(short, long, global = true, default_value = "table")]
    pub output: String,
}
