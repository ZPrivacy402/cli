use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub profile: String,
    pub risk_engine: RiskEngineConfig,
    pub zk_stark: ZKStarkConfig,
    pub solana: SolanaConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskEngineConfig {
    pub approval_threshold: u8,
    pub intent_guard_enabled: bool,
    pub route_guard_enabled: bool,
    pub subscription_guard_enabled: bool,
    pub toolchain_guard_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZKStarkConfig {
    pub security_level: u32,
    pub num_queries: u32,
    pub blowup_factor: u32,
    pub grinding_factor: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolanaConfig {
    pub rpc_url: String,
    pub bonsol_program_id: String,
    pub commitment: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            profile: "default".to_string(),
            risk_engine: RiskEngineConfig {
                approval_threshold: 70,
                intent_guard_enabled: true,
                route_guard_enabled: true,
                subscription_guard_enabled: true,
                toolchain_guard_enabled: true,
            },
            zk_stark: ZKStarkConfig {
                security_level: 128,
                num_queries: 27,
                blowup_factor: 8,
                grinding_factor: 20,
            },
            solana: SolanaConfig {
                rpc_url: "https://api.devnet.solana.com".to_string(),
                bonsol_program_id: "BoNsHRcyLLNdtnoDf8hiCNZpyehMC4FDMxs6NTxFi3ew".to_string(),
                commitment: "confirmed".to_string(),
            },
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        
        if !path.exists() {
            return Ok(Self::default());
        }

        let content = std::fs::read_to_string(&path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    fn config_path() -> Result<PathBuf> {
        if let Some(proj_dirs) = ProjectDirs::from("com", "zprivacy402", "cli") {
            let config_dir = proj_dirs.config_dir();
            Ok(config_dir.join("config.toml"))
        } else {
            Ok(PathBuf::from(".zprivacy402.toml"))
        }
    }
}
