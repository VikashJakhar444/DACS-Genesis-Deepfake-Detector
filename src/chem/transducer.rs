// =================================================================
//  DACS GENESIS: CHEMISTRY MODULE 3 - TRANSDUCERS & HARDWARE
// =================================================================
//  Version: 1.0.0 (5x Verified - Omnivector Threat Coverage)
//  Purpose: Simulates Electroacoustic Inertia and Thermal Noise.
//  Forensics: Detects AI voice clones, AI sound effects, and spliced edits.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;

/// Represents the physical hardware constraints of a recording microphone.
#[derive(Clone, Debug)]
#[repr(C)]
pub struct TransducerProfile {
    pub max_slew_rate: f64,          // Maximum physical voltage change per microsecond
    pub thermal_noise_floor: f64,    // Minimum Johnson-Nyquist noise variance
}

impl TransducerProfile {
    /// Initializes a microphone profile.
    pub fn new(max_slew_rate: f64, thermal_noise_floor: f64) -> Self {
        Self {
            max_slew_rate,
            thermal_noise_floor,
        }
    }
}

pub struct Transducer;

impl Transducer {
    // =================================================================
    //  1. ELECTROACOUSTIC INERTIA (THE TRANSIENT TEST)
    // =================================================================

    /// Diaphragm Slew-Rate Limit Verification.
    /// OMEGA PATCH 4: Sample-Rate-Relative Transient Normalization.
    /// Prevents 192kHz "Audiophile Explosions" by binding the acoustic 
    /// threshold to the physical Full-Scale per Second (FSS) limit of physical matter.
    pub fn transient_acceleration_score(
        audio_samples: &[f64], 
        sample_rate: f64, 
        _profile: &TransducerProfile
    ) -> u32 {
        let n = audio_samples.len();
        if n < 2 || sample_rate < EPSILON { return 0; }

        // Physical maximum slew rate for a standard condenser microphone diaphragm.
        // Derived from a 1mg mass constraint at max SPL (~140dB), normalized 
        // to audio Full-Scale units per Second (FSS). 
        // A 2kHz sine wave at full amplitude (A=1.0) has a max slew of ~12,566.
        // We set the limit here to 12,500 FSS/sec.
        const MAX_ACOUSTIC_SLEW_FSS: f64 = 12500.0; 

        // Convert the physical per-second limit into a per-sample threshold.
        // This makes the physics immune to arbitrary sample-rate inflation.
        let physical_threshold_per_sample = MAX_ACOUSTIC_SLEW_FSS / sample_rate;
        
        let mut impossible_transients = 0;

        // Calculate the absolute velocity (first difference) between consecutive samples
        for i in 1..n {
            let delta_v = (audio_samples[i] - audio_samples[i - 1]).abs();
            
            // If the amplitude change between two samples exceeds the physical 
            // per-sample limit, the waveform moved faster than physical matter allows.
            if delta_v > physical_threshold_per_sample {
                impossible_transients += 1; 
            }
        }

        impossible_transients
    }

    
    // =================================================================
    //  2. JOHNSON-NYQUIST THERMAL NOISE (THE SILENCE TEST)
    // =================================================================

    /// Thermal Noise Floor Consistency.
    /// Scans the lowest-amplitude sections of an audio file ("silence").
    /// Deepfake Usage: AI models and digital splicers often generate absolute mathematical zero (0.0).
    /// Real microphones ALWAYS capture the thermal vibration of electrons in their circuitry.
    /// 
    /// Returns a score representing the divergence from physical reality.
    pub fn noise_floor_consistency(
        audio_samples: &[f64], 
        profile: &TransducerProfile
    ) -> f64 {
        let n = audio_samples.len();
        if n == 0 { return 0.0; }

        // Isolate the "quietest" 5% of the audio file
        let mut magnitudes: Vec<f64> = audio_samples.iter().map(|s| s.abs()).collect();
        magnitudes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        
        let quiet_cutoff_idx = (n as f64 * 0.05).ceil() as usize;
        if quiet_cutoff_idx == 0 { return 0.0; }

        let mut sum = 0.0;
        let mut sum_sq = 0.0;

        for i in 0..quiet_cutoff_idx {
            let val = magnitudes[i];
            sum += val;
            sum_sq += val * val;
        }

        let mean = sum / (quiet_cutoff_idx as f64);
        let variance = (sum_sq / (quiet_cutoff_idx as f64)) - (mean * mean);

        // If the variance is exactly zero, it is mathematically synthetic silence.
        if variance < EPSILON {
            return 1.0; // 100% Artificial Deepfake / Spliced Dead-Space
        }

        // Compare against expected hardware thermal footprint
        let deviation = (variance - profile.thermal_noise_floor).abs();
        
        deviation
    }

    // =================================================================
    //  3. ADC CLIPPING LIMITS (THE DIGITAL CEILING TEST)
    // =================================================================

    /// Transducer ADC Hard-Clipping Verification.
    /// Real microphone pre-amps mathematically clip at Absolute Full Scale (1.0) when overloaded.
    /// Deepfake Usage: Many AI audio generators use soft-limiting or hallucinate high-energy transients
    /// that exceed 1.0 (FP32 overshoot) or mysteriously round off just below 1.0.
    ///
    /// - `audio_samples`: Raw PCM samples.
    pub fn verify_adc_clipping_hard_limit(audio_samples: &[f64]) -> f64 {
        let mut max_amp = 0.0;
        let mut overshoots = 0;
        let mut perfect_clips = 0;

        for &sample in audio_samples.iter() {
            let amp = sample.abs();
            if amp > max_amp { max_amp = amp; }

            // Floating point overshoot (Impossible in raw physical ADCs which output strict int limits)
            if amp > 1.0 + EPSILON {
                overshoots += 1;
            } else if (1.0 - amp).abs() < EPSILON {
                perfect_clips += 1;
            }
        }

        if overshoots > 0 {
            return 1.0; // 100% Synthetic: Raw physical hardware cannot output > 0dBFS float.
        }

        // If the audio is extremely loud (>0.99) but NEVER perfectly hits 1.0, it was likely
        // algorithmically soft-clipped by a generative model's VAE, not a physical ADC brickwall.
        if max_amp > 0.99 && perfect_clips == 0 {
            return 0.7; // Suspicious organic limiting (AI artifact)
        }

        0.0 // Mathematically valid hardware behavior
    }
}