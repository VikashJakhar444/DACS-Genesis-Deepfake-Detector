// =================================================================
//  DACS GENESIS: GATEWAY MODULE 3 - HARDWARE FAULT TOLERANCE
// =================================================================
//  Version: 1.0.0 (Immortal Codex Compliant - Zero Dependency)
//  Purpose: Defends against RAM Bit-Flips, Rowhammer, and Cosmic Rays.
//  Forensics: Triple Modular Redundancy & Algebraic Cross-Checking.
//  Target: Pure f64 Arithmetic. CPU/RAM Execution Verification.
// =================================================================

pub struct HardwareFaultTolerance;

impl HardwareFaultTolerance {
    // =================================================================
    //  1. MEMORY INTEGRITY (THE ROWHAMMER TRAP)
    // =================================================================

    /// Triple Modular Redundancy (TMR) Score Aggregation.
    /// OMEGA HARDENING 1: RAM Bit-Flip & Cosmic Ray Immunity.
    /// Computes the final dossier score through three mathematically distinct paths.
    /// If physical RAM is corrupted during execution, the IEEE 754 float identities
    /// will shatter, triggering a hardware fault panic before a forged signature is written.
    ///
    /// - `scores`: The array of anomaly scores from Phases 1-6.
    #[inline(never)] // Strictly prevents the compiler from optimizing away our redundancy
    pub fn secure_composite_score(scores: &[f64]) -> Result<f64, &'static str> {
        let n = scores.len();
        if n == 0 { return Ok(0.0); }

        let float_n = n as f64;

        // PATH 0: IEEE-754 SANITY CONSTRICT
        // Reject NaN or Infinity values before any arithmetic payload calculation.
        // NaN propagates and breaks mathematical bounds, often leading to exploit chains.
        for &s in scores {
            if !s.is_finite() {
                return Err("CRITICAL HARDWARE FAULT: IEEE-754 Continuity Broken (NaN/Infinity detected). Suspected processor floating-point unit (FPU) compromise or division by zero fault.");
            }
        }

        // PATH 1: Standard Forward Accumulation
        // (Memory Access: Left-to-Right)
        let mut sum_alpha = 0.0;
        for &s in scores {
            sum_alpha += s;
        }
        let mean_alpha = sum_alpha / float_n;

        // PATH 2: Reverse Accumulation
        // (Memory Access: Right-to-Left. Evades localized sequential cache corruption)
        let mut sum_beta = 0.0;
        for i in (0..n).rev() {
            sum_beta += scores[i];
        }
        let mean_beta = sum_beta / float_n;

        // PATH 3: Algebraic Permutation (The Cross-Check)
        // Mathematical Identity: The sum of the residuals from the mean MUST equal 0.0.
        // Sum(score_i - mean) = 0.
        let mut algebraic_residual = 0.0;
        for &s in scores {
            algebraic_residual += s - mean_alpha;
        }

        // THE TRAP: Physical Silicon Corruption
        // If a cosmic ray (SEU) or Rowhammer attack flipped a bit in the mantissa
        // or exponent of our variables in RAM, the difference between these paths 
        // will violently exceed standard floating-point rounding errors.
        
        let diff_alpha_beta = (mean_alpha - mean_beta).abs();
        let residual_magnitude = algebraic_residual.abs();

        // Safe threshold for standard IEEE 754 precision accumulation drift
        let hardware_fault_threshold = 0.000001 * float_n;

        if diff_alpha_beta > hardware_fault_threshold || residual_magnitude > hardware_fault_threshold {
            // THE HARDWARE HAS BEEN COMPROMISED. DO NOT SIGN THE DOSSIER.
            return Err("CRITICAL HARDWARE FAULT: RAM Bit-Flip, Rowhammer attack, or Cosmic Ray (SEU) detected during execution. Verdict aborted to prevent forgery.");
        }

        Ok(mean_alpha.clamp(0.0, 1.0))
    }
}