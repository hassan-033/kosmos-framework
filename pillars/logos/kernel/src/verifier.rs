use crate::error::KernelError;
use crate::types::ProofBundle;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};
use tempfile::tempdir;

#[derive(Debug, Clone, Copy)]
pub struct VerifierKernel {
    pub latency_budget: Duration,
}

impl Default for VerifierKernel {
    fn default() -> Self {
        Self {
            latency_budget: Duration::from_millis(10),
        }
    }
}

impl VerifierKernel {
    pub fn verify(
        &self,
        verification_key_path: &Path,
        proof_bundle: &ProofBundle,
    ) -> Result<bool, KernelError> {
        let work_dir = tempdir()?;
        let proof_path = work_dir.path().join("proof.json");
        let public_path = work_dir.path().join("public.json");

        fs::write(&proof_path, serde_json::to_vec(&proof_bundle.proof)?)?;
        fs::write(
            &public_path,
            serde_json::to_vec(&proof_bundle.public_signals)?,
        )?;

        let start = Instant::now();
        let output = Command::new("snarkjs")
            .args([
                "groth16",
                "verify",
                verification_key_path.to_string_lossy().as_ref(),
                public_path.to_string_lossy().as_ref(),
                proof_path.to_string_lossy().as_ref(),
            ])
            .output()?;
        let elapsed = start.elapsed();

        if elapsed > self.latency_budget {
            return Err(KernelError::VerificationLatencyExceeded {
                budget_ms: self.latency_budget.as_millis(),
                actual_ms: elapsed.as_millis(),
            });
        }

        if !output.status.success() {
            return Err(KernelError::ExternalTool(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.contains("OK"))
    }
}
