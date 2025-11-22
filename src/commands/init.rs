use anyhow::Result;
use clap::Args;
use colored::Colorize;
use dialoguer::{Input, Select};

use crate::config::Config;

#[derive(Args)]
pub struct InitArgs {
    /// Skip interactive prompts
    #[arg(short = 'y', long)]
    pub yes: bool,

    /// Configuration profile name
    #[arg(short, long, default_value = "default")]
    pub profile: String,
}

pub async fn execute(args: InitArgs) -> Result<()> {
    println!("{}", "┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓".cyan());
    println!("{}", "┃   ZPrivacy402 CLI Initialization       ┃".cyan().bold());
    println!("{}", "┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛".cyan());
    println!();

    if args.yes {
        let config = Config::default();
        config.save()?;

        println!("{} Configuration initialized with defaults", "✓".green());
        println!("  Profile: {}", config.profile.yellow());
        println!("  Config file: ~/.config/zprivacy402/config.toml");
        return Ok(());
    }

    println!("Let's set up your ZPrivacy402 CLI configuration.\n");

    let network = Select::new()
        .with_prompt("Select Solana network")
        .items(&["Devnet", "Mainnet-beta", "Testnet", "Localnet"])
        .default(0)
        .interact()?;

    let rpc_url = match network {
        0 => "https://api.devnet.solana.com".to_string(),
        1 => "https://api.mainnet-beta.solana.com".to_string(),
        2 => "https://api.testnet.solana.com".to_string(),
        _ => Input::<String>::new()
            .with_prompt("Custom RPC URL")
            .interact_text()?,
    };

    let threshold: u8 = Input::new()
        .with_prompt("Risk approval threshold (0-100)")
        .default(70)
        .interact_text()?;

    let security_level = Select::new()
        .with_prompt("zk-STARK security level")
        .items(&["96 bits", "128 bits (recommended)", "192 bits", "256 bits"])
        .default(1)
        .interact()?;

    let security_bits = match security_level {
        0 => 96,
        1 => 128,
        2 => 192,
        _ => 256,
    };

    let mut config = Config::default();
    config.profile = args.profile.clone();
    config.solana.rpc_url = rpc_url;
    config.risk_engine.approval_threshold = threshold;
    config.zk_stark.security_level = security_bits;

    config.save()?;

    println!();
    println!("{}", "✓ Configuration saved successfully!".green().bold());
    println!();
    println!("{}", "Summary:".bold());
    println!("  Profile: {}", config.profile.yellow());
    println!("  Network: {}", config.solana.rpc_url.bright_black());
    println!("  Threshold: {}/100", threshold);
    println!("  Security: {} bits", security_bits);
    println!();
    println!("{} Run 'zprivacy402 config show' to view full configuration", "ℹ".blue());
    println!("{} Run 'zprivacy402 assess --help' to start assessing transactions", "ℹ".blue());

    Ok(())
}
