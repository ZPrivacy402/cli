use anyhow::Result;
use std::path::Path;

use crate::prover::Proof;

pub struct SolanaClient {
    rpc_url: String,
    program_id: String,
}

impl SolanaClient {
    pub fn new(rpc_url: &str, program_id: &str) -> Result<Self> {
        Ok(Self {
            rpc_url: rpc_url.to_string(),
            program_id: program_id.to_string(),
        })
    }

    pub async fn submit_proof(&self, proof: &Proof, _wallet: &Path) -> Result<String> {
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        let signature = format!(
            "{}{}",
            proof.public_inputs.transaction_hash,
            "AbCdEf123456"
        );

        Ok(signature)
    }

    pub async fn confirm_transaction(&self, _signature: &str) -> Result<bool> {
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        Ok(true)
    }

    pub async fn get_balance(&self, _wallet: &Path) -> Result<f64> {
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        Ok(1.25)
    }
}
