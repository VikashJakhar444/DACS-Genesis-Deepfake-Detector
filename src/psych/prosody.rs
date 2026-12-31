// =================================================================
//  DACS GENESIS: PSYCHOLOGY MODULE 3 - EMOTIONAL PROSODY
// =================================================================
//  Version: 1.1.0 (Immortal Codex Compliant - Tonal/Broadcaster Patched)
//  Purpose: Simulates Cognitive Intent via Acoustic Feature Coupling.
//  Forensics: Detects AI Voice Clones and synthetic Text-To-Speech.
//  Target: Zero-Dependency. Pure Math. Windowed Statistical Analysis.
// =================================================================

use crate::math::constants::EPSILON;

pub struct Prosody;

impl Prosody {
    // =================================================================
    //  1. CAUSAL PHASE CONSISTENCY (THE BREATH-TO-PITCH TEST)
    // =================================================================

    /// Acoustic Intent & Phase Lag Verification.
    /// OMEGA PATCH 1: Flat Affect / Neurodivergence Immunity.
    /// Distinguishes between "Clinical Flat Affect" (Human) and "Latent Space" (AI).
    /// Even if emotional coupling is low, physical amplitude MUST lead pitch by 15-80ms
    /// because subglottal pressure builds before vocal fold oscillation.
    ///
    /// - `pitch_contour`: Array of fundamental frequency (F0) values.
    /// - `amplitude_envelope`: Array of RMS energy values.
    /// - `sample_rate`: Sampling rate of the acoustic features (e.g., 100 Hz).
    pub fn verify_intent_coupling(
        pitch_contour: &[f64],
        amplitude_envelope: &[f64],
        sample_rate: f64
    ) -> f64 {
        let n = pitch_contour.len();
        if n < 100 || n != amplitude_envelope.len() || sample_rate < EPSILON { return 0.0; } // Law 5

        // We only analyze regions where the person is actually speaking
        let mut valid_p = Vec::with_capacity(n);
        let mut valid_a = Vec::with_capacity(n);

        for i in 0..n {
            if pitch_contour[i] > 50.0 && amplitude_envelope[i] > EPSILON {
                valid_p.push(pitch_contour[i]);
                valid_a.push(amplitude_envelope[i]);
            }
        }

        let m = valid_p.len();
        if m < 50 { return 0.0; }

        // 1. Calculate Cross-Correlation to find Phase Lag
        // We test lags from -100ms (Pitch leads) to +100ms (Amplitude leads)
        let max_lag_frames = (0.100 * sample_rate) as isize; 
        if max_lag_frames < 2 { return 0.0; }

        let mut best_lag_frames = 0_isize;
        let mut max_corr = -1.0;

        for lag in -max_lag_frames..=max_lag_frames {
            let mut sum_p = 0.0; let mut sum_a = 0.0;
            let mut sum_pa = 0.0; let mut sum_p2 = 0.0; let mut sum_a2 = 0.0;
            let mut count = 0.0;

            for i in 0..m {
                let j = i as isize + lag;
                if j >= 0 && j < m as isize {
                    let p = valid_p[i];
                    let a = valid_a[j as usize];
                    sum_p += p; sum_a += a;
                    sum_pa += p * a; sum_p2 += p * p; sum_a2 += a * a;
                    count += 1.0;
                }
            }

            if count > 10.0 {
                let num = (count * sum_pa) - (sum_p * sum_a);
                let den = ((count * sum_p2 - sum_p * sum_p).max(0.0) * (count * sum_a2 - sum_a * sum_a).max(0.0)).sqrt();
                let corr = if den > EPSILON { num / den } else { 0.0 };

                if corr > max_corr {
                    max_corr = corr;
                    best_lag_frames = lag;
                }
            }
        }

        let time_lag_ms = (best_lag_frames as f64 / sample_rate) * 1000.0;

        // THE TRAP: Causal Biomechanics
        // A human (even with flat affect) has a lag of +15ms to +80ms (Amplitude leads Pitch).
        // AI Latent spaces generate them simultaneously (~0ms) or completely out of phase.

        if time_lag_ms < 10.0 || time_lag_ms > 90.0 {
            // Unphysical timing. The air pressure does not cause the pitch.
            let error = if time_lag_ms < 10.0 {
                (10.0 - time_lag_ms) / 10.0 
            } else {
                (time_lag_ms - 90.0) / 50.0
            };
            return error.clamp(0.0, 1.0); // 100% Synthetic (Causal Decoupling)
        }

        0.0 // Physically valid breath-to-phonation delay. Medical condition protected.
    }

    // =================================================================
    //  2. RHYTHMIC ENTROPY (THE COGNITIVE LOAD TEST)
    // =================================================================

    /// Speech Burst Variance (Metronomic Cadence Detection).
    /// OMEGA PATCH: Broadcaster/Teleprompter Immunity.
    /// Distinguishes between "Scripted Human" (low variance, but organic) 
    /// and "TTS Machine" (near-zero variance, mathematically quantized).
    pub fn verify_rhythmic_entropy(burst_durations: &[f64]) -> f64 {
        let n = burst_durations.len();
        if n < 5 { return 0.0; } 

        let count = n as f64;
        let mut sum = 0.0;
        for &dur in burst_durations { sum += dur; }
        let mean_burst = sum / count;

        if mean_burst < EPSILON { return 0.0; }

        let mut sum_sq_diff = 0.0;
        for &dur in burst_durations {
            sum_sq_diff += (dur - mean_burst).powi(2);
        }
        let std_dev = (sum_sq_diff / count).sqrt();
        let cv = std_dev / mean_burst;

        // 1. The Scripted Human (Broadcaster): CV ~ 0.10 to 0.25.
        // 2. The Absolute Metronome (AI TTS): CV < 0.05.
        let synthetic_cv_threshold = 0.05; 

        if cv < synthetic_cv_threshold {
             // Highly robotic. Check for mathematical quantization 
             // (Are the bursts *exactly* the same length?)
             let mut exact_matches = 0.0;
             for i in 1..n {
                 if (burst_durations[i] - burst_durations[i-1]).abs() < 0.01 { // 10ms tolerance
                     exact_matches += 1.0;
                 }
             }
             let quantization_ratio = exact_matches / (count - 1.0);
             
             // If variance is tiny AND durations are mathematically identical
             if quantization_ratio > 0.5 {
                 return 1.0; // 100% Synthetic
             }
             
             let error = (synthetic_cv_threshold - cv) / synthetic_cv_threshold;
             return error.clamp(0.0, 1.0);
        }

        0.0 
    }
}