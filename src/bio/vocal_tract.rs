// =================================================================
//  DACS GENESIS: BIOLOGY MODULE 5 - VOCAL TRACT (RESPIRATION)
// =================================================================
//  Version: 1.1.0 (Final Immortal Seal)
//  Purpose: Simulates Acoustic Tube Resonance, Lung Capacity, and Glottal Physics.
//  Forensics: Detects AI Voice Clones, "Infinite Lung", and "Pitch Perfect" Jitter.
//  Target: Zero-Dependency. Survivable. (Internal DSP included).
// =================================================================

use crate::math::constants::EPSILON;
use crate::math::signal::Signal;

pub struct VocalTract;

impl VocalTract {
    // =================================================================
    //  1. ANATOMICAL TUBE LENGTH (THE FORMANT STABILITY TEST)
    // =================================================================

    /// Vocal Tract Length (VTL) Stability Verification.
    pub fn verify_vocal_tract_stability(
        audio_samples: &[f64],
        sample_rate: f64
    ) -> f64 {
        let n = audio_samples.len();
        if n < 1024 || sample_rate < EPSILON { return 0.0; }

        // 1. Spectrum of the Spectrum (Cepstrum)
        let spectrum = Signal::power_spectrum(audio_samples);
        let mut log_spectrum = Vec::with_capacity(spectrum.len());
        for &val in spectrum.iter() {
            log_spectrum.push((val + EPSILON).ln());
        }
        let cepstrum = Signal::power_spectrum(&log_spectrum);
        
        let start_bin = 10; 
        let end_bin = cepstrum.len() / 4; 
        let mut max_energy = 0.0;

        for i in start_bin..end_bin {
            if cepstrum[i] > max_energy {
                max_energy = cepstrum[i];
            }
        }
        if max_energy < EPSILON { return 0.0; }

        // Harmonicity check: AI voices are often "too clean" (Super-Resonant).
        let harmonicity = max_energy / (cepstrum.iter().sum::<f64>() + EPSILON);
        if harmonicity > 0.9 {
            return 1.0; // 100% Synthetic
        }
        0.0 
    }

    // =================================================================
    //  2. RESPIRATORY CADENCE (THE INFINITE LUNG VS. DEPLETION TEST)
    // =================================================================

    /// Respiratory Capacity & Lung Depletion Verification.
    /// OMEGA PATCH 4: Elite Vocalist Protection.
    /// Distinguishes between:
    /// 1. "Infinite Lung" (AI) -> Duration > 30s AND Amplitude Decay Rate ≈ 0.0 (Flat).
    /// 2. "Normal Human" -> Duration < 30s.
    /// 3. "Elite Vocalist" (Opera) -> Duration > 30s BUT Amplitude Decay Rate > 0.0 (Physics of emptying lungs).
    ///
    /// - `audio_amplitude_envelope`: Array of RMS amplitude values over time.
    /// - `sample_rate`: Sample rate of the envelope signal.
    pub fn verify_respiratory_capacity(
        audio_amplitude_envelope: &[f64],
        sample_rate: f64
    ) -> f64 {
        let n = audio_amplitude_envelope.len();
        if n == 0 || sample_rate < EPSILON { return 0.0; }

        let dt = 1.0 / sample_rate;
        let mut current_phonation_time = 0.0;
        let mut max_phonation_time = 0.0;
        
        // Track the start and end indices of the longest phonation segment
        let mut current_start_idx = 0;
        let mut best_start_idx = 0;
        let mut best_end_idx = 0;

        let silence_threshold = 0.01; 

        for i in 0..n {
            if audio_amplitude_envelope[i] > silence_threshold {
                if current_phonation_time == 0.0 {
                    current_start_idx = i;
                }
                current_phonation_time += dt;
            } else {
                if current_phonation_time > max_phonation_time {
                    max_phonation_time = current_phonation_time;
                    best_start_idx = current_start_idx;
                    best_end_idx = i;
                }
                current_phonation_time = 0.0;
            }
        }
        // Check final segment
        if current_phonation_time > max_phonation_time {
            max_phonation_time = current_phonation_time;
            best_start_idx = current_start_idx;
            best_end_idx = n;
        }

        // BIOLOGICAL CHECK 1: The Normal Human (Short Breath)
        if max_phonation_time <= 30.0 {
            return 0.0; // Standard lung capacity (Safe)
        }

        // BIOLOGICAL CHECK 2: The Elite Vocalist (Depletion Curve Analysis)
        // If duration > 30s, we MUST see amplitude decay (Running out of air).
        // AI maintains perfect/flat amplitude. Humans decay exponentially.
        // Model: Amp(t) = A0 * e^(-lambda * t)
        
        let segment = &audio_amplitude_envelope[best_start_idx..best_end_idx];
        let seg_len = segment.len();
        if seg_len < 10 { return 1.0; } // Should not happen given >30s duration

        // Fit Lambda (Decay Rate) using simple Log-Linear Regression
        // ln(Amp) = ln(A0) - lambda * t
        let mut sum_t = 0.0;
        let mut sum_log_a = 0.0;
        let mut sum_t_log_a = 0.0;
        let mut sum_tt = 0.0;

        for i in 0..seg_len {
            let t = i as f64 * dt;
            let val = segment[i].max(EPSILON); // Protect against log(0)
            let log_a = val.ln();

            sum_t += t;
            sum_log_a += log_a;
            sum_t_log_a += t * log_a;
            sum_tt += t * t;
        }

        let count = seg_len as f64;
        let denom = count * sum_tt - sum_t * sum_t;
        let slope = if denom.abs() > EPSILON { (count * sum_t_log_a - sum_t * sum_log_a) / denom } else { 0.0 };
        let lambda = -slope;

        // PHYSICS TRAP:
        // A real lung emptying creates a positive Lambda (Decay).
        // An AI "Infinite Lung" creates a Lambda near 0.0 (Flat) or negative (Rising).
        
        let min_biological_decay = 0.005; // Extremely slow decay (Opera Singer control)

        if lambda < min_biological_decay {
            // "The Infinite Lung" -> Duration > 30s AND No Decay.
            return 1.0; // 100% Synthetic
        }

        // "The Elite Vocalist" -> Duration > 30s BUT Decays appropriately.
        0.0 
    }

    // =================================================================
    //  3. GLOTTAL PERTURBATION (THE JITTER/SHIMMER TEST)
    // =================================================================

    /// Vocal Fold Cycle-to-Cycle Instability (Jitter).
    /// NOW SELF-CONTAINED: Performs internal Autocorrelation to extract pitch periods.
    /// Deepfake Usage: AI creates 0.0% Jitter (Perfect Oscillator).
    ///
    /// - `audio_samples`: Raw PCM audio.
    /// - `sample_rate`: Sampling rate.
    pub fn verify_glottal_perturbation(
        audio_samples: &[f64],
        sample_rate: f64
    ) -> f64 {
        let n = audio_samples.len();
        if n < 1024 || sample_rate < EPSILON { return 0.0; }

        // 1. Internal Pitch Extraction (Autocorrelation)
        let pitch_periods = Self::extract_pitch_periods(audio_samples, sample_rate);
        
        let num_periods = pitch_periods.len();
        if num_periods < 10 { return 0.0; } // Not enough cycles to measure jitter

        let mut sum_period_diff = 0.0;
        let mut sum_periods = 0.0;

        for i in 1..num_periods {
            let diff = (pitch_periods[i] - pitch_periods[i - 1]).abs();
            sum_period_diff += diff;
            sum_periods += pitch_periods[i];
        }

        let mean_period = sum_periods / (num_periods as f64);
        if mean_period < EPSILON { return 0.0; }

        // "Jitter Factor" (Jita)
        let jitter_percent = (sum_period_diff / (num_periods - 1) as f64) / mean_period * 100.0;

        // Trap 1: The Perfect Oscillator (AI) < 0.05%
        if jitter_percent < 0.05 {
            return 1.0; 
        }
        
        // Trap 2: The Glitchy GAN > 5.0%
        let biological_max = 5.0;
        if jitter_percent > biological_max {
             let error = (jitter_percent - biological_max) / biological_max;
             return error.clamp(0.0, 1.0);
        }

        0.0 
    }

    /// Helper: Internal Autocorrelation Pitch Tracker.
    /// Returns vector of pitch periods (in seconds).
    fn extract_pitch_periods(audio: &[f64], sample_rate: f64) -> Vec<f64> {
        let stride = (sample_rate / 2000.0).max(1.0) as usize;
        let downsampled: Vec<f64> = audio.iter().step_by(stride).cloned().collect();
        let ds_rate = sample_rate / stride as f64;
        
        let n = downsampled.len();
        let max_lag = (ds_rate / 50.0) as usize; 
        let min_lag = (ds_rate / 400.0) as usize; 
        
        let mut periods = Vec::new();
        let mut i = 0;
        
        while i + max_lag + min_lag < n {
            let mut best_lag = 0;
            let mut max_corr = 0.0;
            
            // OPTIMIZATION: Check lags with a small step first to find candidate regions
            for lag in (min_lag..max_lag).step_by(2) {
                let mut corr = 0.0;
                let mut norm = 0.0;
                // Smaller window for candidate search
                for j in (0..min_lag).step_by(2) { 
                     corr += downsampled[i + j] * downsampled[i + j + lag];
                     norm += downsampled[i + j].powi(2) + downsampled[i + j + lag].powi(2);
                }
                let ncc = if norm > EPSILON { (2.0 * corr) / norm } else { 0.0 };
                
                if ncc > max_corr {
                    max_corr = ncc;
                    best_lag = lag;
                }
            }
            
            if max_corr > 0.8 && best_lag > 0 {
                periods.push(best_lag as f64 / ds_rate);
                i += best_lag; 
            } else {
                i += max_lag / 2; // Jump larger if no pitch found
            }
            
            // Limit number of periods to prevent extreme processing time
            if periods.len() > 100 { break; }
        }
        periods
    }
}