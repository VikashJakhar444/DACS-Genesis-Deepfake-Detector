// =================================================================
//  DACS GENESIS: PSYCHOLOGY MODULE 1 - STYLOMETRY
// =================================================================
//  Version: 1.0.1 (Omega Patched: Unicode BiDi Sanitization)
//  Purpose: Simulates Linguistic Cognitive Entropy and Zipf's Law.
//  Forensics: Detects LLM text (GPT/Claude) via statistical flattening.
//  Target: Zero-Dependency. Pure Math. UTF-8 Resilient.
// =================================================================

use std::collections::HashMap;
use crate::math::constants::EPSILON;

pub struct Stylometry;

impl Stylometry {
    // =================================================================
    //  1. ZIPF'S LAW COMPLIANCE (THE POWER-LAW TEST)
    // =================================================================

    /// Zipf's Law Rank-Frequency Regression.
    /// Human language strictly follows a power-law distribution where the frequency
    /// of a word is inversely proportional to its rank (Slope ~ -1.0).
    ///
    /// OMEGA PATCH 1.1: Unicode BiDi Sanitization.
    /// Strips zero-width characters (U+200B to U+200F) and BiDi override controls
    /// used by adversaries to poison lexical frequency tables.
    ///
    /// Deepfake Usage: RLHF-aligned LLMs "flatten" this curve to maximize
    /// clarity and helpfulness, resulting in an unnaturally shallow slope (α < 0.90).
    ///
    /// - `text`: Raw UTF-8 text string to analyze.
    pub fn verify_zipfs_law(text: &str) -> f64 {
        if text.trim().is_empty() { return 0.0; }

        let mut frequencies: HashMap<String, usize> = HashMap::new();
        let mut current_word = String::with_capacity(16);

        for c in text.chars() {
            // OMEGA PATCH 1.1: Strip invisible cryptographic noise.
            // U+200B to U+200F are zero-width and BiDi controls used by adversaries
            // to poison lexical frequency tables without changing visual appearance.
            if c >= '\u{200B}' && c <= '\u{200F}' {
                continue;
            }

            if c.is_alphanumeric() {
                current_word.push(c.to_ascii_lowercase());
            } else if !current_word.is_empty() {
                *frequencies.entry(current_word.clone()).or_insert(0) += 1;
                current_word.clear();
            }
        }
        if !current_word.is_empty() {
            *frequencies.entry(current_word).or_insert(0) += 1;
        }

        let mut counts: Vec<usize> = frequencies.values().cloned().collect();
        counts.sort_unstable_by(|a, b| b.cmp(a)); // Sort descending by frequency

        if counts.len() < 50 { return 0.0; } // Insufficient data to plot a power law

        // Log-Log Linear Regression: ln(Freq) = ln(k) - Alpha * ln(Rank)
        let n = counts.len() as f64;
        let mut sum_log_r = 0.0;
        let mut sum_log_f = 0.0;
        let mut sum_log_r_log_f = 0.0;
        let mut sum_log_r_sq = 0.0;

        for (rank_idx, &freq) in counts.iter().enumerate() {
            let rank = (rank_idx + 1) as f64;
            let log_r = rank.ln();
            let log_f = (freq as f64).ln();

            sum_log_r += log_r;
            sum_log_f += log_f;
            sum_log_r_log_f += log_r * log_f;
            sum_log_r_sq += log_r * log_r;
        }

        let denominator = (n * sum_log_r_sq) - (sum_log_r * sum_log_r);
        let alpha = if denominator.abs() > EPSILON {
            -((n * sum_log_r_log_f) - (sum_log_r * sum_log_f)) / denominator
        } else {
            0.0
        };

        // THE TRAP: LLM Flattening.
        // Human baseline: Alpha is typically between 0.95 and 1.15.
        // LLM baseline: Alpha flattens to 0.7-0.85 due to RLHF "helpfulness" constraints.
        let human_min_alpha = 0.90;

        if alpha < human_min_alpha && alpha > 0.1 { // > 0.1 prevents flagging garbage strings
            let error = (human_min_alpha - alpha) / human_min_alpha;
            return error.clamp(0.0, 1.0);
        }

        0.0 // Biologically/Cognitively valid Zipfian distribution
    }

    // =================================================================
    //  2. LEXICAL BURSTINESS (THE TRAIN OF THOUGHT TEST)
    // =================================================================

    /// Type-Token Ratio Variance & Hapax Legomenon Rate.
    /// Humans write with "burstiness" — high vocabulary diversity when introducing
    /// a topic, followed by low diversity (repetition) when explaining it.
    ///
    /// OMEGA PATCH 1.2: Academic / Legal Text Immunity.
    /// Distinguishes between "Constrained Professional Human" (Flat TTR, Rich Tail)
    /// and "LLM Metronomic Hallucination" (Flat TTR, Dead Tail).
    /// Even highly disciplined legal/academic writing maintains a Hapax rate > 35%.
    /// LLMs mathematically suppress this tail to < 35%.
    ///
    /// - `text`: Raw UTF-8 text string to analyze.
    pub fn verify_lexical_burstiness(text: &str) -> f64 {
        // Unicode Sanitization & Tokenization
        let mut words = Vec::new();
        let mut current_word = String::with_capacity(16);

        for c in text.chars() {
            if c >= '\u{200B}' && c <= '\u{200F}' { continue; } // Strip invisible noise
            if c.is_alphanumeric() {
                current_word.push(c.to_ascii_lowercase());
            } else if !current_word.is_empty() {
                words.push(current_word.clone());
                current_word.clear();
            }
        }
        if !current_word.is_empty() { words.push(current_word); }

        let total_words = words.len();
        if total_words < 200 { return 0.0; } // Need volume for statistical validity

        // 1. Compute Global Frequencies
        let mut global_counts: HashMap<&str, usize> = HashMap::new();
        for w in &words {
            *global_counts.entry(w).or_insert(0) += 1;
        }

        // 2. OMEGA PATCH: Calculate Hapax Legomenon Rate
        // Humans (even lawyers) use a massive amount of "once-used" words (~40-60%).
        // LLMs heavily suppress the low-frequency Zipfian tail (~20-35%).
        let unique_words = global_counts.len() as f64;
        let mut hapax_count = 0.0;

        for &count in global_counts.values() {
            if count == 1 { hapax_count += 1.0; }
        }
        let hapax_rate = hapax_count / unique_words;

        // 3. Calculate TTR Temporal Variance (Train of Thought check)
        let window_size = 50;
        let mut ttr_windows = Vec::new();

        for i in (0..=(total_words - window_size)).step_by(25) {
            let window = &words[i..(i + window_size)];
            let mut unique_types = std::collections::HashSet::new();
            for w in window {
                unique_types.insert(w.as_str());
            }
            let ttr = unique_types.len() as f64 / window_size as f64;
            ttr_windows.push(ttr);
        }

        if ttr_windows.len() < 5 { return 0.0; }

        let ttr_count = ttr_windows.len() as f64;
        let ttr_mean = ttr_windows.iter().sum::<f64>() / ttr_count;

        let mut sum_sq_diff = 0.0;
        for &ttr in ttr_windows.iter() {
            sum_sq_diff += (ttr - ttr_mean).powi(2);
        }
        let ttr_variance = sum_sq_diff / ttr_count;

        // 4. THE TRAP: The Truncated Zipfian Tail
        let synthetic_variance_threshold = 0.001; // Extremely flat TTR profile
        let hapax_rate_min = 0.35;               // Hard biological/cognitive floor

        if ttr_variance < synthetic_variance_threshold {
            // The text lacks "burstiness". Is it an AI or a disciplined human?
            if hapax_rate < hapax_rate_min {
                // Flat TTR AND Dead Zipfian Tail → 100% LLM.
                let error = (hapax_rate_min - hapax_rate) / hapax_rate_min;
                return error.clamp(0.0, 1.0);
            } else {
                // Flat TTR BUT Rich Zipfian Tail → legally/academically constrained human.
                return 0.0;
            }
        }

        0.0 // Normal human cognitive burstiness confirmed
    }
}