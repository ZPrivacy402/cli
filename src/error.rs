use thiserror::Error;

#[derive(Error, Debug)]
pub enum CliError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Risk assessment failed: {0}")]
    RiskAssessment(String),

    #[error("Proof generation failed: {0}")]
    ProofGeneration(String),

    #[error("Solana RPC error: {0}")]
    SolanaRpc(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("File operation failed: {0}")]
    FileOperation(String),
}
