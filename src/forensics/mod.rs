// =================================================================
//  DACS GENESIS: FORENSICS LAYER - MODULE REGISTRY
// =================================================================
//  Phase 6 (Apex): The Forensics Layer.
//  The final, legally admissible enforcement layer of DACS GENESIS.
//  Validates Chain of Custody, traps invisible watermarks, destroys
//  evasion tactics, and generates the Supreme Court Dossier.
//  Target: Zero-Dependency. Survivable. C-Compatible.
// =================================================================

pub mod streaming_provenance;
pub mod compression_scars;
pub mod steganography;
pub mod generative_glitch;
pub mod forensic_manifest;
pub mod analog_recapture;
pub mod enf_provenance;
pub mod sensor_prnu;
// Re-export key types for convenient access from the crate root
pub use streaming_provenance::StreamingProvenance;
pub use compression_scars::CompressionScars;
pub use steganography::Steganography;
pub use generative_glitch::GenerativeGlitch;
pub use forensic_manifest::ForensicManifest;
pub use analog_recapture::AnalogRecapture;
pub use enf_provenance::EnfProvenance;
pub use sensor_prnu::SensorPrnu;
