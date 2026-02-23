# Logos Protocol Kernel (R1CS + Groth16)

This repository now contains the core kernel for **The Logos Protocol**, designed for off-chain proving and succinct on-device verification.

## Project Structure

```text
/workspace/kosmos-framework
├── pillars/
│   └── logos/
│       └── kernel/
│           ├── Cargo.toml
│           ├── circuits/
│           │   └── multiplier.circom
│           └── src/
│               ├── circuit_manager.rs
│               ├── error.rs
│               ├── lib.rs
│               ├── prover.rs
│               ├── r1cs.rs
│               ├── types.rs
│               └── verifier.rs
└── README.md
```

## Core Components

- **R1CS wrapper**: `R1csInstance`, `R1csConstraint`, `LinearCombination` provide a basic in-memory Rank-1 Constraint System API.
- **CircuitManager**: validates and loads `.wasm`, `.zkey`, and optional witness generator `.js` artifacts.
- **ProverService**: uses `snarkjs` (Groth16) to compute witnesses and proofs from Circom artifacts.
- **VerifierKernel**: performs proof verification with a default strict latency budget of **10ms**.
- **Security model**:
  - private inputs are passed via `SecretInputMap` (zeroized on drop),
  - temporary input files are written with restrictive permissions on Unix (`0600`),
  - no input contents are logged.

## Local Setup (Single Laptop)

### 1) Install prerequisites

- Rust toolchain (stable): <https://rustup.rs>
- Node.js (>=18)
- Circom compiler
- SnarkJS

```bash
npm install -g snarkjs
```

### 2) Build the kernel

```bash
cd pillars/logos/kernel
cargo build
```

### 3) Run tests

```bash
cargo test
```

### 4) Compile sample circuit and generate proving material

```bash
cd pillars/logos/kernel/circuits
circom multiplier.circom --r1cs --wasm --sym -o build

# Powers of Tau (dev-only parameters)
snarkjs powersoftau new bn128 12 pot12_0000.ptau -v
snarkjs powersoftau contribute pot12_0000.ptau pot12_0001.ptau --name="logos-dev" -v
snarkjs powersoftau prepare phase2 pot12_0001.ptau pot12_final.ptau -v

# Groth16 setup
snarkjs groth16 setup build/multiplier.r1cs pot12_final.ptau multiplier_0000.zkey
snarkjs zkey contribute multiplier_0000.zkey multiplier_final.zkey --name="logos-dev-zkey" -v
snarkjs zkey export verificationkey multiplier_final.zkey verification_key.json
```

### 5) Example input and proof generation

```bash
cat > input.json << 'JSON'
{ "a": 3, "b": 11 }
JSON

snarkjs wtns calculate build/multiplier_js/multiplier.wasm input.json witness.wtns
snarkjs groth16 prove multiplier_final.zkey witness.wtns proof.json public.json
snarkjs groth16 verify verification_key.json public.json proof.json
```

If verification reports `OK!`, the end-to-end flow is working.
