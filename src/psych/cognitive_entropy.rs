// =================================================================
//  DACS GENESIS: PSYCHOLOGY MODULE 2 - COGNITIVE ENTROPY
// =================================================================
//  Version: 1.0.0 (Immortal Codex Compliant)
//  Purpose: Simulates Mental Struggle via Code Complexity & Entropy.
//  Forensics: Detects LLM-generated code and scripts.
//  Target: Zero-Dependency. Pure Math. O(N) Lexical Scanner.
// =================================================================

use std::collections::HashSet;
use crate::math::constants::EPSILON;

pub struct CognitiveEntropy;

impl CognitiveEntropy {
    // =================================================================
    //  1. HALSTEAD DIFFICULTY (THE MENTAL EFFORT TEST)
    // =================================================================

    /// Halstead Complexity Verification.
    /// Human code balances Volume (size) with Difficulty (logic). 
    /// Deepfake Usage: LLMs often generate massive Volume with unusually low 
    /// Difficulty, relying on verbose, highly linear, boilerplate patterns 
    /// instead of complex, nested human logic.
    ///
    /// - `source_code`: Raw UTF-8 string of the code/script.
    /// Halstead Complexity & Structural Periodicity Verification.
    /// OMEGA PATCH 2: Protobuf / Macro Boilerplate Immunity.
    /// Distinguishes between "Mechanically Generated Human Code" (Exact Periodicity)
    /// and "LLM Hallucinated Boilerplate" (Stochastic Approximation).
    pub fn verify_halstead_difficulty(source_code: &str) -> f64 {
        if source_code.trim().is_empty() { return 0.0; } // Law 5

        let mut unique_operators = HashSet::new();
        let mut unique_operands = HashSet::new();
        let mut total_operators = 0.0;
        let mut total_operands = 0.0;

        // To track structural periodicity, we record the stream of token types
        // 1.0 for Operator, 0.0 for Operand
        let mut structure_stream = Vec::with_capacity(source_code.len() / 4);

        let mut current_token = String::new();
        let mut is_in_operator_block = false;

        for c in source_code.chars() {
            if c.is_whitespace() {
                if !current_token.is_empty() {
                    if is_in_operator_block {
                        unique_operators.insert(current_token.clone());
                        total_operators += 1.0;
                        structure_stream.push(1.0);
                    } else {
                        unique_operands.insert(current_token.clone());
                        total_operands += 1.0;
                        structure_stream.push(0.0);
                    }
                    current_token.clear();
                }
                continue;
            }

            let is_symbol = c.is_ascii_punctuation() && c != '_' && c != '\'' && c != '"';

            if current_token.is_empty() {
                is_in_operator_block = is_symbol;
                current_token.push(c);
            } else if is_symbol == is_in_operator_block {
                current_token.push(c);
            } else {
                if is_in_operator_block {
                    unique_operators.insert(current_token.clone());
                    total_operators += 1.0;
                    structure_stream.push(1.0);
                } else {
                    unique_operands.insert(current_token.clone());
                    total_operands += 1.0;
                    structure_stream.push(0.0);
                }
                current_token.clear();
                is_in_operator_block = is_symbol;
                current_token.push(c);
            }
        }
        
        if !current_token.is_empty() {
            if is_in_operator_block {
                unique_operators.insert(current_token);
                total_operators += 1.0;
                structure_stream.push(1.0);
            } else {
                unique_operands.insert(current_token);
                total_operands += 1.0;
                structure_stream.push(0.0);
            }
        }

        let n1 = unique_operators.len() as f64;
        let n2 = unique_operands.len() as f64;
        
        if n1 < EPSILON || n2 < EPSILON { return 0.0; } 

        let difficulty = (n1 / 2.0) * (total_operands / n2);
        let volume = (total_operators + total_operands) * (n1 + n2).log2();

        if volume < EPSILON { return 0.0; }

        let structural_density = difficulty / volume;
        let ai_density_threshold = 0.005; // Trap for low-density boilerplate

        if structural_density < ai_density_threshold {
            // THE TRAP HAS TRIGGERED. Now we apply the Omega Patch.
            // Is this a Deterministic Compiler (Human) or an LLM (AI)?
            
            let n_stream = structure_stream.len();
            if n_stream < 100 { 
                return 1.0; // Too small to be a compiler framework, highly suspicious
            }

            // Calculate Structural Variance over sliding blocks
            let window_size = 25;
            let mut block_densities = Vec::with_capacity(n_stream / 10);
            
            for i in (0..=(n_stream - window_size)).step_by(10) {
                let sum: f64 = structure_stream[i..(i + window_size)].iter().sum();
                block_densities.push(sum / window_size as f64);
            }

            let b_count = block_densities.len() as f64;
            let b_mean = block_densities.iter().sum::<f64>() / b_count;
            
            let mut variance = 0.0;
            for &dens in block_densities.iter() {
                variance += (dens - b_mean).powi(2);
            }
            variance /= b_count;

            // Deterministic compilers repeat exactly (variance ~ 0.0).
            // LLMs drift and jitter because they predict tokens probabilistically.
            let deterministic_threshold = 0.0001;

            if variance < deterministic_threshold {
                return 0.0; // Valid Mechanically Generated Code (Compiler/Protobuf)
            } else {
                // Stochastic approximation of boilerplate. 100% LLM.
                let error = (ai_density_threshold - structural_density) / ai_density_threshold;
                return error.clamp(0.0, 1.0); 
            }
        }

        0.0 // Normal, high-density human cognitive logic
    }

    // =================================================================
    //  2. COMMENT-TO-CODE REDUNDANCY (THE HELPFULNESS TRAP)
    // =================================================================

    /// Lexical Overlap between Comments and AST Operands.
    /// Humans write comments to explain "Why". AI writes comments to explain "What".
    /// Deepfake Usage: LLM comments have massive lexical overlap with the variables 
    /// directly beneath them (e.g., `// Initialize the counter` -> `let counter = 0;`).
    ///
    /// - `source_code`: Raw UTF-8 string of the code/script.
    pub fn verify_comment_redundancy(source_code: &str) -> f64 {
        let mut comment_words = HashSet::new();
        let mut code_operands = HashSet::new();
        
        let lines: Vec<&str> = source_code.lines().collect();
        if lines.is_empty() { return 0.0; }

        // 1. Separate Comments and Code
        for line in lines {
            let trimmed = line.trim();
            if trimmed.starts_with("//") || trimmed.starts_with("#") {
                // Extract words from comment
                let words = trimmed.trim_start_matches(|c| c == '/' || c == '#').split_whitespace();
                for w in words {
                    let cleaned: String = w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
                    if cleaned.len() > 3 { // Ignore short stop-words like "the", "a", "is"
                        comment_words.insert(cleaned);
                    }
                }
            } else if !trimmed.is_empty() {
                // Extract operands from code
                let tokens = trimmed.split(|c: char| !c.is_alphanumeric());
                for t in tokens {
                    if t.len() > 3 { // Ignore small variables like i, j, k
                        code_operands.insert(t.to_lowercase());
                    }
                }
            }
        }

        if comment_words.is_empty() || code_operands.is_empty() { 
            return 0.0; // No comments to evaluate, or no valid code
        }

        // 2. Calculate Jaccard Similarity (Intersection over Union)
        let mut intersection_count = 0.0;
        for word in &comment_words {
            if code_operands.contains(word) {
                intersection_count += 1.0;
            }
        }

        let union_count = (comment_words.len() + code_operands.len()) as f64 - intersection_count;
        if union_count < EPSILON { return 0.0; }

        let redundancy_ratio = intersection_count / union_count;

        // The Trap: The Descriptive Echo
        // AI comments heavily recycle variable names and function names.
        // A redundancy > 25% is highly indicative of an LLM narrating its own AST.
        let ai_redundancy_threshold = 0.25;

        if redundancy_ratio > ai_redundancy_threshold {
            let error = (redundancy_ratio - ai_redundancy_threshold) / (1.0 - ai_redundancy_threshold);
            return error.clamp(0.0, 1.0); // 100% Synthetic (Redundant narration)
        }

        0.0 // Normal human explanatory context
    }
}