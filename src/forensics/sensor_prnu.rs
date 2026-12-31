// =================================================================
//  DACS GENESIS: FORENSICS — SENSOR PRNU PROVENANCE
// =================================================================
//  Classification: LAW 11 + LAW 9 ENFORCEMENT (PHYSICAL NOISE)
//  Version: 1.1.0 (Immortal Codex Compliant - Zero Dependency)
//  Purpose: Generative models construct images from latent spaces.
//           Physical cameras capture images using a silicon CMOS/CCD
//           sensor. Every pixel in a physical sensor has a unique,
//           constant pattern of light sensitivity variation known as
//           Photo-Response Non-Uniformity (PRNU).
//
//  Physical reality: PRNU acts as an invisible hardware fingerprint.
//  Synthetic reality: Generative AI produces imagery lacking a coherent,
//                     global PRNU noise signature, or splices objects
//                     with conflicting noise profiles.
// =================================================================

use crate::math::constants::EPSILON;

pub struct SensorPrnu;

impl SensorPrnu {
    // =================================================================
    //  CHECK 1: PRNU High-Frequency Extraction & Coherence
    // =================================================================
    
    /// Extracts the high-frequency residual (PRNU proxy) from the signal
    /// and analyzes its spatial stationarity. Real PRNU is stationary and
    /// homogeneous across flat fields. Synthetic imagery is either too
    /// mathematically smooth or has patchy, incoherent pseudo-noise.
    ///
    /// # Arguments
    /// * `signal` - Extracted 1D signal (proxy for 2D image raster)
    /// * `grid_dim` - Approximated width of the image (e.g. 512 for 512x512)
    pub fn verify_prnu_coherence(signal: &[f64], grid_dim: usize) -> f64 {
        let n = signal.len();
        if n < grid_dim * 2 || grid_dim < 16 {
            return 0.0; // Need a decently sized grid to extract PRNU strips
        }

        // We act like a 1D denoiser to extract the high-freq PRNU component.
        // Simplified Daubechies/Wavelet-style high-pass filter: [1, -2, 1]
        let mut prnu_noise = Vec::with_capacity(n - 2);
        for i in 1..n - 1 {
            let hf_component = signal[i] - 0.5 * (signal[i - 1] + signal[i + 1]);
            prnu_noise.push(hf_component);
        }

        if prnu_noise.is_empty() {
            return 1.0; // Total semantic void
        }

        // Chop the PRNU noise into blocks to measure spatial variance homogeneity
        let block_size = grid_dim; 
        let blocks = prnu_noise.chunks(block_size).filter(|c| c.len() == block_size).count();
        if blocks < 4 {
            return 0.0;
        }

        let mut block_variances = Vec::with_capacity(blocks);
        for chunk in prnu_noise.chunks(block_size) {
            if chunk.len() == block_size {
                let mean = chunk.iter().sum::<f64>() / block_size as f64;
                let mut var = chunk.iter()
                    .map(|&x| (x - mean) * (x - mean))
                    .sum::<f64>() / block_size as f64;
                
                // INSULATION: Prevent negative-zero mathematically
                var = var.max(0.0);
                block_variances.push(var);
            }
        }

        // PRNU is a *constant* intrinsic property of the silicon die.
        // The variance of the PRNU noise across different spatial blocks
        // should be relatively constant (homogeneous).
        let overall_var_mean = block_variances.iter().sum::<f64>() / blocks as f64;
        
        if overall_var_mean < EPSILON * 10.0 {
            // Signal is impossibly smooth. No sensor noise exists.
            // 100% Synthetic (AI generation or extreme denoising mask).
            return 1.0; 
        }

        // Coefficient of Variation of the noise variance itself
        let mut var_of_var = block_variances.iter()
            .map(|&v| (v - overall_var_mean) * (v - overall_var_mean))
            .sum::<f64>() / blocks as f64;
        
        var_of_var = var_of_var.max(0.0);
        let cv_prnu = if overall_var_mean > EPSILON {
            var_of_var.max(0.0).sqrt() / overall_var_mean
        } else {
            0.0
        };

        // Real Camera: The PRNU variance is highly stable across blocks. (cv_prnu < 0.2)
        // AI Deepfake Splice: Different image patches have totally different noise
        // or zero noise (cv_prnu > 0.5).
        
        // Map CV to anomaly score. High variation = spliced or generative.
        let splice_score = ((cv_prnu - 0.2) / 0.5).clamp(0.0, 1.0);
        splice_score
    }
}
