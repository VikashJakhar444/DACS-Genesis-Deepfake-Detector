// =================================================================
//  DACS GENESIS: FORENSICS MODULE 1B - ANALOG RE-CAPTURE
// =================================================================
//  Version: 1.0.0 (Immortal Codex Compliant - Omega Build)
//  Purpose: Detects the "Analog Hole" (Recording a screen with a camera).
//  Forensics: Traps Spatial Moiré and Temporal Flicker Aliasing.
//  Target: Zero-Dependency. Pure Math. 1D Signal Processing.
// =================================================================

use crate::math::constants::EPSILON;

pub struct AnalogRecapture;

impl AnalogRecapture {
    // =================================================================
    //  1. TEMPORAL FLICKER ALIASING (THE REFRESH-RATE TRAP)
    // =================================================================

    /// Temporal Aliasing Verification.
    /// A digital monitor emits light in discrete pulses (Refresh Rate, e.g., 60Hz/120Hz).
    /// A camera records in discrete shutters (e.g., 24fps/30fps).
    /// The mathematical clash between these frequencies creates a low-frequency 
    /// "Beat" or temporal flicker (a continuous pulsing of mean luminance) that 
    /// does not exist in natural, continuous sunlight or physical scenes.
    ///
    /// - `frame_luminance`: Array of average brightness per frame over time.
    /// - `fps`: The camera's framerate.
    pub fn verify_temporal_flicker(frame_luminance: &[f64], fps: f64) -> f64 {
        let n = frame_luminance.len();
        if n < (fps * 2.0) as usize || fps < EPSILON { return 0.0; } // Need at least 2 seconds

        // 1. Isolate the Temporal Noise (Remove actual scene brightness changes)
        // We use a detrending moving average to remove humans moving or panning.
        let window = (fps / 2.0) as usize; 
        if window < 2 { return 0.0; }

        let mut flicker_signal = Vec::with_capacity(n - window);
        for i in (window / 2)..(n - window / 2) {
            let mut local_mean = 0.0;
            for j in 0..window {
                local_mean += frame_luminance[i + j - (window / 2)];
            }
            local_mean /= window as f64;
            flicker_signal.push(frame_luminance[i] - local_mean);
        }

        let m = flicker_signal.len();
        if m < 10 { return 0.0; }

        // 2. Zero-mean and calculate variance
        let mean = flicker_signal.iter().sum::<f64>() / m as f64;
        let mut variance = 0.0;
        for i in 0..m {
            flicker_signal[i] -= mean;
            variance += flicker_signal[i] * flicker_signal[i];
        }

        if variance < EPSILON { return 0.0; }

        // 3. Temporal Autocorrelation (Find the Beat Frequency)
        // We look for a highly periodic, rigid pulsing wave.
        let max_lag = (fps) as usize; // Check up to 1 second
        let mut max_corr = 0.0;

        // Skip the first few lags (which correlate due to adjacent frame similarity)
        for lag in 3..=max_lag {
            let mut sum_product = 0.0;
            for i in 0..(m - lag) {
                sum_product += flicker_signal[i] * flicker_signal[i + lag];
            }
            let corr = sum_product / variance;
            if corr > max_corr {
                max_corr = corr;
            }
        }

        // THE TRAP: The Artificial Pulse
        // Natural lighting (even AC bulbs) fluctuates at 100/120Hz, which usually 
        // integrates smoothly over a standard shutter. 
        // Screen re-capture creates a massive, unnatural low-frequency beat (corr > 0.4).
        
        let synthetic_flicker_threshold = 0.40;

        if max_corr > synthetic_flicker_threshold {
            let error = (max_corr - synthetic_flicker_threshold) / (1.0 - synthetic_flicker_threshold);
            return error.clamp(0.0, 1.0); // 100% Screen Re-Capture
        }

        0.0 // Naturally lit, continuous physical scene
    }

    // =================================================================
    //  2. SPATIAL MOIRÉ INTERFERENCE (THE SUB-PIXEL TRAP)
    // =================================================================

    /// Spatial Moiré Beat Frequency Verification.
    /// Capturing a display's sub-pixel grid with a camera's sensor grid 
    /// mathematically forces spatial aliasing (Moiré).
    ///
    /// - `spatial_slice`: A high-resolution 1D slice of raw pixel intensities.
    pub fn verify_spatial_moire(spatial_slice: &[f64]) -> f64 {
        let n = spatial_slice.len();
        if n < 500 { return 0.0; } // Need enough pixels to see the grid clash

        // 1. Second Derivative (Isolate the microscopic grid structure)
        let mut edges = Vec::with_capacity(n - 2);
        for i in 1..(n - 1) {
            let deriv2 = spatial_slice[i+1] - 2.0 * spatial_slice[i] + spatial_slice[i-1];
            edges.push(deriv2);
        }

        let m = edges.len();
        let mean = edges.iter().sum::<f64>() / m as f64;
        let mut variance = 0.0;
        for i in 0..m {
            edges[i] -= mean;
            variance += edges[i] * edges[i];
        }

        if variance < EPSILON { return 0.0; }

        // 2. Short-Lag Autocorrelation (Find the Sub-Pixel Grid)
        // Screens have a rigid sub-pixel pitch. We look for perfect repetition 
        // at micro-intervals (lag 2 to 20 pixels).
        let mut max_moire_corr = 0.0;
        
        for lag in 2..=20 {
            let mut sum_product = 0.0;
            for i in 0..(m - lag) {
                sum_product += edges[i] * edges[i + lag];
            }
            let corr = sum_product / variance;
            if corr > max_moire_corr {
                max_moire_corr = corr;
            }
        }

        // THE TRAP: The Grid Clash
        // Natural textures (skin, leaves) do not repeat perfectly every 3.1 pixels.
        // A physical monitor has an absolute, mathematically rigid emission grid.
        
        let moire_grid_threshold = 0.35; // Artificial high-frequency grid

        if max_moire_corr > moire_grid_threshold {
             let error = (max_moire_corr - moire_grid_threshold) / (1.0 - moire_grid_threshold);
             return error.clamp(0.0, 1.0); // 100% Screen Re-Capture
        }

        0.0 // Physically native digital capture
    }
}