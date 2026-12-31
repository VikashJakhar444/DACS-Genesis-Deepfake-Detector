// =================================================================
//  DACS GENESIS: CHEMISTRY MODULE 4 - SUBSTRATES & INK
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates CMYK Halftoning and Cellulose Fiber Topology.
//  Forensics: Detects digital text injection and AI-hallucinated documents.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;
use crate::math::signal::Signal;

/// Represents the physical properties of printed media and scanning hardware.
#[derive(Clone, Debug)]
#[repr(C)]
pub struct PrintProfile {
    pub expected_dpi: f64,              // Dots Per Inch of the physical print/scan
    pub cellulose_variance_min: f64,    // Minimum topological noise of physical paper
    pub cellulose_variance_max: f64,    // Maximum topological noise before it's artificial
}

impl PrintProfile {
    pub fn new(expected_dpi: f64, cellulose_variance_min: f64, cellulose_variance_max: f64) -> Self {
        Self {
            expected_dpi,
            cellulose_variance_min,
            cellulose_variance_max,
        }
    }
}

pub struct Substrate;

impl Substrate {
    // =================================================================
    //  1. CMYK HALFTONE FREQUENCY (THE ROSETTE TEST)
    // =================================================================

    /// Halftone Rosette Detection via Fast Fourier Transform.
    /// Scans a 1D spatial pixel array (luminance values across a scanline) for distinct 
    /// high-frequency periodic spikes indicative of physical ink dots.
    /// Deepfake Usage: Digitally injected text (e.g., manipulated bank statements) is anti-aliased
    /// and lacks the high-frequency ink dot signature. It will return 0 spikes.
    pub fn verify_halftone_rosette(
        pixel_luminance_array: &[f64], 
        profile: &PrintProfile
    ) -> u32 {
        let n = pixel_luminance_array.len();
        if n < 64 { return 0; } // Need sufficient spatial data for FFT

        // Convert spatial pixels to the Frequency Domain
        let power_spectrum = Signal::power_spectrum(pixel_luminance_array);
        let spectrum_len = power_spectrum.len();

        // Physically anchor the scan band: halftone dot frequency is proportional to DPI.
        // At standard 300 DPI, dots appear consistently in the upper 25% of the spectrum.
        // profile.expected_dpi lets us scale this dynamically for high-res scans.
        let dpi_scale = (profile.expected_dpi / 300.0).clamp(0.25, 4.0);
        let high_freq_fraction = (0.25 * dpi_scale).clamp(0.1, 0.75);
        let start_idx = ((spectrum_len as f64) * (1.0 - high_freq_fraction)) as usize;

        let mut physical_dot_spikes = 0u32;
        let mut baseline_energy = 0.0;

        // Calculate the baseline energy floor to find true structural spikes
        for &power in power_spectrum.iter() {
            baseline_energy += power;
        }
        let mean_energy = baseline_energy / (spectrum_len as f64);
        let spike_threshold = mean_energy * 5.0; // A halftone dot array creates massive periodic spikes

        for i in start_idx..spectrum_len {
            if power_spectrum[i] > spike_threshold {
                physical_dot_spikes += 1;
            }
        }

        // 0 = Pure digital injection (Fraud). > 0 = Physical ink dots detected.
        physical_dot_spikes
    }

    // =================================================================
    //  2. CELLULOSE FIBER TOPOLOGY (THE PAPER TEST)
    // =================================================================

    /// Cellulose Substrate Variance Verification.
    /// Analyzes the "empty white space" of a scanned document.
    /// Deepfake Usage: AI models generate mathematically flat backgrounds (0.0 variance), 
    /// or they inject uniform Gaussian noise. Physical paper has a specific structural variance.
    pub fn verify_cellulose_substrate(
        background_pixels: &[f64], 
        profile: &PrintProfile
    ) -> f64 {
        let n = background_pixels.len();
        if n == 0 { return 0.0; }

        let mut sum = 0.0;
        let mut sum_sq = 0.0;

        for &val in background_pixels.iter() {
            sum += val;
            sum_sq += val * val;
        }

        let mean = sum / (n as f64);
        let variance = (sum_sq / (n as f64)) - (mean * mean);

        // Absolute Zero Variance = Pure Digital Fill (100% Fake)
        if variance < EPSILON {
            return 1.0; // Maximum anomaly score
        }

        // Compare the observed variance against the physical limits of crushed wood fibers
        if variance >= profile.cellulose_variance_min && variance <= profile.cellulose_variance_max {
            0.0 // Physically valid paper
        } else {
            // Divergence calculation: How far off is the noise from physical paper?
            let target = (profile.cellulose_variance_min + profile.cellulose_variance_max) * 0.5;
            let error = (variance - target).abs() / target.max(EPSILON);
            error.clamp(0.0, 1.0)
        }
    }
}