// =================================================================
//  DACS GENESIS: MODULE 4 - FORENSIC STATISTICS
// =================================================================
//  Version: 1.0.0
//  Purpose: The Judge. Analyzes data streams to detect synthetic anomalies.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;

/// A suite of statistical tools for Deepfake Forensics.
pub struct Forensics;

impl Forensics {
    // --- CENTRAL TENDENCY & SPREAD ---

    /// Calculates the Arithmetic Mean (Average).
    pub fn mean(data: &[f64]) -> f64 {
        if data.is_empty() { return 0.0; }
        let sum: f64 = data.iter().sum();
        sum / (data.len() as f64)
    }

    /// Calculates the Population Variance.
    /// Deepfake Usage: A perfectly flat skin texture has near-zero variance, exposing a GAN.
    pub fn variance(data: &[f64]) -> f64 {
        if data.is_empty() { return 0.0; }
        let m = Self::mean(data);
        let sq_diff_sum: f64 = data.iter().map(|&x| (x - m) * (x - m)).sum();
        sq_diff_sum / (data.len() as f64)
    }

    /// Calculates the Standard Deviation.
    pub fn std_dev(data: &[f64]) -> f64 {
        Self::variance(data).sqrt()
    }

    // --- ROBUST STATISTICS (Outlier Resistance) ---

    /// Calculates the Median.
    /// Robust to outliers. Deepfakers can spoof the mean, but median resists up to 50% corruption.
    pub fn median(data: &[f64]) -> f64 {
        if data.is_empty() { return 0.0; }
        let mut sorted = data.to_vec();
        sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mid = sorted.len() / 2;
        if sorted.len() % 2 == 0 {
            (sorted[mid - 1] + sorted[mid]) / 2.0
        } else {
            sorted[mid]
        }
    }

    /// Calculates the Median Absolute Deviation (MAD).
    /// The most robust measure of statistical dispersion. Deepfake Usages: Catching scattered 
    /// AI hallucination anomalies that would otherwise be hidden by the variance.
    pub fn mad(data: &[f64]) -> f64 {
        if data.is_empty() { return 0.0; }
        let med = Self::median(data);
        let absolute_deviations: Vec<f64> = data.iter().map(|&x| (x - med).abs()).collect();
        Self::median(&absolute_deviations)
    }

    // --- MARKOV CHAINS (Generative Text & Token Analysis) ---

    /// Analyzes the Predictability of a sequence using 1st-order Markov transitions.
    /// Deepfake Usage: LLMs emit tokens based on probability. This function natively computes
    /// the average probability of the token transitions based on its own distribution.
    /// Highly predictable text suggests AI generation.
    pub fn markov_chain_predictability(tokens: &[u32], vocab_size: usize) -> f64 {
        if tokens.len() < 2 || vocab_size == 0 { return 0.0; }

        // OMEGA PATCH 5.1: Hard cap on vocab_size to prevent OOM.
        // vocab_size^2 * 8 bytes = the allocation size.
        // 65_536^2 * 8 = 34 GB -- still too large. Cap at 4096 (4096^2 * 8 = 128 MB).
        // Tokens with values >= cap are simply skipped (treated as unknown).
        const VOCAB_CAP: usize = 4096;
        let capped_vocab = vocab_size.min(VOCAB_CAP);

        let mut transition_counts = vec![0u32; capped_vocab * capped_vocab];
        let mut state_counts = vec![0u32; capped_vocab];

        for i in 0..(tokens.len() - 1) {
            let from = tokens[i] as usize;
            let to = tokens[i+1] as usize;
            if from < capped_vocab && to < capped_vocab {
                transition_counts[from * capped_vocab + to] += 1;
                state_counts[from] += 1;
            }
        }

        let mut predictability_score = 0.0;
        let mut valid_transitions = 0;

        for i in 0..(tokens.len() - 1) {
            let from = tokens[i] as usize;
            let to = tokens[i+1] as usize;
            if from < capped_vocab && to < capped_vocab {
                let count = transition_counts[from * capped_vocab + to];
                let total_from = state_counts[from];
                if total_from > 0 && count > 0 {
                    let prob = (count as f64) / (total_from as f64);
                    predictability_score += prob;
                    valid_transitions += 1;
                }
            }
        }
        
        if valid_transitions > 0 {
            predictability_score / (valid_transitions as f64)
        } else {
            0.0
        }
    }

    // --- RELATIONAL FORENSICS ---

    /// Calculates Covariance between two datasets.
    /// Deepfake Usage: Evaluates if two signals (e.g., Audio Waveform and Mouth Area) fluctuate together.
    pub fn covariance(data_x: &[f64], data_y: &[f64]) -> f64 {
        let len = data_x.len().min(data_y.len());
        if len == 0 { return 0.0; }
        
        let mean_x = Self::mean(&data_x[..len]);
        let mean_y = Self::mean(&data_y[..len]);

        let mut cov_sum = 0.0;
        for i in 0..len {
            cov_sum += (data_x[i] - mean_x) * (data_y[i] - mean_y);
        }
        cov_sum / (len as f64)
    }

    /// Calculates Pearson Correlation Coefficient [-1.0 to 1.0].
    /// Deepfake Usage: 1.0 = Perfect Lip Sync. 0.0 = Disconnected Audio/Video.
    pub fn correlation(data_x: &[f64], data_y: &[f64]) -> f64 {
        let cov = Self::covariance(data_x, data_y);
        let std_x = Self::std_dev(data_x);
        let std_y = Self::std_dev(data_y);
        
        if std_x * std_y < EPSILON { return 0.0; } // Prevent divide by zero
        cov / (std_x * std_y)
    }

    // --- INFORMATION THEORY ---

    /// Calculates Shannon Entropy.
    /// Requires an array of probabilities (must sum to 1.0).
    /// Deepfake Usage: Real textures (pores, hair) have high entropy. AI generation is inherently "lazy" and produces lower entropy textures.
    pub fn shannon_entropy(probabilities: &[f64]) -> f64 {
        let mut entropy = 0.0;
        for &p in probabilities {
            if p > EPSILON {
                entropy -= p * p.log2();
            }
        }
        entropy
    }

    // --- DISTRIBUTION SHAPE (ADVANCED NOISE ANALYSIS) ---

    /// Calculates Skewness.
    /// Measures the asymmetry of the data distribution around the mean.
    pub fn skewness(data: &[f64]) -> f64 {
        if data.is_empty() { return 0.0; }
        let m = Self::mean(data);
        let s = Self::std_dev(data);
        if s < EPSILON { return 0.0; }

        let mut sum_cubed = 0.0;
        for &x in data {
            sum_cubed += ((x - m) / s).powi(3);
        }
        sum_cubed / (data.len() as f64)
    }

    /// Calculates Excess Kurtosis.
    /// Measures the "tailedness" of the distribution.
    /// Deepfake Usage: Real camera noise has a specific kurtosis. Injected Gaussian noise (used by deepfakers to hide AI smoothing) often has incorrect kurtosis.
    pub fn kurtosis(data: &[f64]) -> f64 {
        if data.is_empty() { return 0.0; }
        let m = Self::mean(data);
        let s = Self::std_dev(data);
        if s < EPSILON { return 0.0; }

        let mut sum_fourth = 0.0;
        for &x in data {
            sum_fourth += ((x - m) / s).powi(4);
        }
        (sum_fourth / (data.len() as f64)) - 3.0 // Normal Distribution = 0.0
    }
}

// =================================================================
//  EXTENSION: DATA BINNING (The Bridge to Entropy)
// =================================================================

impl Forensics {
    /// Creates a Histogram from raw floating-point data.
    /// Sorts continuous data into discrete 'bins'.
    /// Deepfake Usage: Groups pixel brightness values to analyze noise patterns.
    pub fn histogram(data: &[f64], bins: usize, min: f64, max: f64) -> Vec<usize> {
        let mut hist = vec![0; bins];
        if data.is_empty() || bins == 0 || max <= min { 
            return hist; 
        }
        
        let range = max - min;
        for &val in data {
            if val >= min && val <= max {
                // Calculate which bin the value falls into
                let mut bin = ((val - min) / range * (bins as f64)) as usize;
                if bin == bins { 
                    bin -= 1; // Catch exactly 'max' value
                }
                hist[bin] += 1;
            }
        }
        hist
    }

    /// Converts a Histogram of counts into a Probability Distribution.
    /// The output of this function feeds directly into `shannon_entropy`.
    pub fn to_probabilities(histogram: &[usize]) -> Vec<f64> {
        let total: usize = histogram.iter().sum();
        if total == 0 { 
            return vec![0.0; histogram.len()]; 
        }
        
        let total_f64 = total as f64;
        histogram.iter().map(|&count| (count as f64) / total_f64).collect()
    }
}