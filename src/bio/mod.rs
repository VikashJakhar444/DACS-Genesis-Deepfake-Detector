// =================================================================
//  DACS GENESIS: BIOLOGY LAYER - MODULE REGISTRY
// =================================================================
//  Phase 4: The Biology Layer.
//  Proves digital media lacks a biological nervous system footprint.
//  If a face/voice/motion violates these laws, the organism is synthetic.
//  Target: Zero-Dependency. Survivable. C-Compatible.
// =================================================================

pub mod neurology;
pub mod vascular;
pub mod anatomy;
pub mod kinesiology;
pub mod vocal_tract;

// Re-export key types for convenient access from the crate root
pub use neurology::{NeurologicalProfile, Neurology};
pub use vascular::Vascular;
pub use anatomy::Anatomy;
pub use kinesiology::Kinesiology;
pub use vocal_tract::VocalTract;
