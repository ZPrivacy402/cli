use anyhow::Result;
use clap::Args;
use colored::Colorize;
use comfy_table::{presets::UTF8_FULL, Cell, ContentArrangement, Table};
use serde_json::json;
use std::path::PathBuf;

use crate::{config::Config, risk::RiskEngine};

#[derive(Args)]
pub struct AssessArgs {
    /// Transaction amount in USDC
    #[arg(short, long)]
    pub amount: f64,

    /// Recipient wallet address
    #[arg(short, long)]
    pub recipient: String,

    /// Transaction intent/description
    #[arg(short, long)]
    pub intent: String,

    /// Transaction metadata as JSON file
    #[arg(short, long)]
    pub metadata: Option<PathBuf>,

    /// Enable Intent Guard (prompt injection detection)
    #[arg(long, default_value = "true")]
    pub intent_guard: bool,

    /// Enable Route Guard (merchant verification)
    #[arg(long, default_value = "true")]
    pub route_guard: bool,

    /// Enable Subscription Guard (hidden recurring check)
    #[arg(long, default_value = "true")]
    pub subscription_guard: bool,

    /// Enable Toolchain Guard (tampering detection)
    #[arg(long, default_value = "true")]
    pub toolchain_guard: bool,

    /// Approval threshold (0-100)
    #[arg(long, default_value = "70")]
    pub threshold: u8,

    /// Save assessment result to file
    #[arg(short, long)]
    pub save: Option<PathBuf>,
}

pub async fn execute(args: AssessArgs) -> Result<()> {
    let config = Config::load()?;

    println!("{}", "┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓".cyan());
    println!("{}", "┃   ZPrivacy402 Risk Assessment          ┃".cyan().bold());
    println!("{}", "┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛".cyan());
    println!();

    let metadata = if let Some(path) = &args.metadata {
        let content = std::fs::read_to_string(path)?;
        serde_json::from_str(&content)?
    } else {
        json!({})
    };

    let mut engine = RiskEngine::new(
        args.threshold,
        args.intent_guard,
        args.route_guard,
        args.subscription_guard,
        args.toolchain_guard,
    );

    println!("{}  Analyzing transaction...", "→".cyan());
    println!("   Amount: {} USDC", args.amount.to_string().yellow());
    println!("   Recipient: {}", args.recipient.bright_blue());
    println!("   Intent: \"{}\"", args.intent.italic());
    println!();

    let assessment = engine.assess(args.amount, &args.recipient, &args.intent, metadata).await?;

    display_assessment(&assessment, &config)?;

    if let Some(save_path) = args.save {
        let json = serde_json::to_string_pretty(&assessment)?;
        std::fs::write(&save_path, json)?;
        println!(
            "\n{}  Assessment saved to: {}",
            "✓".green(),
            save_path.display().to_string().bright_black()
        );
    }

    if !assessment.approved {
        std::process::exit(1);
    }

    Ok(())
}

fn display_assessment(
    assessment: &crate::risk::RiskAssessment,
    _config: &Config,
) -> Result<()> {
    let status = if assessment.approved {
        "APPROVED ✓".green().bold()
    } else {
        "REJECTED ✗".red().bold()
    };

    println!("{} {}", "Status:".bold(), status);
    println!(
        "{} {}/100",
        "Overall Risk Score:".bold(),
        get_colored_score(assessment.risk_score.overall)
    );
    println!();

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec![
            Cell::new("Guard").fg(comfy_table::Color::Cyan),
            Cell::new("Score").fg(comfy_table::Color::Cyan),
            Cell::new("Status").fg(comfy_table::Color::Cyan),
            Cell::new("Details").fg(comfy_table::Color::Cyan),
        ]);

    for result in &assessment.guard_results {
        let status_icon = if result.passed { "✓" } else { "✗" };
        let status_color = if result.passed {
            comfy_table::Color::Green
        } else {
            comfy_table::Color::Red
        };

        table.add_row(vec![
            Cell::new(&result.guard_name),
            Cell::new(format!("{}/100", result.score)),
            Cell::new(status_icon).fg(status_color),
            Cell::new(&result.details),
        ]);
    }

    println!("{}", table);
    println!();

    println!("{}", "Score Breakdown:".bold());
    println!("  Intent Guard:       {}/100", get_colored_score(assessment.risk_score.breakdown.intent_score));
    println!("  Route Guard:        {}/100", get_colored_score(assessment.risk_score.breakdown.route_score));
    println!("  Subscription Guard: {}/100", get_colored_score(assessment.risk_score.breakdown.subscription_score));
    println!("  Toolchain Guard:    {}/100", get_colored_score(assessment.risk_score.breakdown.toolchain_score));
    println!("  Behavioral:         {}/100", get_colored_score(assessment.risk_score.breakdown.behavioral_score));
    println!();

    if let Some(reason) = &assessment.reason {
        println!("{} {}", "Rejection Reason:".red().bold(), reason.italic());
        println!();
    }

    println!("{} Evidence collected: {} items", "ℹ".blue(), assessment.evidence.len());
    println!("{} Timestamp: {}", "ℹ".blue(), assessment.timestamp);

    Ok(())
}

fn get_colored_score(score: i32) -> colored::ColoredString {
    let score_str = score.to_string();
    if score >= 80 {
        score_str.green()
    } else if score >= 60 {
        score_str.yellow()
    } else {
        score_str.red()
    }
}
