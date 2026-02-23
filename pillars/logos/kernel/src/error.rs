use thiserror::Error;

#[derive(Debug, Error)]
pub enum KernelError {
    #[error("io failure: {0}")]
    Io(#[from] std::io::Error),

    #[error("json serialization failure: {0}")]
    Json(#[from] serde_json::Error),

    #[error("invalid circuit artifacts: {0}")]
    InvalidArtifacts(String),

    #[error("external tool failure: {0}")]
    ExternalTool(String),

    #[error("proof verification exceeded latency budget of {budget_ms}ms (actual={actual_ms}ms)")]
    VerificationLatencyExceeded { budget_ms: u128, actual_ms: u128 },
}
