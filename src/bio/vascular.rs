// =================================================================
//  DACS GENESIS: BIOLOGY MODULE 2 - VASCULAR (CIRCULATORY SYSTEM)
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates Hemoglobin Light Absorption and rPPG.
//  Forensics: Detects dead AI avatars and synthetic temporal skin noise.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;
use crate::math::signal::Signal;

pub struct Vascular;

impl Vascular {
   // =================================================================
    //  1. REMOTE PHOTOPLETHYSMOGRAPHY (THE PULSE TEST)
    // =================================================================

    /// rPPG Pulse Extraction & Signal-to-Noise Ratio.
    /// FINAL OMEGA BUILD: Melanin Immunity + Grid Hum Immunity.
    /// 1. Adaptive Chromatic Weighting (Red/Green) for Dark Skin.
    /// 2. AC/DC Normalization & Detrending for Motion.
    /// 3. Biquad Notch Filtering for 50Hz/60Hz Mains Hum.
    ///
    /// - `green_channel_means`: Average Green pixel value per frame.
    /// - `red_channel_means`: Average Red pixel value per frame.
    /// - `sample_rate`: Video framerate.
    /// Returns: (Peak Frequency in Hz, Composite SNR)
    pub fn extract_pulse_frequency_and_snr(
        green_channel_means: &[f64],
        red_channel_means: &[f64],
        sample_rate: f64,
    ) -> (f64, f64) {
        let n = green_channel_means.len();
        if n < 128 || n != red_channel_means.len() || sample_rate < EPSILON { 
            return (0.0, 0.0); 
        }

        // 1. Calculate Skin Tone Index (STI) from DC Levels
        let dc_green = green_channel_means.iter().sum::<f64>() / n as f64;
        let dc_red = red_channel_means.iter().sum::<f64>() / n as f64;

        // STI approaches 1.0 for light skin (Green reflected), 
        // approaches 0.0 for dark skin (Green absorbed, Red reflected).
        let sti = (dc_green / (dc_red + EPSILON)).clamp(0.0, 1.0);

        // 2. Adaptive Weighting (Gauss-Markov Estimator)
        // High Melanin -> Trust Red. Low Melanin -> Trust Green.
        let w_green = sti; 
        let w_red = 1.0 - sti;

        // 3. Normalize (AC/DC) and Detrend both channels
        let ac_green = Self::normalize_and_detrend(green_channel_means);
        let ac_red = Self::normalize_and_detrend(red_channel_means);

        // 4. Create Composite Signal
        let mut composite_signal = Vec::with_capacity(n);
        for i in 0..n {
            // Weighted combination of normalized pulses
            let val = w_green * ac_green[i] + w_red * ac_red[i];
            composite_signal.push(val);
        }

        // 5. OMEGA PATCH: Apply Notch Filter to Composite Signal
        // Remove aliases of 50Hz (Europe/Asia) and 60Hz (Americas)
        // We filter both because we don't know the geographic location.
        let mut filtered_signal = composite_signal;
        
        // Filter 50Hz and its alias
        filtered_signal = Self::apply_notch_filter(&filtered_signal, sample_rate, 50.0);
        // Filter 60Hz and its alias
        filtered_signal = Self::apply_notch_filter(&filtered_signal, sample_rate, 60.0);

        // 6. FFT Analysis on Filtered Signal
        let power_spectrum = Signal::power_spectrum(&filtered_signal);
        let nyquist = sample_rate / 2.0;
        let freq_resolution = nyquist / (power_spectrum.len() as f64);

        // Isolate Biological Band (0.66Hz - 3.33Hz)
        let min_hz = 0.66;
        let max_hz = 3.33;
        let mut peak_energy = 0.0;
        let mut peak_hz = 0.0;
        let mut total_band_energy = 0.0;

        for i in 1..power_spectrum.len() {
            let current_hz = (i as f64) * freq_resolution;
            // Ignore motion artifacts < 0.5Hz
            if current_hz < 0.5 { continue; }

            if current_hz >= min_hz && current_hz <= max_hz {
                let energy = power_spectrum[i];
                total_band_energy += energy;
                if energy > peak_energy {
                    peak_energy = energy;
                    peak_hz = current_hz;
                }
            }
        }

        if total_band_energy < EPSILON { return (0.0, 0.0); }

        // 7. Calculate SNR
        let noise_energy = total_band_energy - peak_energy;
        let snr = if noise_energy > EPSILON { peak_energy / noise_energy } else { 100.0 };

        (peak_hz, snr)
    }

    /// Helper: Removes the DC offset (Lighting) and Linear Trend (Motion).
    /// Returns the pure AC blood-volume pulse signal centered at 0.0.
    fn normalize_and_detrend(raw_signal: &[f64]) -> Vec<f64> {
        let n = raw_signal.len();
        if n == 0 { return Vec::new(); }

        let mut processed = Vec::with_capacity(n);
        let mut sum = 0.0;

        // Calculate DC Mean (Average Brightness)
        for &val in raw_signal.iter() { sum += val; }
        let dc_mean = sum / (n as f64);

        if dc_mean < EPSILON { return vec![0.0; n]; }

        // AC/DC Normalization: (Value / Mean) - 1.0
        for &val in raw_signal.iter() {
            processed.push((val / dc_mean) - 1.0);
        }

        // Simple Linear Detrending (y = mx + b removal)
        let x_mean = (n as f64 - 1.0) / 2.0;
        let mut num = 0.0;
        let mut den = 0.0;
        
        for i in 0..n {
            let x_diff = (i as f64) - x_mean;
            let y_diff = processed[i]; 
            num += x_diff * y_diff;
            den += x_diff * x_diff;
        }
        
        let slope = if den.abs() > EPSILON { num / den } else { 0.0 };

        for i in 0..n {
            let trend = slope * ((i as f64) - x_mean);
            processed[i] -= trend;
        }

        processed
    }

    /// Helper: IIR Biquad Notch Filter.
    /// Removes a specific frequency `f_notch` (and its alias) from the signal.
    fn apply_notch_filter(signal: &[f64], sample_rate: f64, f_notch_target: f64) -> Vec<f64> {
        // Calculate the actual aliased frequency in the sampled domain
        // Aliased Freq = |f_target - k * fs|
        // We find the lowest alias that falls within the Nyquist range (0 to fs/2)
        let mut f_alias = f_notch_target % sample_rate;
        if f_alias > sample_rate / 2.0 {
            f_alias = sample_rate - f_alias;
        }

        // If the alias is outside the cardiac band (0.66 - 3.33Hz), we don't need to filter it.
        // Filtering outside valid data just wastes cycles.
        if f_alias < 0.5 || f_alias > 4.0 {
            return signal.to_vec();
        }

        // Biquad Coefficients calculation (Standard Audio EQ Cookbook)
        let omega = 2.0 * std::f64::consts::PI * f_alias / sample_rate;
        let sn = omega.sin();
        let cs = omega.cos();
        let alpha = sn / (2.0 * 10.0); // Q factor = 10 (Narrow notch)

        let b0 = 1.0;
        let b1 = -2.0 * cs;
        let b2 = 1.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cs;
        let a2 = 1.0 - alpha;

        // Normalized coefficients
        let nb0 = b0 / a0;
        let nb1 = b1 / a0;
        let nb2 = b2 / a0;
        let na1 = a1 / a0;
        let na2 = a2 / a0;

        let mut output = Vec::with_capacity(signal.len());
        let mut x1 = 0.0; let mut x2 = 0.0;
        let mut y1 = 0.0; let mut y2 = 0.0;

        for &x0 in signal.iter() {
            let y0 = nb0*x0 + nb1*x1 + nb2*x2 - na1*y1 - na2*y2;
            output.push(y0);
            x2 = x1; x1 = x0;
            y2 = y1; y1 = y0;
        }

        output
    }

    // =================================================================
    //  2. SYSTEMIC VASCULAR COHERENCE (THE SPATIAL PUMP TEST)
    // =================================================================

    /// Spatial Cardiovascular Coherence Verification.
    /// The heart is a systemic pump. Blood reaches the forehead and the cheeks simultaneously.
    /// Deepfake Usage: If an adversary tries to fake a pulse by adding a global visual flicker, 
    /// or if the AI generates uncorrelated temporal noise, the local facial regions will mathematically desync.
    pub fn verify_cardiovascular_coherence(
        freq_forehead: f64,
        freq_cheek_l: f64,
        freq_cheek_r: f64,
        observed_snr: f64
    ) -> f64 {
        // Minimum SNR threshold: If the SNR is too low, the extracted frequencies are just
        // random noise spikes, proving the organism has no actual pulse.
        let biological_snr_threshold = 3.5; 
        if observed_snr < biological_snr_threshold {
            return 1.0; // 100% Synthetic (No biological pulse detected)
        }

        let mean_freq = (freq_forehead + freq_cheek_l + freq_cheek_r) / 3.0;
        if mean_freq < EPSILON { return 1.0; }

        // Calculate spatial frequency variance across the face
        let variance = ((freq_forehead - mean_freq).powi(2) +
                        (freq_cheek_l - mean_freq).powi(2) +
                        (freq_cheek_r - mean_freq).powi(2)) / 3.0;

        // A healthy systemic pulse does not vary by more than 0.05 Hz across different regions of the same face.
        let max_biological_variance = 0.05;

        if variance <= max_biological_variance {
            0.0 // True systemic cardiovascular pump confirmed
        } else {
            // Divergence calculation: The face has a pulse, but it's anatomically disconnected
            let error = (variance - max_biological_variance) / max_biological_variance;
            error.clamp(0.0, 1.0)
        }
    }

    // =================================================================
    //  3. HEMOGLOBIN CHROMINANCE (THE BLOOD VS. LIGHT TEST)
    // =================================================================

    /// Hemoglobin Absorption Chrominance Verification.
    /// Blood absorbs Green light (~530-550nm) significantly more than Red light (~650nm).
    /// A real pulse signal is dominant in the Green channel.
    /// Deepfake Usage: If the video brightness flickers (Global Illumination) or the AI 
    /// oscillates all pixels, the pulse amplitude will be identical across R, G, and B.
    ///
    /// - `ac_amplitude_green`: The AC pulse magnitude extracted from the Green channel.
    /// - `ac_amplitude_red`: The AC pulse magnitude extracted from the Red channel.
    /// - `ac_amplitude_blue`: The AC pulse magnitude extracted from the Blue channel.
    pub fn verify_hemoglobin_chrominance(
        ac_amplitude_green: f64,
        ac_amplitude_red: f64,
        ac_amplitude_blue: f64
    ) -> f64 {
        if ac_amplitude_green < EPSILON { return 1.0; } // No pulse detected in Green (Primary)

        // 1. Check for Global Illumination (Flickering Light)
        // If Green ~= Red ~= Blue, it is white light flickering, not blood.
        let gr_ratio = ac_amplitude_green / ac_amplitude_red.max(EPSILON);
        let gb_ratio = ac_amplitude_green / ac_amplitude_blue.max(EPSILON);

        // A real PPG signal usually has Green amplitude 2x-5x higher than Red.
        // If the ratio is near 1.0, it's just brightness change.
        if (gr_ratio - 1.0).abs() < 0.2 && (gb_ratio - 1.0).abs() < 0.2 {
            return 1.0; // 100% Synthetic / Lighting Artifact
        }

        // 2. Biological Chrominance Constraint
        // Green must be the dominant carrier of the AC signal.
        if ac_amplitude_green > ac_amplitude_red && ac_amplitude_green > ac_amplitude_blue {
            0.0 // Biologically valid hemoglobin absorption profile
        } else {
            // Divergence: The pulse is stronger in Red/Blue than Green (Physically impossible for blood)
            let max_non_green = ac_amplitude_red.max(ac_amplitude_blue);
            let error = (max_non_green - ac_amplitude_green) / max_non_green.max(EPSILON);
            error.clamp(0.0, 1.0)
        }
    }
}