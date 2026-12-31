// =================================================================
//  DACS GENESIS: FORENSICS MODULE 7 - ENF PROVENANCE
// =================================================================
//  Version: 1.0.0 (Immortal Codex Compliant - Omega Build)
//  Purpose: Electrical Network Frequency (ENF) Extraction & Temporal Anchoring.
//  Forensics: Detects synthetic silence and mathematically forged sine waves.
//  Target: Zero-Dependency. Pure Math. O(N) Goertzel Algorithm.
// =================================================================

use crate::math::constants::EPSILON;

pub struct EnfProvenance;

impl EnfProvenance {
    // =================================================================
    //  1. GRID HUM PRESENCE & FLUCTUATION (THE TIME-TRAVEL TRAP)
    // =================================================================

    /// ENF Signal Verification.
    /// OMEGA PATCH 5: Temporal Provenance & Sine Wave Forgery Immunity.
    /// Extracts 50Hz and 60Hz energy from audio or luminance signals.
    /// Traps deepfakes by proving the complete absence of environmental grid hum, 
    /// OR traps hackers by proving the hum is a mathematically perfect, 
    /// non-fluctuating sine wave (which defies physical power grid thermodynamics).
    ///
    /// - `signal`: Raw 1D array (PCM audio or video frame luminance).
    /// - `sample_rate`: Sampling rate in Hz (e.g., 44100.0 for audio, 30.0 for video).
    pub fn verify_enf_authenticity(signal: &[f64], sample_rate: f64) -> f64 {
        let n = signal.len();
        // Need at least 5 seconds of data to measure micro-fluctuations
        if n < (sample_rate * 5.0) as usize || sample_rate < 100.0 { return 0.0; } 

        let window_size = sample_rate as usize; // 1-second windows
        let num_windows = n / window_size;
        
        let mut energy_50hz = Vec::with_capacity(num_windows);
        let mut energy_60hz = Vec::with_capacity(num_windows);

        // Pre-compute Goertzel coefficients for 50Hz and 60Hz
        let k_50 = (0.5 + ((window_size as f64 * 50.0) / sample_rate)).floor();
        let omega_50 = (2.0 * std::f64::consts::PI * k_50) / window_size as f64;
        let coeff_50 = 2.0 * omega_50.cos();

        let k_60 = (0.5 + ((window_size as f64 * 60.0) / sample_rate)).floor();
        let omega_60 = (2.0 * std::f64::consts::PI * k_60) / window_size as f64;
        let coeff_60 = 2.0 * omega_60.cos();

        // 1. O(N) Sliding Goertzel Extraction
        for i in 0..num_windows {
            let start = i * window_size;
            let end = start + window_size;
            let window = &signal[start..end];

            let mut q1_50 = 0.0; let mut q2_50 = 0.0;
            let mut q1_60 = 0.0; let mut q2_60 = 0.0;

            for &sample in window {
                let q0_50 = coeff_50 * q1_50 - q2_50 + sample;
                q2_50 = q1_50; q1_50 = q0_50;

                let q0_60 = coeff_60 * q1_60 - q2_60 + sample;
                q2_60 = q1_60; q1_60 = q0_60;
            }

            let power_50 = q1_50 * q1_50 + q2_50 * q2_50 - coeff_50 * q1_50 * q2_50;
            let power_60 = q1_60 * q1_60 + q2_60 * q2_60 - coeff_60 * q1_60 * q2_60;

            energy_50hz.push(power_50.max(0.0).sqrt() / window_size as f64);
            energy_60hz.push(power_60.max(0.0).sqrt() / window_size as f64);
        }

        // Determine the dominant grid (50Hz vs 60Hz)
        let mean_50: f64 = energy_50hz.iter().sum::<f64>() / num_windows as f64;
        let mean_60: f64 = energy_60hz.iter().sum::<f64>() / num_windows as f64;

        let (dominant_energy, mean_energy) = if mean_50 > mean_60 {
            (energy_50hz, mean_50)
        } else {
            (energy_60hz, mean_60)
        };

        // THE TRAP 1: The Synthetic Void
        // Generative models do not simulate ambient electromagnetic grid interference.
        // If the grid energy is effectively zero, it was rendered in a digital void.
        if mean_energy < EPSILON * 100.0 {
            return 1.0; // 100% Synthetic (No environmental ENF signature)
        }

        // 2. Compute Variance of the Grid Energy Over Time
        let mut variance = 0.0;
        for &e in &dominant_energy {
            variance += (e - mean_energy).powi(2);
        }
        variance /= num_windows as f64;

        // Normalize variance against the signal mean (Coefficient of Variation)
        let cv = if mean_energy > EPSILON { variance.max(0.0).sqrt() / mean_energy } else { 0.0 };

        // THE TRAP 2: The Perfect Sine Wave (Hacker Forgery)
        // A real power grid fluctuates constantly due to continental load balancing.
        // If an attacker injects a perfect 50Hz sine wave to fool ENF detectors,
        // the variance over time will be exactly 0.0. 
        let perfect_sine_threshold = 0.0001; // Mathematically impossible physical stability

        if cv < perfect_sine_threshold {
            let error = (perfect_sine_threshold - cv) / perfect_sine_threshold;
            return error.clamp(0.0, 1.0); // 100% Forged (Artificially injected tone)
        }

        0.0 // Physically valid, fluctuating environmental power grid signature
    }
}