// =================================================================
//  DACS GENESIS: MODULE 3 - DETERMINISTIC RANDOMNESS (OmegaRng)
// =================================================================
//  Version: 1.0.0
//  Algorithm: PCG-XSH-RR 64/32 (Permuted Congruential Generator)
//  Why: Fast, statistically strong, small state, 100% deterministic.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use std::f64::consts::PI;
use crate::math::geometry::Vec3;

/// THE OMEGA RNG
/// A deterministic generator that creates the Universe's noise.
#[derive(Clone, Debug)]
#[repr(C)]
pub struct OmegaRng {
    state: u64, // The internal state of the generator.
    inc: u64,   // The stream selector (must be odd).
}

impl OmegaRng {
    // --- INITIALIZATION ---

    /// Create a new RNG from a 64-bit seed.
    /// Returns the exact same sequence for the same seed, forever.
    pub fn new(seed: u64) -> Self {
        let mut rng = OmegaRng {
            state: 0,
            inc: (seed << 1) | 1, // Ensure increment is odd
        };
        rng.next_u32(); // Warm up 1
        rng.state = rng.state.wrapping_add(seed);
        rng.next_u32(); // Warm up 2
        rng
    }

    // --- CORE GENERATION ---

    /// Generates the next 32-bit unsigned integer.
    /// This is the raw engine of the PCG algorithm.
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let oldstate = self.state;
        // Linear Congruential Generator Step
        self.state = oldstate
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(self.inc);
        
        // Permutation Step (Xorshift + Rotate)
        let xorshifted = ((oldstate >> 18) ^ oldstate) >> 27;
        let rot = oldstate >> 59;
        let res = (xorshifted as u32) >> rot;
        res | ((xorshifted as u32) << (32u64.wrapping_sub(rot) & 31))
    }

    /// Generates a 64-bit unsigned integer (combining two 32-bit calls).
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let u1 = self.next_u32() as u64;
        let u2 = self.next_u32() as u64;
        (u1 << 32) | u2
    }

    /// Generates a float between 0.0 (inclusive) and 1.0 (exclusive).
    #[inline]
    pub fn next_f64(&mut self) -> f64 {
        // Divide by 2^32
        (self.next_u32() as f64) * 2.328_306_436_538_696_3e-10
    }

    /// Generates a boolean (Coin Flip).
    #[inline]
    pub fn next_bool(&mut self) -> bool {
        (self.next_u32() & 1) == 1
    }

    // --- RANGED GENERATION ---

    /// Returns a value in [min, max).
    /// Safe against range inversion.
    pub fn range_f64(&mut self, min: f64, max: f64) -> f64 {
        if min >= max { return min; }
        min + (max - min) * self.next_f64()
    }

    /// Returns an integer in [min, max).
    pub fn range_u32(&mut self, min: u32, max: u32) -> u32 {
        if min >= max { return min; }
        let range = max - min;
        // Simple modulo has bias, but for simulation speed we accept it 
        // unless range is close to u32::MAX.
        min + (self.next_u32() % range)
    }

    // --- STATISTICAL DISTRIBUTIONS ---

    /// Gaussian (Normal) Distribution.
    /// Uses Box-Muller transform.
    /// - mean: Center of the bell curve.
    /// - std_dev: Width of the bell curve.
    /// Deepfake Usage: Real sensor noise is Gaussian.
    /// OMEGA PATCH 1.1: Clamp u1 to MIN_POSITIVE to absolutely prevent ln(0.0) -> -INFINITY -> NaN cascades.
    pub fn gaussian(&mut self, mean: f64, std_dev: f64) -> f64 {
        let u1 = self.next_f64().max(f64::MIN_POSITIVE);
        let u2 = self.next_f64();
        
        let z0 = (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos();
        mean + z0 * std_dev
    }

    /// Poisson Distribution.
    /// Uses Knuth's algorithm.
    /// - lambda: Average rate of events.
    /// Deepfake Usage: Photon shot noise (grain) follows Poisson logic.
    pub fn poisson(&mut self, lambda: f64) -> u64 {
        // OMEGA PATCH 2.0: Hard iteration cap.
        // When lambda > ~710, (-lambda).exp() underflows to f64::0.0.
        // p *= next_f64() can never reach 0.0 → infinite loop DoS.
        // Law 5 (Graceful Degradation): cap at 10_000 to return a safe approximation.
        const MAX_ITER: u64 = 10_000;
        let l = (-lambda).exp();
        let mut k = 0u64;
        let mut p = 1.0;
        loop {
            k += 1;
            p *= self.next_f64();
            if p <= l || k >= MAX_ITER {
                return k - 1;
            }
        }
    }

    // --- GEOMETRIC DISTRIBUTIONS ---

    /// Returns a random point inside a Unit Sphere (radius 1).
    pub fn inside_unit_sphere(&mut self) -> Vec3 {
        loop {
            let p = Vec3::new(
                self.range_f64(-1.0, 1.0),
                self.range_f64(-1.0, 1.0),
                self.range_f64(-1.0, 1.0)
            );
            if p.mag_sq() < 1.0 {
                return p;
            }
        }
    }

    /// Returns a random Unit Vector (Point ON sphere surface).
    /// Essential for Ray Tracing diffuse reflections.
    pub fn on_unit_sphere(&mut self) -> Vec3 {
        self.inside_unit_sphere().normalize()
    }

    // --- UTILITIES ---

    /// Fisher-Yates Shuffle.
    /// Randomizes a slice in O(n) time.
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        let len = slice.len();
        if len < 2 { return; }
        for i in (1..len).rev() {
            // Pick index from 0 to i
            let j = (self.next_u32() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }
}

// =================================================================
//  EXTENSION: PERSISTENCE & TIME PHYSICS (The Missing Link)
// =================================================================

impl OmegaRng {
    // --- PERSISTENCE (SAVE / LOAD) ---

    /// Exports the internal state.
    /// Essential for saving the simulation to disk.
    /// Returns (state, increment).
    pub fn save_state(&self) -> (u64, u64) {
        (self.state, self.inc)
    }

    /// Restores the generator from a saved state.
    /// Essential for resuming a simulation exactly where it left off.
    pub fn restore_state(state: u64, inc: u64) -> Self {
        Self { state, inc }
    }

    // --- TEMPORAL PHYSICS ---

    /// Exponential Distribution.
    /// Describes the time between events in a Poisson process.
    /// - lambda: Rate parameter (events per unit time).
    /// Usage: "How long until the next particle decay?" or "How long until the server crashes?"
    pub fn exponential(&mut self, lambda: f64) -> f64 {
        // Formula: -ln(U) / lambda
        // We use (1.0 - next_f64) to avoid ln(0).
        let u = 1.0 - self.next_f64();
        -u.ln() / lambda
    }

    /// Returns true with probability p (0.0 to 1.0).
    /// Bernoulli Distribution.
    pub fn chance(&mut self, p: f64) -> bool {
        self.next_f64() < p
    }
}