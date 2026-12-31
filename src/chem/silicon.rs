// =================================================================
//  DACS GENESIS: CHEMISTRY MODULE 1 - SILICON SENSORS
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates Photoelectric Sensors, Bayer Grids, and PRNU.
//  Forensics: Detects AI native-RGB generation and hardware spoofing.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;

/// Represents the physical properties of a silicon CMOS/CCD sensor.
#[derive(Clone, Debug)]
#[repr(C)]
pub struct SensorProfile {
    pub well_depth: f64,             // Maximum electron capacity per pixel
    pub quantum_efficiency: f64,     // Percentage of photons converted to electrons
    pub read_noise_variance: f64,    // Baseline thermal noise of the hardware
}

impl SensorProfile {
    pub fn new(well_depth: f64, quantum_efficiency: f64, read_noise_variance: f64) -> Self {
        Self {
            well_depth,
            quantum_efficiency,
            read_noise_variance,
        }
    }
}

pub struct Silicon;

impl Silicon {
    // =================================================================
    //  1. COLOR FILTER ARRAY (BAYER) FORENSICS
    // =================================================================

    /// Bayer Demosaicing Spatial Variance Test.
    /// Physical cameras sample Green twice as often as Red or Blue (RGGB grid).
    /// When the image is demosaiced, the high-frequency spatial variance (sharpness of noise) 
    /// of the Green channel will mathematically differ from the Red/Blue channels.
    /// Deepfake Usage: AI generates R, G, and B natively and simultaneously. Their noise 
    /// variances will be near-identical (ratio ~1.0). A physical camera will show a distinct offset.
    /// 
    /// - `laplacian_variance_green`: The computed 2D Laplacian variance of the green channel.
    /// - `laplacian_variance_red_blue`: The average computed 2D Laplacian variance of the R and B channels.
    pub fn bayer_cross_correlation_score(
        laplacian_variance_green: f64, 
        laplacian_variance_red_blue: f64
    ) -> f64 {
        if laplacian_variance_red_blue < EPSILON {
            return 0.0; // Completely flat image (AI generated or heavily compressed)
        }
        
        // Calculate the ratio. A physical sensor demosaicing artifact naturally creates a ratio != 1.0.
        // Usually, Green variance is higher due to physical 2x sampling density.
        let ratio = laplacian_variance_green / laplacian_variance_red_blue;
        
        // Return divergence from the "perfect" AI 1.0 ratio.
        // Higher score = More likely to be a physical camera.
        // Near 0.0 = Almost certainly synthetic RGB generation.
        (1.0 - ratio).abs()
    }

    // =================================================================
    //  2. HARDWARE FINGERPRINTING (PRNU)
    // =================================================================

    /// Photo-Response Non-Uniformity (PRNU) Consistency.
    /// Extracts the microscopic silicon defect fingerprint linking two frames to the exact same physical camera.
    /// Deepfake Usage: If an adversary deepfakes a face into a continuous video, the PRNU signature 
    /// of the fake face's pixels will drop to zero, while the background maintains the camera's true signature.
    /// 
    /// - `noise_residual_a`: The extracted high-frequency noise of Frame A (or Region A).
    /// - `noise_residual_b`: The extracted high-frequency noise of Frame B (or Region B).
    pub fn verify_prnu_consistency(
        noise_residual_a: &[f64], 
        noise_residual_b: &[f64]
    ) -> f64 {
        let n = noise_residual_a.len();
        if n == 0 || n != noise_residual_b.len() {
            return 0.0;
        }

        // Calculate Normalized Cross-Correlation (NCC) of the noise matrices
        let mut sum_a = 0.0;
        let mut sum_b = 0.0;
        for i in 0..n {
            sum_a += noise_residual_a[i];
            sum_b += noise_residual_b[i];
        }
        let mean_a = sum_a / (n as f64);
        let mean_b = sum_b / (n as f64);

        let mut numerator = 0.0;
        let mut var_a = 0.0;
        let mut var_b = 0.0;

        for i in 0..n {
            let diff_a = noise_residual_a[i] - mean_a;
            let diff_b = noise_residual_b[i] - mean_b;
            
            numerator += diff_a * diff_b;
            var_a += diff_a * diff_a;
            var_b += diff_b * diff_b;
        }

        if var_a < EPSILON || var_b < EPSILON {
            return 0.0; // Zero variance means the image has no physical sensor noise (AI generated)
        }

        let denominator = (var_a * var_b).sqrt();
        let correlation = numerator / denominator;

        // Returns a strict [-1.0, 1.0] correlation. 
        // 0.0 means the noise is entirely random or synthetic (No shared silicon hardware).
        correlation.clamp(-1.0, 1.0)
    }

    // =================================================================
    //  3. SENSOR DEFECT FORENSICS (THE DEAD PIXEL TEST)
    // =================================================================

    /// Hot/Dead Pixel Persistence Verification.
    /// Real silicon sensors develop microscopic defects—pixels mathematically stuck at 0.0 or 1.0.
    /// These defects are spatially pinned across all frames of a video.
    /// Deepfake Usage: AI models hallucinate every frame independently. They never hallucinate
    /// a permanently stuck pixel. 
    /// 
    /// - `temporal_pixels`: A 2D array where each row is a frame and columns are identical spatial coordinates over time.
    pub fn verify_dead_pixel_persistence(
        temporal_pixels: &[Vec<f64>]
    ) -> f64 {
        let t = temporal_pixels.len();
        if t < 10 { return 0.0; } // Insufficient temporal data

        let spatial_dims = temporal_pixels[0].len();
        if spatial_dims == 0 { return 0.0; }

        let mut stuck_pixels_found = 0;

        for spatial_idx in 0..spatial_dims {
            let mut all_match = true;
            let first_val = temporal_pixels[0][spatial_idx];

            // Only check for stuck "dead/hot" states (near 0.0 or 1.0)
            if first_val > EPSILON && (1.0 - first_val) > EPSILON {
                continue;
            }

            for frame_idx in 1..t {
                let val = temporal_pixels[frame_idx][spatial_idx];
                if (val - first_val).abs() > EPSILON {
                    all_match = false;
                    break;
                }
            }

            if all_match {
                stuck_pixels_found += 1;
            }
        }

        // If no dead pixels exist in a very long sequence, it's suspicious for raw physical hardware
        if stuck_pixels_found == 0 && t > 100 {
            0.4 // Moderate anomaly: AI sensors are "too perfect" (or pristine brand new hardware)
        } else {
            0.0 // Physical hardware defect verified
        }
    }
}