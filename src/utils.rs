use anyhow::Result;
use serde::Serialize;

pub fn format_json<T: Serialize>(data: &T) -> Result<String> {
    Ok(serde_json::to_string_pretty(data)?)
}

pub fn truncate_hash(hash: &str, length: usize) -> String {
    if hash.len() <= length {
        hash.to_string()
    } else {
        format!("{}...{}", &hash[..length / 2], &hash[hash.len() - length / 2..])
    }
}

pub fn format_sol(lamports: u64) -> String {
    format!("{:.9}", lamports as f64 / 1_000_000_000.0)
}
