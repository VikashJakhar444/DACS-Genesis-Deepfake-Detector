// =================================================================
//  DACS GENESIS: CHEMISTRY LAYER - MODULE REGISTRY
// =================================================================
//  Phase 3: The Chemistry Layer.
//  Proves that digital media lacks a physical hardware footprint.
//  If image/audio/document lacks these chemical signatures, it is AI.
//  Target: Zero-Dependency. Survivable. C-Compatible.
// =================================================================

pub mod silicon;
pub mod dispersion;
pub mod transducer;
pub mod substrate;
pub mod oscillator;
pub mod codec;
pub mod phosphor;

// Re-export key types for convenient access from the crate root
pub use silicon::{SensorProfile, Silicon};
pub use dispersion::{GlassProfile, Dispersion};
pub use transducer::{TransducerProfile, Transducer};
pub use substrate::{PrintProfile, Substrate};
pub use oscillator::{OscillatorProfile, Oscillator};
pub use codec::Codec;
pub use phosphor::Phosphor;
