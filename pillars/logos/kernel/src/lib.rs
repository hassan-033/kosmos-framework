//! Logos Protocol kernel primitives.
//! This crate provides a minimal R1CS wrapper plus proving/verifying orchestration
//! around Circom + snarkjs (Groth16).

pub mod circuit_manager;
pub mod error;
pub mod prover;
pub mod r1cs;
pub mod types;
pub mod verifier;

pub use circuit_manager::{CircuitArtifacts, CircuitManager};
pub use error::KernelError;
pub use prover::ProverService;
pub use r1cs::{LinearCombination, R1csConstraint, R1csInstance};
pub use types::{ProofBundle, PublicInputMap, SecretInputMap};
pub use verifier::VerifierKernel;

use std::path::Path;

/// Core abstraction for proving systems supported by Logos Protocol.
pub trait ProvingKernel {
    /// Generates a proof bundle from the selected circuit and inputs.
    fn prove(
        &self,
        artifacts: &CircuitArtifacts,
        public_inputs: PublicInputMap,
        private_inputs: SecretInputMap,
    ) -> Result<ProofBundle, KernelError>;

    /// Verifies a proof bundle against a verification key with a strict latency budget.
    fn verify(
        &self,
        verification_key_path: &Path,
        proof: &ProofBundle,
    ) -> Result<bool, KernelError>;
}

#[derive(Debug, Default)]
pub struct LogosKernel {
    pub prover: ProverService,
    pub verifier: VerifierKernel,
}

impl ProvingKernel for LogosKernel {
    fn prove(
        &self,
        artifacts: &CircuitArtifacts,
        public_inputs: PublicInputMap,
        private_inputs: SecretInputMap,
    ) -> Result<ProofBundle, KernelError> {
        self.prover
            .generate_proof(artifacts, public_inputs, private_inputs)
    }

    fn verify(
        &self,
        verification_key_path: &Path,
        proof: &ProofBundle,
    ) -> Result<bool, KernelError> {
        self.verifier.verify(verification_key_path, proof)
    }
}
