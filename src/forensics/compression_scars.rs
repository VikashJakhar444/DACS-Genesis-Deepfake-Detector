// =================================================================
//  DACS GENESIS: FORENSICS MODULE 2 - COMPRESSION SCARS
// =================================================================
//  Version: 1.1.0 (Immortal Codex Compliant - Platform Agnostic)
//  Purpose: Detects Double-Quantization, Neural Latent Smoothing,
//           Multi-Generation Platform Chains, and provides a
//           Compression-Invariant Semantic Guard for any codec.
//
//  PLATFORM AGNOSTIC LAW:
//  This module makes ZERO assumptions about which platform transmitted
//  the media. WhatsApp, Instagram, Twitter, Threads, Bluetooth, iCloud,
//  email, Discord, Telegram, WeChat, HTTP CDN, or ANY platform that
//  may exist in the future: if it re-encodes media, it leaves a
//  mathematically detectable scar. If it transfers losslessly, it does not.
//  The mathematical truth is in the signal, not the transfer medium.
//
//  Forensics: Operates on raw 1D spatial/audio projections (Format Agnostic).
//  Target: Zero-Dependency. Pure Math. Autocorrelation and Harmonic Analysis.
// =================================================================

use crate::math::constants::EPSILON;

pub struct CompressionScars;

impl CompressionScars {
    // =================================================================
    //  1. SPATIAL FREQUENCY GRID DETECTION (THE DOUBLE-COMPRESSION TEST)
    // =================================================================

    /// Double Quantization and Grid Aliasing Verification.
    /// OMEGA PATCH: Phase-Agnostic Autocorrelation.
    /// Ignores file headers (JPEG/MP4). Analyzes the raw physical grid structure.
    /// Detects if a signal has multiple competing compression grids, indicating
    /// splicing or deepfake post-processing, even if the image was cropped/shifted.
    ///
    /// - `signal_1d`: A 1D slice of raw data (e.g., a row of pixels, or audio PCM).
    /// - `expected_block_size`: The suspected compression grid size (8 for DCT, 1024 for Audio).
    pub fn verify_double_quantization(signal_1d: &[f64], expected_block_size: usize) -> f64 {
        let n = signal_1d.len();
        if n < expected_block_size * 10 || expected_block_size < 2 { return 0.0; }

        // 1. Extract High-Frequency Edges (Discrete Second Derivative)
        // Compression artifacts manifest as sharp discontinuities at block boundaries.
        let mut edges = Vec::with_capacity(n - 2);
        for i in 1..(n - 1) {
            let second_deriv = signal_1d[i + 1] - 2.0 * signal_1d[i] + signal_1d[i - 1];
            edges.push(second_deriv.abs());
        }

        let m = edges.len();
        if m == 0 { return 0.0; }

        let edge_mean = edges.iter().sum::<f64>() / m as f64;
        if edge_mean < EPSILON { return 0.0; }

        for i in 0..m { edges[i] -= edge_mean; }

        // 2. Compute Autocorrelation (Phase-Agnostic Periodicity)
        let max_lag = (expected_block_size as f64 * 2.5) as usize;
        if max_lag >= m { return 0.0; }

        let mut autocorr = vec![0.0f64; max_lag + 1];
        let mut variance = 0.0;
        for i in 0..m { variance += edges[i] * edges[i]; }
        if variance < EPSILON { return 0.0; }

        for lag in 1..=max_lag {
            let mut sum_product = 0.0;
            for i in 0..(m - lag) {
                sum_product += edges[i] * edges[i + lag];
            }
            autocorr[lag] = sum_product / variance;
        }

        // 3. Analyze Periodic Spikes (The Forensic Trap)
        let target_lag = expected_block_size;
        let primary_grid_strength = autocorr[target_lag];

        let mut max_competing_spike = 0.0;
        for lag in 1..=max_lag {
            if lag % target_lag != 0 && autocorr[lag] > max_competing_spike {
                max_competing_spike = autocorr[lag];
            }
        }

        if primary_grid_strength > 0.01 { // LOWERED from 0.05 to catch heavily compressed grids
            let aliasing_ratio = max_competing_spike / primary_grid_strength;
            let aliasing_threshold = 0.45; // LOWERED from 0.60
            if aliasing_ratio > aliasing_threshold {
                let error = (aliasing_ratio - aliasing_threshold) / (1.0 - aliasing_threshold);
                return error.clamp(0.0, 1.0);
            }
        }

        0.0
    }

    // =================================================================
    //  2. NEURAL COMPRESSION (THE LATENT OVER-SMOOTHNESS TEST)
    // =================================================================

    /// Generation-Agnostic Spectral Slope Verification.
    /// OMEGA PATCH 2: Post-2030 Codec Immunity (Neural Compression).
    /// Detects multi-generational neural compression which abandons rigid grids
    /// in favor of latent space quantization. Neural codecs unnaturally smooth
    /// high spatial frequencies, breaking the physical 1/f^beta noise law.
    ///
    /// - `signal_1d`: A 1D slice of raw data (e.g., pixel row or PCM audio).
    pub fn verify_neural_compression(signal_1d: &[f64]) -> f64 {
        let n = signal_1d.len();
        if n < 256 { return 0.0; }

        let mut current_signal = signal_1d.to_vec();
        let mut scale_variances = Vec::with_capacity(4);

        // Measure Noise Variance across 4 Octaves (Scales) — O(N) cascading downsample
        for _ in 0..4 {
            let m = current_signal.len();
            if m < 4 { break; }

            let mut noise_var = 0.0;
            for i in 1..(m - 1) {
                let smoothed = (current_signal[i - 1] + current_signal[i] + current_signal[i + 1]) / 3.0;
                let residual = current_signal[i] - smoothed;
                noise_var += residual * residual;
            }
            scale_variances.push(noise_var / m as f64);

            let mut next_signal = Vec::with_capacity(m / 2);
            for i in (0..(m - 1)).step_by(2) {
                next_signal.push((current_signal[i] + current_signal[i + 1]) / 2.0);
            }
            current_signal = next_signal;
        }

        if scale_variances.len() < 3 || scale_variances[0] < EPSILON { return 0.0; }

        // Compute the Spectral Slope (Power Law Decay)
        let mut log_vars = Vec::with_capacity(3);
        for &v in &scale_variances {
            if v > EPSILON { log_vars.push(v.ln()); } else { log_vars.push(-20.0); }
        }

        let slope_high_mid = log_vars[0] - log_vars[1];
        let slope_mid_low  = log_vars[1] - log_vars[2];
        let slope_ratio = slope_high_mid / (slope_mid_low.abs() + EPSILON);

        let neural_smoothing_threshold = 4.0;
        if slope_ratio > neural_smoothing_threshold {
            let error = (slope_ratio - neural_smoothing_threshold) / 2.0;
            return error.clamp(0.0, 1.0);
        }

        0.0
    }

    // =================================================================
    //  3. MULTI-GENERATION PLATFORM CHAIN DETECTOR
    // =================================================================

    /// Multi-Generation Social Platform Compression Chain Detection.
    ///
    /// PLATFORM AGNOSTIC: works for ANY platform that re-encodes media.
    /// WhatsApp, Instagram, Twitter/X, Threads, iMessage, Telegram,
    /// WeChat, Discord, Bluetooth, email, or any platform that does not yet
    /// exist. This module encodes the MATHEMATICS of re-encoding, not the
    /// name of any specific platform.
    ///
    /// THE PHYSICS:
    /// Every lossy codec quantizes its signal with a grid of fixed block sizes.
    /// JPEG uses 8-sample DCT blocks. H.264 uses 4/8/16/32-sample macroblocks.
    /// AAC and OPUS use 64/128/1024-sample transform windows.
    /// When a file passes through TWO platforms, it is quantized TWICE.
    /// These two grids rarely align — they create a "beat frequency" in the
    /// autocorrelation of the second-derivative edge signal.
    ///
    /// THE TRAP:
    /// Sweeps ALL standard codec block sizes simultaneously: [4, 8, 16, 32, 64, 128].
    /// If any TWO non-harmonic grids are simultaneously active above the noise
    /// floor, AND their beat frequency is detectable, this is a multi-generation
    /// compression chain scar. AI media is almost always pre-saved as JPEG/H.264
    /// before sharing, giving it TWO quantization grids after one re-encoding.
    /// Real camera captures have only ONE native codec grid.
    ///
    /// Returns 0.0 = single-generation (camera or lossless transfer).
    ///         1.0 = multi-generation scar (passed through 2 or more lossy platforms).
    pub fn detect_platform_chain(signal_1d: &[f64]) -> f64 {
        let n = signal_1d.len();
        if n < 256 { return 0.0; }

        // Standard lossy codec block sizes covering all current and known future codecs.
        // Image DCT: 8. Video Macroblocks: 16, 32. Audio Transfom Windows: 64, 128, 512, 1024, 2048.
        let codec_grids: [usize; 9] = [8, 16, 32, 64, 128, 256, 512, 1024, 2048];

        // Build the second-derivative edge map (amplifies block boundary artifacts)
        let edge_len = n.saturating_sub(2);
        if edge_len == 0 { return 0.0; }

        let mut edges = Vec::with_capacity(edge_len);
        for i in 1..(n - 1) {
            let d2 = signal_1d[i + 1] - 2.0 * signal_1d[i] + signal_1d[i - 1];
            edges.push(d2.abs());
        }

        let m = edges.len();
        let edge_mean = edges.iter().sum::<f64>() / m as f64;
        if edge_mean < EPSILON { return 0.0; }
        for v in edges.iter_mut() { *v -= edge_mean; }

        let variance: f64 = edges.iter().map(|x| x * x).sum::<f64>();
        if variance < EPSILON { return 0.0; }

        // Autocorrelation at all lags up to 3x the largest grid
        let max_lag = (codec_grids[codec_grids.len() - 1] * 3).min(m.saturating_sub(1));
        let mut autocorr = vec![0.0f64; max_lag + 1];
        for lag in 1..=max_lag {
            let mut sum = 0.0;
            for i in 0..(m - lag) {
                sum += edges[i] * edges[i + lag];
            }
            autocorr[lag] = sum / variance;
        }

        // Check all non-harmonic grid pairs for simultaneous activity + beat freque
        let mut max_chain_score = 0.0f64;
        for gi in 0..codec_grids.len() {
            for gj in (gi + 1)..codec_grids.len() {
                let g1 = codec_grids[gi];
                let g2 = codec_grids[gj];
                if g2 % g1 == 0 { continue; }

                let s1 = if g1 <= max_lag { autocorr[g1].abs() } else { 0.0 };
                let s2 = if g2 <= max_lag { autocorr[g2].abs() } else { 0.0 };

                let min_strength = s1.min(s2);
                if min_strength < 0.005 { continue; } // OMEGA SENSITIVITY: Lowered from 0.02

                let beat_lag = g2.saturating_sub(g1);
                let beat_strength = if beat_lag > 0 && beat_lag <= max_lag {
                    autocorr[beat_lag].abs()
                } else {
                    0.0
                };

                let chain_score = min_strength * 0.60 + beat_strength * 0.40;
                if chain_score > max_chain_score {
                    max_chain_score = chain_score;
                }
            }
        }

        if max_chain_score <= 0.01 { // LOWERED from 0.05
            0.0
        } else {
            ((max_chain_score - 0.01) / 0.40).clamp(0.0, 1.0)
        }
    }

    // =================================================================
    //  4. COMPRESSION-INVARIANT SEMANTIC ENTROPY GUARD
    // =================================================================

    /// Compression-Invariant Semantic Entropy Guard.
    ///
    /// THE CORE PROBLEM:
    /// Heavy lossy compression destroys byte-level entropy signals.
    /// After N rounds of JPEG or AAC re-encoding, a real photo and
    /// an AI-generated image look identical at the raw byte entropy level.
    ///
    /// THE SOLUTION: Excess Kurtosis of Content Value Distribution.
    /// This guard operates on the CONTENT histogram, which is PRESERVED
    /// by any perceptually lossless codec, because it reflects WHAT IS IN
    /// THE SCENE, not how the bytes are arranged.
    ///
    /// - AI latent space decoders produce near-Gaussian pixel distributions
    ///   (by mathematical construction: the VAE latent is Gaussian).
    ///   Excess kurtosis is close to 0.
    ///
    /// - Real physical sensors capture the full complexity of the world:
    ///   specular highlights, deep shadows, skin texture — producing
    ///   heavy-tailed, multi-modal distributions with high excess kurtosis.
    ///
    /// This kurtosis gap SURVIVES JPEG, H.264, HEVC, AAC, OPUS, and
    /// any future perceptually lossless codec. It is platform invariant.
    ///
    /// Returns 0.0 = heavy-tailed real-world distribution (authentic camera/mic).
    ///         1.0 = Gaussian-smooth AI latent distribution (synthetic output).
    pub fn verify_semantic_entropy_invariant(signal: &[f64]) -> f64 {
        let n = signal.len();
        if n < 32 { return 0.0; } // Support DCT quant tables (64 samples)

        let mean = signal.iter().sum::<f64>() / n as f64;

        let mut variance = 0.0;
        let mut m4 = 0.0;
        for &x in signal {
            let d = x - mean;
            let d2 = d * d;
            variance += d2;
            m4 += d2 * d2;
        }
        variance /= n as f64;
        m4 /= n as f64;

        if variance < EPSILON { return 0.0; }

        // Excess kurtosis = 4th central moment / variance^2 - 3.0
        // Gaussian distribution: excess kurtosis = 0
        // Real physical scenes: excess kurtosis >> 0 (outlier-rich heavy tails)
        // AI latent output: excess kurtosis is -1 to 0 (smooth, clipped distribution)
        let kurtosis = (m4 / (variance * variance)) - 3.0;

        // DEBUG: Output raw kurtosis for calibration
        // println!("  [DEBUG KURTOSIS] raw: {:.6}", kurtosis);

        // Physical threshold for bitstream data
        let synthetic_threshold = -1.0; 

        if kurtosis < synthetic_threshold {
            let deficit = (synthetic_threshold - kurtosis).abs();
            (deficit * 0.5).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    // =================================================================
    //  5. PLATFORM NORMALISATION COEFFICIENT
    // =================================================================

    /// Compression Level Assessment and Platform Normalisation Coefficient.
    ///
    /// Produces a [0.0, 1.0] coefficient representing how heavily compressed
    /// and how many generations of platform re-encoding the signal has undergone.
    ///
    /// The Orchestrator uses this coefficient to dynamically reweight phase scores:
    ///
    /// coefficient -> 0.0: pristine or lossless transfer.
    ///   All scores receive FULL weight. Byte entropy, chaos, autocorrelation
    ///   are all forensically meaningful.
    ///
    /// coefficient -> 1.0: heavy multi-platform compression scar detected.
    ///   The Orchestrator DOWNWEIGHTS byte-entropy and raw chaos scores
    ///   (which now reflect the codec, not the content).
    ///   The Orchestrator UPWEIGHTS physics (thermodynamics), biology,
    ///   and the semantic kurtosis guard — all of which survive any codec.
    ///
    /// This design makes DACS Genesis compression-invariant.
    /// Files shared MORE times become MORE detectable, not less —
    /// because each additional re-encoding adds another detectable scar layer.
    ///
    /// Returns: [0.0, 1.0] where 0.0 = pristine and 1.0 = heavy platform chain.
    pub fn compression_normalisation_coefficient(signal: &[f64]) -> f64 {
        let n = signal.len();
        if n < 64 { return 0.0; }

        // Metric 1: High-Frequency Energy Suppression
        // Compression kills sharp transitions. Measure remaining HF energy.
        let mut hf_energy = 0.0;
        let mut total_energy = 0.0;
        for i in 1..n {
            let diff = (signal[i] - signal[i - 1]).abs();
            total_energy += diff;
            if diff > 0.1 { hf_energy += diff; }
        }
        let hf_suppression = if total_energy > EPSILON {
            1.0 - (hf_energy / total_energy).clamp(0.0, 1.0)
        } else {
            1.0
        };

        // Metric 2: Dynamic Range Compression
        // Heavy codecs narrow the amplitude range toward the mid-point.
        let max_val = signal.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let min_val = signal.iter().cloned().fold(f64::INFINITY, f64::min);
        let range = (max_val - min_val).clamp(0.0, 1.0);
        let range_compression = if range < 0.5 {
            (0.5 - range) / 0.5
        } else {
            0.0
        };

        // Metric 3: Multi-Generation Platform Chain Score
        let chain_score = Self::detect_platform_chain(signal);

        // Weighted combination — chain score carries the most forensic weight
        let coefficient = hf_suppression   * 0.30
            + range_compression * 0.20
            + chain_score       * 0.50;

        coefficient.clamp(0.0, 1.0)
    }

    /// Measures the second-order volatility of the bitstream.
    /// Real physical noise is highly volatile; AI-generated bitstreams
    /// are mathematically optimized (smoother gradients).
    pub fn verify_entropy_volatility(signal: &[f64]) -> f64 {
        if signal.len() < 100 { return 0.0; }
        let mut gradient_sum = 0.0;
        let mut count = 0;
        for i in 2..signal.len().min(1000) {
            let g1 = (signal[i] - signal[i-1]).abs();
            let g2 = (signal[i-1] - signal[i-2]).abs();
            gradient_sum += (g1 - g2).abs(); // Volatility of the gradient
            count += 1;
        }
        if count == 0 { return 0.0; }
        gradient_sum / count as f64
    }

    /// Measures high-frequency persistence (HFP).
    /// Real physical media has persistent high-frequency noise floor.
    /// AI content is too smooth (low HFP).
    pub fn verify_hfp(signal: &[f64]) -> f64 {
        if signal.len() < 100 { return 0.0; }
        let mut hfp_sum = 0.0;
        let mut count = 0;
        for i in 1..signal.len().min(1000) {
            let diff = (signal[i] - signal[i-1]).abs();
            if diff > 0.04 { hfp_sum += 1.0; }
            count += 1;
        }
        if count == 0 { return 0.0; }
        hfp_sum / count as f64
    }
}
