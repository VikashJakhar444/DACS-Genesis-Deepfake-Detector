// =================================================================
//  DACS GENESIS: PHYSICS LAYER - MODULE REGISTRY
// =================================================================
//  Phase 2: The Physics Layer.
//  Gives mathematical ghosts a physical body.
//  If video media violates these laws, it is synthetic.
//  Target: Zero-Dependency. Survivable. C-Compatible.
// =================================================================

pub mod dynamics;
pub mod optics;
pub mod acoustics;
pub mod biomechanics;
pub mod thermodynamics;

// Re-export key types for convenient access from the crate root
pub use dynamics::RigidBody;
pub use optics::{Ray, Light, Optics};
pub use acoustics::{AcousticEnvironment, Acoustics};
pub use biomechanics::Biomechanics;
pub use thermodynamics::Thermodynamics;

