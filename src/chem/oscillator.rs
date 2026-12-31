// =================================================================
//  DACS GENESIS: CHEMISTRY MODULE 5 - OSCILLATORS & TIME
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates Quartz Crystal Thermodynamics and Clock Drift.
//  Forensics: Detects spoofed logs, injected timestamps, and identity fraud.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;

/// Represents the thermodynamic and vibrational profile of a physical hardware clock.
#[derive(Clone, Debug)]
#[repr(C)]
pub struct OscillatorProfile {
    pub nominal_frequency_hz: f64,       // Standard motherboard quartz (e.g., 32768.0 Hz)
    pub thermal_drift_ppm_min: f64,      // Minimum Parts-Per-Million drift expected
    pub thermal_drift_ppm_max: f64,      // Maximum Parts-Per-Million drift expected
}

impl OscillatorProfile {
    pub fn new(nominal_frequency_hz: f64, thermal_drift_ppm_min: f64, thermal_drift_ppm_max: f64) -> Self {
        Self {
            nominal_frequency_hz,
            thermal_drift_ppm_min,
            thermal_drift_ppm_max,
        }
    }
}

pub struct Oscillator;

impl Oscillator {
    // =================================================================
    //  1. HARDWARE CLOCK DRIFT (ALLAN VARIANCE)
    // =================================================================

    /// Two-Sample Allan Variance for Oscillator Stability.
    /// OMEGA PATCH 2: Median Absolute Deviation (MAD) NTP Filter.
    /// Safely ignores legitimate Network Time Protocol step-adjustments 
    /// while still destroying zero-variance synthetic AI injections.
    pub fn verify_allan_variance(
        timestamps: &[f64], 
        profile: &OscillatorProfile
    ) -> f64 {
        let n = timestamps.len();
        if n < 4 { return 0.0; } 

        // 1. Compute sequential intervals (Δt)
        let mut intervals = Vec::with_capacity(n - 1);
        for i in 0..(n - 1) {
            intervals.push(timestamps[i + 1] - timestamps[i]);
        }

        // 2. Compute Median Absolute Deviation (MAD) to find the true baseline
        let mut sorted = intervals.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median = sorted[sorted.len() / 2];

        let mut devs: Vec<f64> = intervals.iter().map(|&x| (x - median).abs()).collect();
        devs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mad = devs[devs.len() / 2];

        // Convert MAD to standard deviation equivalent (1.4826 is a mathematical constant for Gaussian distributions)
        let sigma_robust = mad * 1.4826;
        let outlier_threshold = 6.0 * sigma_robust;

        // 3. Compute Allan Variance only on CLEAN, non-NTP-step intervals
        let mut sum_squared_differences = 0.0;
        let mut clean_count = 0.0;

        for i in 0..(intervals.len() - 1) {
            let diff_curr = (intervals[i] - median).abs();
            let diff_next = (intervals[i + 1] - median).abs();

            // If either interval exceeds 6-sigma, it is an NTP jump. Exclude it from the thermal curve.
            if diff_curr > outlier_threshold || diff_next > outlier_threshold {
                continue;
            }

            let difference = intervals[i + 1] - intervals[i];
            sum_squared_differences += difference * difference;
            clean_count += 1.0;
        }

        if clean_count < 1.0 { return 1.0; } // The entire log is anomalous noise

        let allan_variance = sum_squared_differences / (2.0 * clean_count);

        // 4. Zero Variance = Absolute Mathematical Forgery
        if allan_variance < EPSILON {
            return 1.0; 
        }

        let base_interval = median.max(EPSILON);
        let observed_ppm = (allan_variance.sqrt() / base_interval) * 1_000_000.0;

        if observed_ppm >= profile.thermal_drift_ppm_min && observed_ppm <= profile.thermal_drift_ppm_max {
            0.0 // Physically valid hardware clock
        } else {
            let target = (profile.thermal_drift_ppm_min + profile.thermal_drift_ppm_max) * 0.5;
            let error = (observed_ppm - target).abs() / target.max(EPSILON);
            error.clamp(0.0, 1.0)
        }
    }


    // =================================================================
    //  2. INJECTION DETECTOR (MAN-IN-THE-MIDDLE)
    // =================================================================

    /// Localized Synthetic Injection Check.
    /// Scans a valid log for a single perfectly synchronized event spliced into the thermal curve.
    /// Deepfake Usage: An attacker hacks a log and injects one line. The rest of the log has valid
    /// thermodynamic drift, but the injected line does not mathematically align with the thermal curve.
    pub fn detect_synthetic_injection(intervals: &[f64]) -> Option<usize> {
        let n = intervals.len();
        if n < 4 { return None; }

        for i in 1..(n - 1) {
            let diff_prev = (intervals[i] - intervals[i - 1]).abs();
            let diff_next = (intervals[i + 1] - intervals[i]).abs();

            // If a single interval is mathematically identical to its neighbor down to the float limit,
            // while the surrounding intervals drift, it is a synthetic splice.
            if diff_prev < EPSILON && diff_next > EPSILON * 10.0 {
                return Some(i); // Returns the exact index of the forged entry
            }
        }
        None
    }
}