use clap::Subcommand;

pub mod assess;
pub mod config;
pub mod init;
pub mod prove;
pub mod status;
pub mod submit;
pub mod verify;
pub mod wallet;

#[derive(Subcommand)]
pub enum Commands {
    /// Assess transaction risk using TRUSTLINE guards
    #[command(visible_alias = "check")]
    Assess(assess::AssessArgs),

    /// Generate zk-STARK proof for a risk assessment
    #[command(visible_alias = "gen")]
    Prove(prove::ProveArgs),

    /// Verify a zk-STARK proof
    #[command(visible_alias = "check-proof")]
    Verify(verify::VerifyArgs),

    /// Submit verified transaction to Solana blockchain
    #[command(visible_alias = "send")]
    Submit(submit::SubmitArgs),

    /// Manage configuration profiles
    #[command(subcommand)]
    Config(config::ConfigCommands),

    /// Wallet operations and balance checking
    #[command(subcommand)]
    Wallet(wallet::WalletCommands),

    /// Initialize new ZPrivacy402 configuration
    Init(init::InitArgs),

    /// Check status of submitted transactions
    Status(status::StatusArgs),
}
