// =================================================================
//  DACS GENESIS: CHEMISTRY MODULE 7 - PHOSPHORS & RE-CAPTURE
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates Sub-pixel Emission and Moiré Grid Interference.
//  Forensics: Detects the "Analog Hole" (Screen Re-capture attacks).
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;
use crate::math::signal::Signal;

pub struct Phosphor;

impl Phosphor {
    // =================================================================
    //  1. SPATIAL ALIASING FORENSICS (THE MOIRÉ TEST)
    // =================================================================

    /// Moiré Interference Peak Detection.
    /// OMEGA PATCH 3: Zonal FFT Comparison (Fabric vs. OLED Grid).
    /// Prevents false positives by distinguishing between depth-dependent physical textures 
    /// (e.g., a pinstripe shirt) and global depth-independent active emission grids (monitors).
    /// 
    /// Returns the Moiré Anomaly Ratio. 0.0 = Authentic (or localized fabric). > 0.0 = Screen Re-capture.
    pub fn detect_moire_interference(
        zone_top: &[f64], 
        zone_mid: &[f64], 
        zone_bot: &[f64]
    ) -> f64 {
        let (f_top, m_top) = Self::extract_peak_frequency(zone_top);
        let (f_mid, m_mid) = Self::extract_peak_frequency(zone_mid);
        let (f_bot, m_bot) = Self::extract_peak_frequency(zone_bot);

        // If any zone completely lacks high-frequency energy, the global grid is broken.
        // It cannot be a full-screen monitor re-capture.
        if m_top < EPSILON || m_mid < EPSILON || m_bot < EPSILON {
            return 0.0; 
        }

        // Calculate the variance of the dominant frequency index across all three zones
        let mean_f = (f_top + f_mid + f_bot) / 3.0;
        let variance_f = ((f_top - mean_f).powi(2) + 
                          (f_mid - mean_f).powi(2) + 
                          (f_bot - mean_f).powi(2)) / 3.0;

        // DISPLAY_FREQ_VARIANCE_THRESHOLD = 0.5
        // A physical monitor's sub-pixel pitch is geometrically fixed across the entire frame.
        // If the frequency variance is < 0.5 bins, it is a global grid (Screen).
        // If it is > 0.5 bins, the grid changes with depth (Physical fabric/texture).
        if variance_f < 0.5 {
            return (m_top + m_mid + m_bot) / 3.0; // Return the average Moiré anomaly ratio
        }

        0.0 // The grid is localized to a specific physical object (e.g., a Houndstooth shirt)
    }

    /// Helper: Extracts the highest energy frequency bin and its ratio from a 1D spatial array.
    fn extract_peak_frequency(pixels: &[f64]) -> (f64, f64) {
        let n = pixels.len();
        if n < 128 { return (0.0, 0.0); }

        let power_spectrum = Signal::power_spectrum(pixels);
        let nyquist_limit = power_spectrum.len();
        let high_freq_start = nyquist_limit / 3;

        let mut total_energy = 0.0;
        let mut peak_energy = 0.0;
        let mut peak_freq_idx = 0.0;

        for i in 1..nyquist_limit {
            let energy = power_spectrum[i];
            total_energy += energy;

            if i >= high_freq_start {
                if energy > peak_energy {
                    peak_energy = energy;
                    peak_freq_idx = i as f64;
                }
            }
        }

        let ratio = if total_energy > EPSILON { peak_energy / total_energy } else { 0.0 };
        (peak_freq_idx, ratio)
    }
}