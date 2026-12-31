// =================================================================
//  DACS GENESIS: CHEMISTRY MODULE 6 - COMPRESSION ENTROPY
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates JPEG/MPEG Quantization and Macroblock Artifacts.
//  Forensics: Detects Double Quantization (DQ) and localized AI Face-Swaps.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;

pub struct Codec;

impl Codec {
    // =================================================================
    //  1. SPATIAL MACROBLOCK FORENSICS (THE 8X8 GRID TEST)
    // =================================================================

    /// Block Artifact Energy (BAE) Calculator.
    /// OMEGA PATCH 1: Dynamic Phase Discovery.
    /// Solves for the true 8x8 macroblock grid offset before calculating energy, 
    /// completely neutralizing the "JPEG Crop" deepfake laundering exploit.
    /// Returns: (Artifact Energy Ratio, Discovered Crop Offset)
    pub fn calculate_block_artifact_energy(pixel_scanline: &[f64]) -> (f64, usize) {
        let n = pixel_scanline.len();
        if n < 16 { return (1.0, 0); } // Insufficient data to find an 8x8 grid

        let mut phase_energy = [0.0_f64; 8];
        let mut phase_counts = [0.0_f64; 8];

        // 1. Phase Discovery: Sweep all 8 possible macroblock offsets
        for i in 1..n {
            let diff = (pixel_scanline[i] - pixel_scanline[i - 1]).abs();
            for phi in 0..8 {
                if (i + phi) % 8 == 0 {
                    phase_energy[phi] += diff;
                    phase_counts[phi] += 1.0;
                }
            }
        }

        // 2. Lock onto the true physical grid (Maximum Gradient Discontinuity)
        let mut max_avg_energy = -1.0;
        let mut best_phi = 0;

        for phi in 0..8 {
            let avg = if phase_counts[phi] > 0.0 { phase_energy[phi] / phase_counts[phi] } else { 0.0 };
            if avg > max_avg_energy {
                max_avg_energy = avg;
                best_phi = phi;
            }
        }

        // 3. Calculate internal variance (Everything EXCEPT the discovered boundary)
        let mut internal_diff = 0.0;
        let mut internal_count = 0.0;

        for i in 1..n {
            if (i + best_phi) % 8 != 0 {
                internal_diff += (pixel_scanline[i] - pixel_scanline[i - 1]).abs();
                internal_count += 1.0;
            }
        }

        let avg_internal = if internal_count > 0.0 { internal_diff / internal_count } else { EPSILON };
        
        // Ratio of boundary discontinuity vs internal natural variance.
        let energy_ratio = max_avg_energy / avg_internal.max(EPSILON);

        (energy_ratio, best_phi)
    }


    /// Double Quantization (DQ) Mismatch Score.
    /// Compares the compression history of two different regions in the same image/video.
    /// Deepfake Usage: If Region A (Background) has an artifact energy of 1.6 (Compressed Twice),
    /// and Region B (Target Face) has an energy of 1.0 (Compressed Once), this returns a severe mismatch score.
    pub fn quantization_mismatch_score(energy_region_a: f64, energy_region_b: f64) -> f64 {
        let min_e = energy_region_a.min(energy_region_b).max(EPSILON);
        let max_e = energy_region_a.max(energy_region_b);
        
        // A perfect match returns 0.0. 
        // Any value > 0.0 indicates different chemical/digital compression histories.
        (max_e / min_e) - 1.0
    }
}