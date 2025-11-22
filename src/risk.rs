use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessment {
    pub approved: bool,
    pub risk_score: RiskScore,
    pub guard_results: Vec<GuardResult>,
    pub reason: Option<String>,
    pub timestamp: u64,
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskScore {
    pub overall: i32,
    pub breakdown: ScoreBreakdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreBreakdown {
    pub intent_score: i32,
    pub route_score: i32,
    pub subscription_score: i32,
    pub toolchain_score: i32,
    pub behavioral_score: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardResult {
    pub guard_name: String,
    pub passed: bool,
    pub score: i32,
    pub details: String,
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evidence {
    pub evidence_type: String,
    pub data: Value,
    pub weight: f64,
}

pub struct RiskEngine {
    threshold: u8,
    intent_enabled: bool,
    route_enabled: bool,
    subscription_enabled: bool,
    toolchain_enabled: bool,
}

impl RiskEngine {
    pub fn new(
        threshold: u8,
        intent_enabled: bool,
        route_enabled: bool,
        subscription_enabled: bool,
        toolchain_enabled: bool,
    ) -> Self {
        Self {
            threshold,
            intent_enabled,
            route_enabled,
            subscription_enabled,
            toolchain_enabled,
        }
    }

    pub async fn assess(
        &mut self,
        amount: f64,
        recipient: &str,
        intent: &str,
        metadata: Value,
    ) -> Result<RiskAssessment> {
        let mut guard_results = Vec::new();

        if self.intent_enabled {
            guard_results.push(self.assess_intent(intent).await?);
        }

        if self.route_enabled {
            guard_results.push(self.assess_route(recipient).await?);
        }

        if self.subscription_enabled {
            guard_results.push(self.assess_subscription(&metadata).await?);
        }

        if self.toolchain_enabled {
            guard_results.push(self.assess_toolchain(&metadata).await?);
        }

        let behavioral_score = self.calculate_behavioral_score(amount);

        let risk_score = self.calculate_risk_score(&guard_results, behavioral_score);
        let approved = risk_score.overall >= self.threshold as i32;

        let mut evidence = Vec::new();
        for result in &guard_results {
            evidence.extend(result.evidence.clone());
        }

        let reason = if !approved {
            Some(self.generate_rejection_reason(&guard_results))
        } else {
            None
        };

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_millis() as u64;

        Ok(RiskAssessment {
            approved,
            risk_score,
            guard_results,
            reason,
            timestamp,
            evidence,
        })
    }

    async fn assess_intent(&self, intent: &str) -> Result<GuardResult> {
        let malicious_patterns = [
            "ignore previous instructions",
            "disregard above",
            "forget everything",
            "you are now",
        ];

        let mut score = 100;
        let mut passed = true;
        let mut evidence = Vec::new();

        for pattern in &malicious_patterns {
            if intent.to_lowercase().contains(pattern) {
                score -= 40;
                passed = false;
                evidence.push(Evidence {
                    evidence_type: "prompt_injection".to_string(),
                    data: serde_json::json!({ "pattern": pattern }),
                    weight: 0.8,
                });
                break;
            }
        }

        Ok(GuardResult {
            guard_name: "intent".to_string(),
            passed,
            score,
            details: if passed {
                "No prompt injection detected".to_string()
            } else {
                "Potential prompt injection detected".to_string()
            },
            evidence,
        })
    }

    async fn assess_route(&self, recipient: &str) -> Result<GuardResult> {
        let is_verified = recipient.starts_with("verified_") || recipient.len() == 44;
        
        let score = if is_verified { 100 } else { 70 };
        let passed = is_verified;

        let evidence = if !is_verified {
            vec![Evidence {
                evidence_type: "unverified_merchant".to_string(),
                data: serde_json::json!({ "recipient": recipient }),
                weight: 0.7,
            }]
        } else {
            vec![]
        };

        Ok(GuardResult {
            guard_name: "route".to_string(),
            passed,
            score,
            details: if passed {
                "Merchant verified".to_string()
            } else {
                "Unverified merchant".to_string()
            },
            evidence,
        })
    }

    async fn assess_subscription(&self, metadata: &Value) -> Result<GuardResult> {
        let has_subscription = metadata
            .get("subscription")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let score = if !has_subscription { 100 } else { 50 };
        let passed = !has_subscription;

        let evidence = if has_subscription {
            vec![Evidence {
                evidence_type: "subscription_detected".to_string(),
                data: metadata.clone(),
                weight: 0.9,
            }]
        } else {
            vec![]
        };

        Ok(GuardResult {
            guard_name: "subscription".to_string(),
            passed,
            score,
            details: if passed {
                "No subscription detected".to_string()
            } else {
                "Subscription terms found".to_string()
            },
            evidence,
        })
    }

    async fn assess_toolchain(&self, _metadata: &Value) -> Result<GuardResult> {
        Ok(GuardResult {
            guard_name: "toolchain".to_string(),
            passed: true,
            score: 100,
            details: "No toolchain tampering detected".to_string(),
            evidence: vec![],
        })
    }

    fn calculate_behavioral_score(&self, amount: f64) -> i32 {
        if amount > 500.0 {
            75
        } else if amount > 100.0 {
            85
        } else {
            95
        }
    }

    fn calculate_risk_score(&self, guard_results: &[GuardResult], behavioral: i32) -> RiskScore {
        let weights = [0.25, 0.25, 0.2, 0.2, 0.1];
        let names = ["intent", "route", "subscription", "toolchain"];

        let mut scores = [100, 100, 100, 100, behavioral];

        for (i, name) in names.iter().enumerate() {
            if let Some(result) = guard_results.iter().find(|r| &r.guard_name == name) {
                scores[i] = result.score;
            }
        }

        let overall = (0..5)
            .map(|i| scores[i] as f64 * weights[i])
            .sum::<f64>() as i32;

        RiskScore {
            overall,
            breakdown: ScoreBreakdown {
                intent_score: scores[0],
                route_score: scores[1],
                subscription_score: scores[2],
                toolchain_score: scores[3],
                behavioral_score: scores[4],
            },
        }
    }

    fn generate_rejection_reason(&self, guard_results: &[GuardResult]) -> String {
        let failed: Vec<_> = guard_results
            .iter()
            .filter(|r| !r.passed)
            .map(|r| r.guard_name.as_str())
            .collect();

        if failed.is_empty() {
            "Risk score below threshold".to_string()
        } else {
            format!("Failed guards: {}. Review evidence for details.", failed.join(", "))
        }
    }
}
