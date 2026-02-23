use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use zeroize::Zeroize;

pub type PublicInputMap = BTreeMap<String, serde_json::Value>;

/// Secrets are wrapped in a zeroizing container to ensure in-memory cleanup on drop.
#[derive(Debug, Clone, Zeroize)]
#[zeroize(drop)]
pub struct SecretInputMap(BTreeMap<String, serde_json::Value>);

impl SecretInputMap {
    pub fn new(values: BTreeMap<String, serde_json::Value>) -> Self {
        Self(values)
    }

    pub fn as_map(&self) -> &BTreeMap<String, serde_json::Value> {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProofBundle {
    pub proof: serde_json::Value,
    pub public_signals: serde_json::Value,
}
