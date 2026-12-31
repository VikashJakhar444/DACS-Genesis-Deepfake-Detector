// =================================================================
//  DACS GENESIS: MODULE 1 - UNIVERSAL CONSTANTS
// =================================================================
//  Version: 1.0.0
//  Standard: CODATA 2018 (International System of Units)
//  Purpose: The Immutable Laws of Physics and Mathematics.
//  Survivability: Infinite (Pure f64, No Dependencies).
// =================================================================

#![allow(clippy::approx_constant)]

/// THE MATHEMATICAL TRUTHS
/// Ratios and irrational numbers fundamental to geometry.

/// Archimedes' Constant (Pi). Ratio of a circle's circumference to its diameter.
pub const PI: f64 = 3.14159265358979323846264338327950288;

/// Tau (2 * Pi). The true circle constant for rotation calculations.
pub const TAU: f64 = 6.28318530717958647692528676655900577;

/// Euler's Number (e). The base of natural logarithms. Critical for growth/decay.
pub const E: f64 = 2.71828182845904523536028747135266250;

/// The Golden Ratio (Phi). Found in nature, spirals, and aesthetics.
pub const GOLDEN_RATIO: f64 = 1.61803398874989484820458683436563811;

/// Square Root of 2. The diagonal of a unit square.
pub const SQRT_2: f64 = 1.41421356237309504880168872420969808;

/// Square Root of 3. The diagonal of a unit cube.
pub const SQRT_3: f64 = 1.73205080756887729352744634150587236;


/// THE PHYSICAL LAWS (SI BASE UNITS)
/// These define how the Universe interacts.

/// Speed of Light in Vacuum (c). The cosmic speed limit.
/// Unit: meters / second (m/s)
pub const C: f64 = 299_792_458.0;

/// Newtonian Constant of Gravitation (G). The force between masses.
/// Unit: m^3 * kg^-1 * s^-2
pub const G: f64 = 6.674_30e-11;

/// Planck Constant (h). The quantization of energy.
/// Unit: Joule * second (J·s)
pub const H: f64 = 6.626_070_15e-34;

/// Reduced Planck Constant (h-bar). h / 2pi. Used in Quantum Mechanics.
pub const H_BAR: f64 = 1.054_571_817e-34;

/// Boltzmann Constant (k_B). Relates energy to temperature.
/// Unit: Joules / Kelvin (J/K)
pub const K_B: f64 = 1.380_649e-23;

/// Avogadro Constant (N_A). Number of atoms in a mole.
/// Unit: 1 / mole (mol^-1)
pub const N_A: f64 = 6.022_140_76e23;

/// Elementary Charge (e). The electric charge of a single proton.
/// Unit: Coulombs (C)
pub const Q_E: f64 = 1.602_176_634e-19;

/// Vacuum Permittivity (epsilon_0). Capability of vacuum to permit electric fields.
/// Unit: Farads / meter (F/m)
pub const EPSILON_0: f64 = 8.854_187_812_8e-12;


/// THE ATOMIC MASSES
/// Essential for Chemistry and Material Simulation.

/// Mass of an Electron (m_e).
/// Unit: Kilograms (kg)
pub const MASS_ELECTRON: f64 = 9.109_383_701_5e-31;

/// Mass of a Proton (m_p).
/// Unit: Kilograms (kg)
pub const MASS_PROTON: f64 = 1.672_621_923_69e-27;

/// Mass of a Neutron (m_n).
/// Unit: Kilograms (kg)
pub const MASS_NEUTRON: f64 = 1.674_927_498_04e-27;


/// DEEPFAKE DETECTION THRESHOLDS
/// These are empirical values derived from human physiology.
/// If a signal crosses these, it is likely Synthetic.

/// Minimum Shannon Entropy for real 4K skin texture.
/// Below this, the texture is too smooth (GAN artifact).
pub const THRESHOLD_SKIN_ENTROPY: f64 = 4.25;

/// Maximum Variance allowed for a "flat" surface.
/// Above this, the noise is inconsistent.
pub const THRESHOLD_SURFACE_NOISE: f64 = 0.005;

/// The maximum angular deviation (in dot product) for consistent lighting.
/// If shadow vectors differ by more than this, lighting is fake.
pub const THRESHOLD_LIGHT_DEVIATION: f64 = 0.98; // approx 11 degrees cosine

// --- COMPUTATIONAL LIMITS ---
/// The smallest number such that (1.0 + EPSILON) != 1.0.
/// Critical for comparing floats. If (a - b).abs() < EPSILON, they are equal.
pub const EPSILON: f64 = f64::EPSILON;

/// Infinite value. Used for initializing "Min/Max" searches.
pub const INFINITY: f64 = f64::INFINITY;

/// Standard Gravity (Earth). Used as a baseline for acceleration checks.
/// Unit: m/s^2
pub const STANDARD_GRAVITY: f64 = 9.80665;

/// Standard Atmosphere. Used for pressure/fluid calculations.
/// Unit: Pascals (Pa)
pub const STANDARD_ATMOSPHERE: f64 = 101_325.0;

// OMEGA PATCH 4: Kinematic Singularity Threshold
// Used strictly for Inverse Kinematics to separate macroscopic physical joint locks from microscopic floating-point epsilons.
pub const IK_SINGULARITY_THRESHOLD: f64 = 1e-6;