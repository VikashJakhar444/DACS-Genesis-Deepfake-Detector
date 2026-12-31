// =================================================================
//  DACS GENESIS: PSYCHOLOGY MODULE 4 - KINEMATIC INTENT
// =================================================================
//  Version: 1.0.0 (Immortal Codex Compliant - Omega Build)
//  Purpose: Simulates Theory of Mind via Eye-Hand Coordination.
//  Forensics: Detects Generative Video (Sora, Kling) via Causal Decoupling.
//  Target: Zero-Dependency. Pure Math. 2D Vector Cross-Correlation.
// =================================================================

use crate::math::constants::EPSILON;

pub struct MicroIntent;

impl MicroIntent {
    // =================================================================
    //  1. GAZE-ACTION LATENCY & SACCADIC MASKING (THE DEAD GAZE TEST)
    // =================================================================

    /// Eye-Hand Coordination & Neurological Blindness Verification.
    /// OMEGA PATCH 5: Saccadic Masking Immunity.
    /// Distinguishes between "Neurologically Coupled Human" (Visuomotor velocity dip)
    /// and "Smooth Kinematic Generator" (AI decoupling).
    ///
    /// - `gaze_targets`: Array of (x, y) coordinates the eyes are focused on.
    /// - `hand_positions`: Array of (x, y) coordinates of the active hand.
    /// - `sample_rate`: Video framerate (e.g., 30.0).
    pub fn verify_gaze_action_latency(
        gaze_targets: &[(f64, f64)],
        hand_positions: &[(f64, f64)],
        sample_rate: f64
    ) -> f64 {
        let n = gaze_targets.len();
        if n < 30 || n != hand_positions.len() || sample_rate < EPSILON { return 0.0; } // Law 5

        // 1. Calculate Speeds (Magnitudes of movement)
        let mut gaze_speed = Vec::with_capacity(n - 1);
        let mut hand_speed = Vec::with_capacity(n - 1);

        for i in 1..n {
            let gx_diff = gaze_targets[i].0 - gaze_targets[i-1].0;
            let gy_diff = gaze_targets[i].1 - gaze_targets[i-1].1;
            gaze_speed.push((gx_diff * gx_diff + gy_diff * gy_diff).sqrt());

            let hx_diff = hand_positions[i].0 - hand_positions[i-1].0;
            let hy_diff = hand_positions[i].1 - hand_positions[i-1].1;
            hand_speed.push((hx_diff * hx_diff + hy_diff * hy_diff).sqrt());
        }

        // Peripheral Vision Exemption (Blind Reach)
        let mean_gaze_speed = gaze_speed.iter().sum::<f64>() / (n - 1) as f64;
        if mean_gaze_speed < EPSILON * 100.0 {
            return 0.0; // Valid Peripheral Action, eyes are stationary
        }

        // 2. OMEGA PATCH: Saccadic Masking (Visuomotor Deceleration)
        // Find saccades: Moments where gaze speed violently spikes.
        let mut saccade_indices = Vec::new();
        let gaze_threshold = mean_gaze_speed * 2.5; 

        for i in 1..(n - 2) {
            if gaze_speed[i] > gaze_threshold && gaze_speed[i] > gaze_speed[i-1] && gaze_speed[i] > gaze_speed[i+1] {
                saccade_indices.push(i);
            }
        }

        let suppression_frames = (0.15 * sample_rate) as usize; // ~150ms suppression window
        let mut missing_masking_count = 0.0;
        let mut valid_saccades = 0.0;

        for &s_idx in &saccade_indices {
            if s_idx > suppression_frames && (s_idx + suppression_frames) < hand_speed.len() {
                valid_saccades += 1.0;
                
                // Hand speed BEFORE saccade (Closed-loop, visual feedback active)
                let mut speed_before = 0.0;
                for i in (s_idx - suppression_frames)..s_idx {
                    speed_before += hand_speed[i];
                }
                speed_before /= suppression_frames as f64;

                // Hand speed DURING saccadic suppression (Open-loop, brain is blind)
                let mut speed_during = 0.0;
                for i in s_idx..(s_idx + suppression_frames) {
                    speed_during += hand_speed[i];
                }
                speed_during /= suppression_frames as f64;

                // THE TRAP: Neurological Open-Loop Control
                // Humans micro-decelerate (ratio < 0.98) during the 150ms blind window.
                // AI bots maintain smooth, uncoupled kinematics (ratio >= 0.98).
                if speed_before > EPSILON && (speed_during / speed_before) >= 0.98 {
                    missing_masking_count += 1.0;
                }
            }
        }

        // If the video has saccades, but NONE of them cause a hand micro-deceleration:
        if valid_saccades > 2.0 && (missing_masking_count / valid_saccades) > 0.8 {
            return 1.0; // 100% Synthetic (AI Lacks Visuomotor Neurological Coupling)
        }

        // 3. Time-Lagged Cross-Correlation (Original Causal Direction Check)
        let max_lag = (0.33 * sample_rate) as usize; // Check up to 330ms
        if max_lag < 2 || max_lag >= (n / 2) { return 0.0; }

        let mut best_lag = 0_isize;
        let mut max_corr = -1.0;
        let m = gaze_speed.len();

        for lag in -(max_lag as isize)..=(max_lag as isize) {
            let mut sum_g = 0.0; let mut sum_h = 0.0;
            let mut sum_gh = 0.0; let mut sum_g2 = 0.0; let mut sum_h2 = 0.0;
            let mut count = 0.0;

            for i in 0..m {
                let j = i as isize + lag;
                if j >= 0 && j < m as isize {
                    let g = gaze_speed[i]; let h = hand_speed[j as usize];
                    sum_g += g; sum_h += h; sum_gh += g * h;
                    sum_g2 += g * g; sum_h2 += h * h; count += 1.0;
                }
            }

            if count > 10.0 {
                let num = (count * sum_gh) - (sum_g * sum_h);
                let den = ((count * sum_g2 - sum_g * sum_g).max(0.0) * (count * sum_h2 - sum_h * sum_h).max(0.0)).sqrt();
                let corr = if den > EPSILON { num / den } else { 0.0 };

                if corr > max_corr { max_corr = corr; best_lag = lag; }
            }
        }

        if max_corr < 0.2 { return 1.0; } // Uncorrelated (Floating Gaze)
        
        let time_lag_seconds = (best_lag as f64) / sample_rate;
        if time_lag_seconds <= 0.0 { return 1.0; } // Simultaneous or Hand leads (Physics violation)

        0.0 // Biologically and neurologically valid Kinematic Intent
    }

    // =================================================================
    //  2. KINEMATIC PRE-SHAPING (THE MORPHING GRASP TEST)
    // =================================================================

    /// Hand Aperture Anticipation Verification.
    /// Humans shape their hand (aperture) to the target object *during* the flight phase.
    /// The hand shape stabilizes before velocity reaches zero (impact).
    /// Deepfake Usage: AI morphs the hand at the exact moment of collision.
    ///
    /// - `hand_aperture`: Array of values representing hand openness (e.g., thumb-to-index distance).
    /// - `hand_velocity`: Array of scalar velocities of the wrist/hand.
    pub fn verify_kinematic_preshaping(
        hand_aperture: &[f64],
        hand_velocity: &[f64]
    ) -> f64 {
        let n = hand_aperture.len();
        if n < 20 || n != hand_velocity.len() { return 0.0; }

        let mut aperture_change_rate = Vec::with_capacity(n - 1);
        for i in 1..n {
            aperture_change_rate.push((hand_aperture[i] - hand_aperture[i-1]).abs());
        }

        // Find the "Impact Point" (Where velocity drops to near zero after a movement)
        let mut impact_idx = 0;
        let mut max_vel = 0.0;
        let mut found_peak = false;

        for i in 0..(n - 1) {
            if hand_velocity[i] > max_vel {
                max_vel = hand_velocity[i];
                found_peak = true;
            }
            // If we've seen a peak, and velocity drops to < 10% of max, we have "Impact"
            if found_peak && hand_velocity[i] < (max_vel * 0.1) {
                impact_idx = i;
                break;
            }
        }

        if impact_idx < 5 || impact_idx >= (n - 2) { return 0.0; } // No clear impact event

        // Compare Aperture Change BEFORE impact vs AT/AFTER impact
        let pre_impact_start = impact_idx.saturating_sub(10);
        
        let mut pre_impact_change = 0.0;
        for i in pre_impact_start..impact_idx {
            pre_impact_change += aperture_change_rate[i];
        }

        let mut post_impact_change = 0.0;
        // Check a few frames immediately upon/after contact
        for i in impact_idx..(impact_idx + 2).min(n - 1) {
            post_impact_change += aperture_change_rate[i];
        }

        // THE TRAP: The AI Morph.
        // Humans pre-shape (Pre > 0) and freeze on contact (Post ~ 0).
        // AI remains static (Pre ~ 0) and morphs into the object (Post > 0).

        if post_impact_change > pre_impact_change * 2.0 {
             return 1.0; // 100% Synthetic (Object-Triggered Hand Morphing)
        }

        0.0 // Biologically valid pre-shaping
    }
}