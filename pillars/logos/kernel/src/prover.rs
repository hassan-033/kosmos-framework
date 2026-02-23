use crate::circuit_manager::CircuitArtifacts;
use crate::error::KernelError;
use crate::types::{ProofBundle, PublicInputMap, SecretInputMap};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

#[derive(Debug, Default)]
pub struct ProverService;

impl ProverService {
    pub fn generate_proof(
        &self,
        artifacts: &CircuitArtifacts,
        public_inputs: PublicInputMap,
        private_inputs: SecretInputMap,
    ) -> Result<ProofBundle, KernelError> {
        let work_dir = tempdir()?;
        let input_path = work_dir.path().join("input.json");
        let witness_path = work_dir.path().join("witness.wtns");
        let proof_path = work_dir.path().join("proof.json");
        let public_signals_path = work_dir.path().join("public.json");

        let mut full_inputs = public_inputs;
        for (k, v) in private_inputs.as_map() {
            full_inputs.insert(k.clone(), v.clone());
        }

        write_json_secure(&input_path, &full_inputs)?;

        run_snarkjs(&[
            "wtns",
            "calculate",
            artifacts.wasm_path.to_string_lossy().as_ref(),
            input_path.to_string_lossy().as_ref(),
            witness_path.to_string_lossy().as_ref(),
        ])?;

        run_snarkjs(&[
            "groth16",
            "prove",
            artifacts.zkey_path.to_string_lossy().as_ref(),
            witness_path.to_string_lossy().as_ref(),
            proof_path.to_string_lossy().as_ref(),
            public_signals_path.to_string_lossy().as_ref(),
        ])?;

        let proof = read_json(&proof_path)?;
        let public_signals = read_json(&public_signals_path)?;

        Ok(ProofBundle {
            proof,
            public_signals,
        })
    }
}

fn run_snarkjs(args: &[&str]) -> Result<(), KernelError> {
    let output = Command::new("snarkjs").args(args).output()?;
    if !output.status.success() {
        return Err(KernelError::ExternalTool(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ));
    }
    Ok(())
}

fn read_json(path: &Path) -> Result<serde_json::Value, KernelError> {
    let data = fs::read(path)?;
    Ok(serde_json::from_slice(&data)?)
}

fn write_json_secure(path: &Path, value: &PublicInputMap) -> Result<(), KernelError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .mode(0o600)
            .open(path)?;
        let body = serde_json::to_vec(value)?;
        file.write_all(&body)?;
        file.flush()?;
    }

    #[cfg(not(unix))]
    {
        let body = serde_json::to_vec(value)?;
        fs::write(path, body)?;
    }

    Ok(())
}
