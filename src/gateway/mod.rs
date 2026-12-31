// =================================================================
//  DACS GENESIS: GATEWAY LAYER - MODULE REGISTRY
// =================================================================
//  Phase 7 (Shield Wall): The Immortal Gateway.
//  Protects all six science layers from physical hardware attacks,
//  quantum cryptographic forgery, VM sandboxing, compiler backdoors,
//  memory exhaustion, and codec deprecation.
//  Target: Zero-Dependency. Survivable. Immortal.
// =================================================================

pub mod raw_ingest;
pub mod quantum_seal;
pub mod fault_tolerance;
pub mod hypervisor_trap;
pub mod binary_attestation;
pub mod ingest_validator;

// Re-export key types for convenient access from the crate root
pub use raw_ingest::RawIngest;
pub use quantum_seal::QuantumSeal;
pub use fault_tolerance::HardwareFaultTolerance;
pub use hypervisor_trap::HypervisorTrap;
pub use binary_attestation::BinaryAttestation;
pub use ingest_validator::IngestValidator;
