// =================================================================
//  DACS GENESIS: MODULE 7 - SIGNAL PROCESSING (FREQUENCY DOMAIN)
// =================================================================
//  Version: 1.0.0
//  Purpose: Digital Forensics. Defends against Audio/Voice Clones.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use std::f64::consts::PI;
use std::ops::{Add, Mul, Sub};

// =================================================================
//  1. COMPLEX NUMBERS
// =================================================================

/// Represents a Complex Number (Real + Imaginary).
/// Required for Fourier Transforms and Frequency Analysis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    /// Calculates the Magnitude (Power) of the frequency.
    pub fn magnitude(&self) -> f64 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
    
    /// Creates a Complex number from polar coordinates (Euler's formula).
    pub fn from_polar(r: f64, theta: f64) -> Self {
        Self::new(r * theta.cos(), r * theta.sin())
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.re + other.re, self.im + other.im)
    }
}

impl Sub for Complex {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.re - other.re, self.im - other.im)
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self::new(
            self.re * other.re - self.im * other.im,
            self.re * other.im + self.im * other.re,
        )
    }
}

// =================================================================
//  2. FAST FOURIER TRANSFORM (FFT)
// =================================================================

pub struct Signal;

impl Signal {
    /// 1D Fast Fourier Transform (Cooley-Tukey Radix-2).
    /// Converts a Time-Domain signal (Audio) into a Frequency-Domain spectrum.
    /// Deepfake Usage: Exposes artificial high-frequency "hiss" and missing vocal harmonics in AI Voice Clones.
    /// Note: Input buffer length MUST be a power of 2.
    pub fn fft(input: &[Complex]) -> Vec<Complex> {
        let n = input.len();
        if n <= 1 { return input.to_vec(); }
        if !n.is_power_of_two() { return vec![]; }

        let mut data = vec![Complex::new(0.0, 0.0); n];
        
        // 1. Bit-reversal permutation
        let mut bits = 0;
        let mut temp_n = n;
        while temp_n > 1 { temp_n >>= 1; bits += 1; }
        
        for i in 0..n {
            let mut rev = 0;
            let mut temp_i = i;
            for _ in 0..bits {
                rev = (rev << 1) | (temp_i & 1);
                temp_i >>= 1;
            }
            data[rev] = input[i];
        }

        // 2. Iterative Cooley-Tukey
        let mut len = 2;
        while len <= n {
            let angle = -2.0 * PI / len as f64;
            let wlen = Complex::from_polar(1.0, angle);
            for i in (0..n).step_by(len) {
                let mut w = Complex::new(1.0, 0.0);
                for j in 0..len / 2 {
                    let u = data[i + j];
                    let v = data[i + j + len / 2] * w;
                    data[i + j] = u + v;
                    data[i + j + len / 2] = u - v;
                    w = w * wlen;
                }
            }
            len <<= 1;
        }
        data
    }

    /// Converts raw audio samples (f64) into a Power Spectrum.
    /// OMEGA PATCH 4.1: Applies Hann window BEFORE zero-padding to prevent spectral leakage.
    /// Compensates for padding energy with scale factor: 2.0 * (N_padded / N_original).
    pub fn power_spectrum(audio_samples: &[f64]) -> Vec<f64> {
        let n = audio_samples.len();
        if n == 0 { return vec![]; }

        // 1. Copy samples and apply window BEFORE padding to prevent infinite sidelobe bleed
        let mut windowed_samples = audio_samples.to_vec();
        Self::apply_hann_window(&mut windowed_samples);

        // 2. Find next power of 2 for FFT requirement
        let mut padded_len = 1;
        while padded_len < n {
            padded_len *= 2;
        }

        // 3. Convert to Complex and pad with zeros
        let mut complex_input = vec![Complex::new(0.0, 0.0); padded_len];
        for i in 0..n {
            complex_input[i] = Complex::new(windowed_samples[i], 0.0);
        }

        // 4. Run FFT
        let fft_result = Self::fft(&complex_input);

        // 5. Extract Magnitude (Power) and mathematically scale
        // Compensation: 2.0 (Hann coherent gain) * (N_padded / N_original)
        let scale_factor = 2.0 * (padded_len as f64 / n as f64);
        
        let mut power = Vec::with_capacity(padded_len / 2);
        for i in 0..(padded_len / 2) {
            power.push(fft_result[i].magnitude() * scale_factor);
        }
        power
    }

    /// 2D Fast Fourier Transform (Spatial Frequency).
    /// Converts a 2D Image Tensor into its 2D Frequency Spectrum Magnitude.
    /// Deepfake Usage: Exposes artificial "Checkerboard Artifacts" left by GAN
    /// transposed convolution layers. Real optical images have a smooth 1/f falloff.
    pub fn fft_2d(image: &crate::math::tensor::Tensor) -> Option<crate::math::tensor::Tensor> {
        let shape = image.shape();
        if shape.len() != 2 { return None; }
        
        let orig_h = shape[0];
        let orig_w = shape[1];
        if orig_h == 0 || orig_w == 0 { return None; }

        let h = orig_h.next_power_of_two();
        let w = orig_w.next_power_of_two();

        let mut row_pass = vec![Complex::new(0.0, 0.0); h * w];
        for i in 0..orig_h {
            let row_start = i * w;
            for j in 0..orig_w {
                if let Some(val) = image.get(&[i, j]) {
                    row_pass[row_start + j] = Complex::new(val, 0.0);
                }
            }
        }

        // 1. Row 1D FFTs
        for i in 0..h {
            let row_start = i * w;
            let mut row_data = vec![Complex::new(0.0, 0.0); w];
            for j in 0..w { row_data[j] = row_pass[row_start + j]; }
            let row_fft = Self::fft(&row_data);
            for j in 0..w { row_pass[row_start + j] = row_fft[j]; }
        }

        // 2. Col 1D FFTs
        let mut col_pass = vec![Complex::new(0.0, 0.0); h * w];
        for j in 0..w {
            let mut col_data = vec![Complex::new(0.0, 0.0); h];
            for i in 0..h { col_data[i] = row_pass[i * w + j]; }
            let col_fft = Self::fft(&col_data);
            for i in 0..h { col_pass[i * w + j] = col_fft[i]; }
        }

        // 3. Magnitude and Shift DC to center
        let mut magnitudes = vec![0.0; h * w];
        let half_h = h / 2;
        let half_w = w / 2;

        for i in 0..h {
            let shift_i = (i + half_h) % h;
            for j in 0..w {
                let shift_j = (j + half_w) % w;
                let mag = col_pass[i * w + j].magnitude();
                magnitudes[shift_i * w + shift_j] = (1.0 + mag).ln();
            }
        }

        crate::math::tensor::Tensor::new(vec![h, w], magnitudes)
    }
}

// =================================================================
//  DAY-0 PATCH: RED TEAM AUDIT MITIGATIONS
//  Strike 2: Spectral Leakage & MFCC Primitives
// =================================================================

impl Signal {
    // --- SPECTRAL LEAKAGE MITIGATION (Windowing) ---

    /// Applies a Hann Window to an array of audio samples.
    /// Deepfake Usage: Tapers the edges of an audio chunk to zero, preventing "spectral leakage" 
    /// from contaminating the FFT output, ensuring crisp frequency detection.
    pub fn apply_hann_window(samples: &mut [f64]) {
        let n = samples.len();
        if n <= 1 { return; }
        let n_minus_1 = (n - 1) as f64;
        
        for i in 0..n {
            let multiplier = 0.5 * (1.0 - (2.0 * PI * (i as f64) / n_minus_1).cos());
            samples[i] *= multiplier;
        }
    }

    /// Applies a Hamming Window. Similar to Hann but with a slight pedestal.
    pub fn apply_hamming_window(samples: &mut [f64]) {
        let n = samples.len();
        if n <= 1 { return; }
        let n_minus_1 = (n - 1) as f64;
        
        for i in 0..n {
            let multiplier = 0.54 - 0.46 * (2.0 * PI * (i as f64) / n_minus_1).cos();
            samples[i] *= multiplier;
        }
    }

    // --- RECONSTRUCTION ---

    /// Inverse Fast Fourier Transform (iFFT).
    /// Converts a Frequency-Domain spectrum back into a Time-Domain audio signal.
    /// Deepfake Usage: Allows us to mathematically filter out the "real" voice, leaving only the synthetic AI "hiss", then reconstruct the hiss into an audio file for forensic analysis.
    pub fn ifft(input: &[Complex]) -> Vec<Complex> {
        let n = input.len();
        if n <= 1 { return input.to_vec(); }

        // Take the conjugate of the input
        let mut conj_input = Vec::with_capacity(n);
        for c in input {
            conj_input.push(Complex::new(c.re, -c.im));
        }

        // Run the standard Forward FFT on the conjugated data
        let mut res = Self::fft(&conj_input);

        // Take conjugate of the output and scale down by N
        let n_f64 = n as f64;
        for c in res.iter_mut() {
            c.re = c.re / n_f64;
            c.im = -c.im / n_f64;
        }
        res
    }

    /// Inverse Fast Fourier Transform (Real Output).
    /// Convenience wrapper over `ifft()` that discards the imaginary component.
    /// For a purely real input signal (all imaginary = 0), the output should also be purely real.
    /// Deepfake Usage: Reconstructs the waveform after frequency-domain manipulation,
    /// producing a `f64` signal that can be directly compared to the original audio.
    pub fn ifft_real(input: &[Complex]) -> Vec<f64> {
        Self::ifft(input).into_iter().map(|c| c.re).collect()
    }

    // --- BIOLOGICAL HEARING FORENSICS (MFCC Primitives) ---

    /// Converts a frequency (Hz) to the Mel Scale.
    /// The Mel scale is logarithmic, mimicking how the human ear perceives pitch.
    pub fn freq_to_mel(freq: f64) -> f64 {
        2595.0 * (1.0 + freq / 700.0).log10()
    }

    /// Converts a Mel Scale value back to Frequency (Hz).
    pub fn mel_to_freq(mel: f64) -> f64 {
        700.0 * (10.0_f64.powf(mel / 2595.0) - 1.0)
    }

    /// Discrete Cosine Transform (DCT-II).
    /// The final mathematical step in calculating Mel-Frequency Cepstral Coefficients (MFCC).
    /// Deepfake Usage: De-correlates the filter bank energies, isolating the "formants" (vocal tract shape). AI voices often have mathematically incorrect formants.
    /// OMEGA PATCH 4.2: Enforces orthonormal scaling. DC component scaled by 1/sqrt(N), AC by sqrt(2/N).
    pub fn dct_ii(input: &[f64]) -> Vec<f64> {
        let n = input.len();
        let mut res = vec![0.0; n];
        if n == 0 { return res; }
        
        let pi_over_n = PI / (n as f64);
        
        // Pre-calculate orthonormal scale factors
        let scale_dc = (1.0 / (n as f64)).sqrt();
        let scale_ac = (2.0 / (n as f64)).sqrt();
        
        for k in 0..n {
            let mut sum = 0.0;
            for m in 0..n {
                let angle = (k as f64) * pi_over_n * ((m as f64) + 0.5);
                sum += input[m] * angle.cos();
            }
            
            // Apply scale to prevent systematic magnitude drift across frames
            if k == 0 {
                res[k] = sum * scale_dc;
            } else {
                res[k] = sum * scale_ac;
            }
        }
        res
    }
}
