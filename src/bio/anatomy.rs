// =================================================================
//  DACS GENESIS: BIOLOGY MODULE 3 - ANATOMY (MUSCULOSKELETAL)
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates Cranial Rigidity and FACS Muscle Kinematics.
//  Forensics: Detects warping AI faces and impossible muscle activations.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;

pub struct Anatomy;

impl Anatomy {
    // =================================================================
    //  1. CRANIAL RIGIDITY (THE BONE LOCK TEST)
    // =================================================================

    /// Geodesic Skull Consistency.
    /// The human skull is rigid. The ratio of distances between fixed bony landmarks 
    /// (e.g., Inter-Canthal Distance vs. Nose Bridge Width) must remain constant 
    /// regardless of facial expression or minor pose changes.
    /// Deepfake Usage: AI models "warp" the face frame-by-frame. The eyes often drift 
    /// apart or the nose changes width during speech.
    ///
    /// - `landmark_distances`: A vector of measured distances between rigid bone points over time.
    ///   (e.g., [Frame1_Ratio, Frame2_Ratio, ...])
    pub fn verify_cranial_rigidity(
        landmark_ratios_over_time: &[f64]
    ) -> f64 {
        let n = landmark_ratios_over_time.len();
        if n < 10 { return 0.0; } // Need temporal data to detect warping

        let mut sum = 0.0;
        let mut sum_sq = 0.0;

        for &val in landmark_ratios_over_time.iter() {
            sum += val;
            sum_sq += val * val;
        }

        let mean = sum / (n as f64);
        let variance = ((sum_sq / (n as f64)) - (mean * mean)).max(0.0);

        // A rigid object rotating in 3D (projected to 2D) will have minor variance due to perspective.
        // However, AI warping creates distinct, non-geometric plasticity.
        // Threshold: A variance > 0.01 in the Inter-Canthal/Nose ratio is physically impossible for bone.
        let rigid_bone_limit = 0.01;

        if variance <= rigid_bone_limit {
            0.0 // The skull is rigid (Bone)
        } else {
            // Divergence: The face is behaving like rubber, not bone.
            let error = (variance - rigid_bone_limit) / rigid_bone_limit;
            error.clamp(0.0, 1.0)
        }
    }

    // =================================================================
    //  2. FACS KINEMATICS (THE DUCHENNE MARKER)
    // =================================================================

    /// Muscle Synergism Verification (Duchenne Smile).
    /// A genuine biological smile (Happiness) involves the synergism of two muscles:
    /// 1. Zygomaticus Major (Pulls lip corners up).
    /// 2. Orbicularis Oculi (Crinkles the eyes/Cheek raiser).
    /// Deepfake Usage: AI Face-Swaps often map the mouth movement (Zygomaticus) but fail 
    /// to map the corresponding eye activation (Orbicularis), creating the "Psychopath Stare".
    ///
    /// - `zygomaticus_intensity`: 0.0 to 1.0 (Mouth pull).
    /// - `orbicularis_intensity`: 0.0 to 1.0 (Eye crinkle).
    pub fn verify_muscle_synergism(
        zygomaticus_intensity: f64,
        orbicularis_intensity: f64
    ) -> f64 {
        // If the subject is not smiling, this test does not apply.
        if zygomaticus_intensity < 0.3 { return 0.0; }

        // Biological Law: High Zygomaticus activation obligates Orbicularis activation 
        // in a genuine emotional response (Limbic System).
        // If Mouth is 0.9 (Huge Smile) but Eyes are 0.1 (Dead), it is a conflict.
        
        let expected_orbicularis_min = zygomaticus_intensity * 0.5; // Minimal activation threshold

        if orbicularis_intensity >= expected_orbicularis_min {
            0.0 // Biologically valid synergism
        } else {
            // Divergence: The muscles are disconnected (Mask-like behavior)
            let error = (expected_orbicularis_min - orbicularis_intensity) / expected_orbicularis_min.max(EPSILON);
            error.clamp(0.0, 1.0)
        }
    }

    // =================================================================
    //  3. BILATERAL SYMMETRY (THE MIRROR TEST & STROKE PROTECTION)
    // =================================================================

    /// Facial Bilateral Asymmetry & Temporal Stability Verification.
    /// OMEGA PATCH 2: Medical Condition Protection.
    /// Distinguishes between:
    /// 1. "Perfect Mirror" (AI/3D) -> 0.0 Asymmetry.
    /// 2. "Glitchy Asymmetry" (Deepfake) -> High Asymmetry + High Temporal Variance.
    /// 3. "Pathological Asymmetry" (Stroke/Bell's Palsy) -> High Asymmetry + Zero Variance.
    ///
    /// - `left_landmarks_temporal`: Vector of Left coordinates over T frames.
    /// - `right_landmarks_temporal`: Vector of Right coordinates over T frames.
    ///   (Input structure: [Frame1[(x,y)...], Frame2[(x,y)...]])
    pub fn verify_biological_asymmetry(
        left_landmarks_temporal: &[Vec<(f64, f64)>],
        right_landmarks_temporal: &[Vec<(f64, f64)>]
    ) -> f64 {
        let t = left_landmarks_temporal.len();
        if t < 2 || t != right_landmarks_temporal.len() { return 0.0; }

        let mut asymmetry_magnitudes = Vec::with_capacity(t);

        // 1. Calculate Asymmetry Magnitude for each frame
        for frame_idx in 0..t {
            let left_frame = &left_landmarks_temporal[frame_idx];
            let right_frame = &right_landmarks_temporal[frame_idx];
            
            let n_points = left_frame.len();
            if n_points != right_frame.len() { continue; }

            let mut frame_total_error = 0.0;
            for i in 0..n_points {
                let (lx, ly) = left_frame[i];
                let (rx, ry) = right_frame[i];
                // Normalized face: Right X should be -Left X
                frame_total_error += (lx.abs() - rx.abs()).abs() + (ly - ry).abs();
            }
            asymmetry_magnitudes.push(frame_total_error / (n_points as f64));
        }

        if asymmetry_magnitudes.is_empty() { return 0.0; }

        // 2. Calculate Mean and Variance of Asymmetry
        let count = asymmetry_magnitudes.len() as f64;
        let mean_asymmetry = asymmetry_magnitudes.iter().sum::<f64>() / count;
        
        let mut variance_sum = 0.0;
        for &val in asymmetry_magnitudes.iter() {
            variance_sum += (val - mean_asymmetry).powi(2);
        }
        let variance_asymmetry = (variance_sum / count).max(0.0);

        // TRAP A: The Perfect Mirror (AI / 3D Model)
        // If the face is perfectly symmetrical (0.0), it's synthetic.
        if mean_asymmetry < EPSILON {
            return 1.0; 
        }
        // "Uncanny Valley" Symmetry
        let biological_min = 0.005; 
        if mean_asymmetry < biological_min {
             let error = (biological_min - mean_asymmetry) / biological_min;
             return error.clamp(0.0, 1.0);
        }

        // TRAP B: The Glitchy Deepfake vs. The Stroke Victim
        // If asymmetry is huge, we check if it is STABLE.
        let biological_max = 0.15; // Threshold for "Normal" faces

        if mean_asymmetry > biological_max {
            // High Asymmetry detected. Check Stability.
            
            // If Variance is low, the asymmetry is FROZEN (Medical Condition).
            // We allow it (Score 0.0).
            let stability_threshold = 0.0001; 
            if variance_asymmetry < stability_threshold {
                return 0.0; // Valid: Pathological/Medical Asymmetry (Stable)
            }

            // If Variance is high, the asymmetry is JITTERING (Deepfake Artifact).
            // We flag it.
            let error = (mean_asymmetry - biological_max) / biological_max;
            return error.clamp(0.0, 1.0);
        }

        0.0 // Normal Biological Asymmetry
    }
}