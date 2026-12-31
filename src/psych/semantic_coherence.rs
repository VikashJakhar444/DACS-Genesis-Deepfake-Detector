// =================================================================
//  DACS GENESIS: PSYCHOLOGY MODULE 5 - SEMANTIC COHERENCE
// =================================================================
//  Version: 1.1.0 (Immortal Codex Compliant - Final Omega Build)
//  Purpose: Simulates Object Permanence & Euclidean Spatial Logic.
//  Forensics: Detects Generative Images (Midjourney, DALL-E) via Topological Melting.
//  Target: Zero-Dependency. Pure Math. Discrete Differential Geometry.
// =================================================================

use crate::math::constants::EPSILON;

pub struct SemanticCoherence;

impl SemanticCoherence {
    // =================================================================
    //  1. STRUCTURAL DEGRADATION (THE FINGER / TEETH TEST)
    // =================================================================

    /// Perspective Regularity Verification.
    /// OMEGA PATCH: Projective Monotonicity (Fisheye Lens Immunity).
    /// Protects extreme optical distortions by checking the *direction* of scale,
    /// rather than just the variance. AI mutates randomly; Physics scales monotonically.
    pub fn verify_structural_degradation(centroids: &[(f64, f64)]) -> f64 {
        let n = centroids.len();
        if n < 4 { return 0.0; } 

        let mut distances = Vec::with_capacity(n - 1);
        for i in 1..n {
            let dx = centroids[i].0 - centroids[i-1].0;
            let dy = centroids[i].1 - centroids[i-1].1;
            distances.push((dx * dx + dy * dy).sqrt());
        }

        let m = distances.len();
        let mut sign_flips = 0.0;
        let mut total_checks = 0.0;

        // Check for Monotonicity Violations (Big -> Small -> Big -> Small)
        for i in 1..(m - 1) {
            let delta1 = distances[i] - distances[i-1];
            let delta2 = distances[i+1] - distances[i];

            // Ignore tiny micro-pixel jitter
            if delta1.abs() > EPSILON * 10.0 && delta2.abs() > EPSILON * 10.0 {
                total_checks += 1.0;
                // If the sign of the derivative flips, the structure is mutating randomly
                if (delta1 > 0.0 && delta2 < 0.0) || (delta1 < 0.0 && delta2 > 0.0) {
                    sign_flips += 1.0;
                }
            }
        }

        if total_checks < EPSILON { return 0.0; }

        let chaos_ratio = sign_flips / total_checks;

        // THE TRAP: Human perspective (even GoPro lenses) is highly monotonic.
        // AI diffusion models mutate repeating structures with high chaos.
        let ai_chaos_threshold = 0.40; // If 40% of the structure shrinks then grows randomly

        if chaos_ratio > ai_chaos_threshold {
            let error = (chaos_ratio - ai_chaos_threshold) / (1.0 - ai_chaos_threshold);
            return error.clamp(0.0, 1.0); // 100% Synthetic (AI Mutation)
        }

        0.0 // Valid perspective (even if heavily distorted by a lens)
    }

    // =================================================================
    //  2. GEOMETRIC MELTING (THE ESCHER TOPOLOGY TEST)
    // =================================================================

    /// Boundary Curvature & Webbing Verification.
    /// OMEGA PATCH 4: Depth-of-Field (Bokeh) Immunity.
    /// Distinguishes between "Optical Defocus Blur" (Smooth Curvature Gradient)
    /// and "AI Topological Melt" (Chaotic Curvature Singularity).
    ///
    /// - `contour`: A continuous array of (x, y) points tracing an object's boundary.
    pub fn verify_boundary_melting(contour: &[(f64, f64)]) -> f64 {
        let n = contour.len();
        if n < 10 { return 0.0; } // Law 5

        let mut max_web_area = 0.0;
        let mut melt_start_idx = 0;
        let mut melt_end_idx = 0;

        // 1. Find the Webbing/Pinch
        for i in 0..(n - 5) {
            for j in (i + 5)..n {
                let dx = contour[j].0 - contour[i].0;
                let dy = contour[j].1 - contour[i].1;
                let spatial_dist = (dx * dx + dy * dy).sqrt();
                let path_dist = (j - i) as f64;

                if spatial_dist < 5.0 && path_dist > 20.0 {
                    let mut loop_area = 0.0;
                    for k in i..j {
                        let k_next = if k + 1 == j { i } else { k + 1 };
                        loop_area += contour[k].0 * contour[k_next].1 - contour[k_next].0 * contour[k].1;
                    }
                    loop_area = (loop_area / 2.0).abs();

                    if loop_area > max_web_area {
                        max_web_area = loop_area;
                        melt_start_idx = i;
                        melt_end_idx = j;
                    }
                }
            }
        }

        let ai_web_threshold = 50.0; 
        if max_web_area <= ai_web_threshold {
            return 0.0; // No significant topological melting
        }

        // 2. OMEGA PATCH: Depth-of-Field (Bokeh) Immunity
        // We found a web. Is it a camera lens (Bokeh) or an AI hallucination?
        // Compute the structural curvature gradient surrounding the web.
        let window = 15;
        let start_check = melt_start_idx.saturating_sub(window);
        let end_check = (melt_end_idx + window).min(n - 1);

        let mut curvatures = Vec::with_capacity(end_check - start_check);
        for i in (start_check + 1)..(end_check - 1) {
            let dx1 = contour[i].0 - contour[i-1].0;
            let dy1 = contour[i].1 - contour[i-1].1;
            let dx2 = contour[i+1].0 - contour[i].0;
            let dy2 = contour[i+1].1 - contour[i].1;

            let x_prime = (dx1 + dx2) / 2.0;
            let y_prime = (dy1 + dy2) / 2.0;
            let x_double_prime = dx2 - dx1;
            let y_double_prime = dy2 - dy1;

            let den = (x_prime * x_prime + y_prime * y_prime).powf(1.5);
            if den > EPSILON {
                curvatures.push((x_prime * y_double_prime - y_prime * x_double_prime).abs() / den);
            } else {
                curvatures.push(0.0);
            }
        }

        if curvatures.len() < 3 { return 0.0; }

        // 3. Compute the Variance of the Curvature Gradient (Delta Kappa)
        let mut delta_kappas = Vec::with_capacity(curvatures.len() - 1);
        for i in 1..curvatures.len() {
            delta_kappas.push((curvatures[i] - curvatures[i-1]).abs());
        }

        let dk_count = delta_kappas.len() as f64;
        let dk_mean = delta_kappas.iter().sum::<f64>() / dk_count;
        let mut dk_variance = 0.0;
        for &dk in delta_kappas.iter() {
            dk_variance += (dk - dk_mean).powi(2);
        }
        dk_variance /= dk_count;

        // THE TRAP: Optical Bokeh vs AI Melt
        // Bokeh creates a SMOOTH gradient of blur (Variance of Delta Kappa is low).
        // AI melting creates an ABRUPT, chaotic singularity (Variance is high).
        let optical_smoothness_threshold = 2.0; 

        if dk_variance < optical_smoothness_threshold {
            return 0.0; // Cleared: This is a camera lens Depth-of-Field (Bokeh) effect
        }

        // It is an AI Melt. The geometry mutated abruptly without optical physics.
        let error = (max_web_area - ai_web_threshold) / 200.0;
        error.clamp(0.0, 1.0)
    }
}