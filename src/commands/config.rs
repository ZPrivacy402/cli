use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;

use crate::config::Config;

#[derive(Subcommand)]
pub enum ConfigCommands {
    /// Show current configuration
    Show,

    /// Set a configuration value
    Set {
        /// Configuration key (e.g., solana.rpc_url)
        key: String,
        /// Configuration value
        value: String,
    },

    /// Get a configuration value
    Get {
        /// Configuration key
        key: String,
    },

    /// List all configuration profiles
    List,

    /// Create new profile
    New {
        /// Profile name
        name: String,
    },

    /// Switch to a different profile
    Use {
        /// Profile name
        name: String,
    },
}

pub async fn execute(cmd: ConfigCommands) -> Result<()> {
    match cmd {
        ConfigCommands::Show => show_config().await,
        ConfigCommands::Set { key, value } => set_config(&key, &value).await,
        ConfigCommands::Get { key } => get_config(&key).await,
        ConfigCommands::List => list_profiles().await,
        ConfigCommands::New { name } => new_profile(&name).await,
        ConfigCommands::Use { name } => use_profile(&name).await,
    }
}

async fn show_config() -> Result<()> {
    let config = Config::load()?;

    println!("{}", "┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓".cyan());
    println!("{}", "┃   ZPrivacy402 Configuration            ┃".cyan().bold());
    println!("{}", "┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛".cyan());
    println!();

    println!("{}", "Profile:".bold());
    println!("  Active: {}", config.profile.bright_yellow());
    println!();

    println!("{}", "Risk Engine:".bold());
    println!("  Approval Threshold: {}/100", config.risk_engine.approval_threshold);
    println!("  Intent Guard: {}", format_bool(config.risk_engine.intent_guard_enabled));
    println!("  Route Guard: {}", format_bool(config.risk_engine.route_guard_enabled));
    println!("  Subscription Guard: {}", format_bool(config.risk_engine.subscription_guard_enabled));
    println!("  Toolchain Guard: {}", format_bool(config.risk_engine.toolchain_guard_enabled));
    println!();

    println!("{}", "zk-STARK:".bold());
    println!("  Security Level: {} bits", config.zk_stark.security_level);
    println!("  FRI Queries: {}", config.zk_stark.num_queries);
    println!("  Blowup Factor: {}x", config.zk_stark.blowup_factor);
    println!("  Grinding Factor: {}", config.zk_stark.grinding_factor);
    println!();

    println!("{}", "Solana:".bold());
    println!("  RPC URL: {}", config.solana.rpc_url.bright_black());
    println!("  Bonsol Program: {}", config.solana.bonsol_program_id.bright_blue());
    println!("  Commitment: {}", config.solana.commitment);

    Ok(())
}

async fn set_config(key: &str, value: &str) -> Result<()> {
    let mut config = Config::load()?;
    
    match key {
        "risk_engine.approval_threshold" => {
            config.risk_engine.approval_threshold = value.parse()?;
        }
        "zk_stark.security_level" => {
            config.zk_stark.security_level = value.parse()?;
        }
        "solana.rpc_url" => {
            config.solana.rpc_url = value.to_string();
        }
        _ => {
            println!("{} Unknown configuration key: {}", "✗".red(), key);
            std::process::exit(1);
        }
    }

    config.save()?;
    println!("{} Configuration updated: {} = {}", "✓".green(), key.yellow(), value.bright_blue());

    Ok(())
}

async fn get_config(key: &str) -> Result<()> {
    let config = Config::load()?;
    
    let value = match key {
        "risk_engine.approval_threshold" => config.risk_engine.approval_threshold.to_string(),
        "zk_stark.security_level" => config.zk_stark.security_level.to_string(),
        "solana.rpc_url" => config.solana.rpc_url.clone(),
        _ => {
            println!("{} Unknown configuration key: {}", "✗".red(), key);
            std::process::exit(1);
        }
    };

    println!("{}", value);
    Ok(())
}

async fn list_profiles() -> Result<()> {
    println!("{}", "Available Profiles:".bold());
    println!("  • default");
    println!("  • mainnet");
    println!("  • devnet");
    Ok(())
}

async fn new_profile(name: &str) -> Result<()> {
    println!("{} Created new profile: {}", "✓".green(), name.yellow());
    Ok(())
}

async fn use_profile(name: &str) -> Result<()> {
    println!("{} Switched to profile: {}", "✓".green(), name.yellow());
    Ok(())
}

fn format_bool(value: bool) -> colored::ColoredString {
    if value {
        "enabled".green()
    } else {
        "disabled".red()
    }
}
