use crate::error::KernelError;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct CircuitArtifacts {
    pub wasm_path: PathBuf,
    pub zkey_path: PathBuf,
    pub witness_generator_path: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub struct CircuitManager;

impl CircuitManager {
    pub fn load_artifacts(
        wasm_path: impl AsRef<Path>,
        zkey_path: impl AsRef<Path>,
        witness_generator_path: Option<impl AsRef<Path>>,
    ) -> Result<CircuitArtifacts, KernelError> {
        let wasm_path = wasm_path.as_ref().to_path_buf();
        let zkey_path = zkey_path.as_ref().to_path_buf();
        let witness_generator_path = witness_generator_path.map(|p| p.as_ref().to_path_buf());

        validate_file(&wasm_path, ".wasm")?;
        validate_file(&zkey_path, ".zkey")?;
        if let Some(path) = &witness_generator_path {
            validate_file(path, ".js")?;
        }

        Ok(CircuitArtifacts {
            wasm_path,
            zkey_path,
            witness_generator_path,
        })
    }
}

fn validate_file(path: &Path, ext: &str) -> Result<(), KernelError> {
    let metadata = fs::metadata(path)
        .map_err(|_| KernelError::InvalidArtifacts(format!("missing file: {}", path.display())))?;

    if !metadata.is_file() {
        return Err(KernelError::InvalidArtifacts(format!(
            "not a file: {}",
            path.display()
        )));
    }

    if path.extension().and_then(|e| e.to_str()) != Some(&ext[1..]) {
        return Err(KernelError::InvalidArtifacts(format!(
            "expected {} extension for {}",
            ext,
            path.display()
        )));
    }

    Ok(())
}
