// =================================================================
//  DACS GENESIS: PHYSICS MODULE 4 - BIOMECHANICS & KINEMATICS
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates Skeletal Constraints and Biological Rhythms.
//  Forensics: Detects AI bone-stretching, joint-breaking, and zero-pulse.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::geometry::Vec3;
use crate::math::constants::EPSILON;
use crate::math::signal::Signal;

pub struct Biomechanics;

impl Biomechanics {
    // =================================================================
    //  1. SKELETAL KINEMATICS (RIGIDITY & LIMITS)
    // =================================================================

    /// Bone Rigidity Verification.
    /// In physical reality, the distance between two connected joints (a bone) NEVER changes.
    /// Deepfake Usage: Generative AI (like Sora) frequently "stretches" forearms or elongates fingers during complex motions. This instantly flags non-rigid biological morphing.
    pub fn verify_bone_rigidity(
        joint_a: Vec3, 
        joint_b: Vec3, 
        known_true_length: f64, 
        tolerance: f64
    ) -> bool {
        let observed_length = (joint_a - joint_b).len();
        let error = (observed_length - known_true_length).abs();
        
        error <= tolerance
    }

    /// Hinge Joint Constraint Verification (Anatomical Range of Motion).
    /// Calculates the exact angle between two bones and checks if it violates human biology.
    /// Deepfake Usage: If an AI generates an elbow bending backward past 180 degrees, this flags it.
    /// Angles are evaluated in Radians.
    pub fn verify_hinge_constraint(
        bone_1_dir: Vec3, 
        bone_2_dir: Vec3, 
        min_angle_rad: f64, 
        max_angle_rad: f64
    ) -> bool {
        if bone_1_dir.mag_sq() < EPSILON || bone_2_dir.mag_sq() < EPSILON {
            return false; // Invalid constraint vectors
        }

        // Normalize to ensure dot product is strictly within [-1.0, 1.0]
        let dir1 = bone_1_dir.normalize();
        let dir2 = bone_2_dir.normalize();
        
        // Dot product gives cosine of the angle
        let dot_prod = dir1.dot(dir2).clamp(-1.0, 1.0);
        let angle_rad = dot_prod.acos();
        
        angle_rad >= min_angle_rad && angle_rad <= max_angle_rad
    }

    // =================================================================
    //  2. BIOLOGICAL RHYTHMS (THE PULSE TEST)
    // =================================================================

    /// Remote Photoplethysmography (rPPG) Pulse Extraction.
    /// Extracts the human heart rate (Beats Per Minute) from raw video pixel data.
    /// Deepfake Usage: Living human skin microscopically shifts in the Green color channel every time the heart pumps blood. AI-generated faces are "dead" pixels with no rhythmic pulse.
    /// - `green_channel_averages`: Array of average green pixel intensities over N frames.
    /// - `fps`: Frames per second of the video (defines the Nyquist limit).
    pub fn extract_rppg_bpm(green_channel_averages: &[f64], fps: f64) -> Option<f64> {
        let n = green_channel_averages.len();
        if n < 64 { return None; } // Insufficient temporal data for a valid FFT

        // 1. Convert temporal pixel variations into the Frequency Domain
        let power_spectrum = Signal::power_spectrum(green_channel_averages);
        let padded_len = power_spectrum.len() * 2; // Recover N from N/2 spectrum
        
        // 2. Define human biological heart rate limits
        // 40 BPM (Resting Athlete) to 220 BPM (Maximum Stress)
        // Convert BPM to Hertz (Cycles per second)
        let min_hz = 40.0 / 60.0;  // ~0.66 Hz
        let max_hz = 220.0 / 60.0; // ~3.66 Hz
        
        // 3. Map Hz to precise FFT Bin Indices
        // Bin Frequency = index * (FPS / Padded_N)
        let hz_per_bin = fps / (padded_len as f64);
        
        let min_idx = (min_hz / hz_per_bin).floor() as usize;
        let max_idx = (max_hz / hz_per_bin).ceil() as usize;

        // Ensure indices are within spectrum bounds
        if min_idx >= power_spectrum.len() { return None; }
        let safe_max_idx = max_idx.min(power_spectrum.len() - 1);

        // 4. Find the dominant frequency (Peak Power) within the biological window
        let mut max_power = -1.0;
        let mut dominant_idx = 0;
        
        for i in min_idx..=safe_max_idx {
            if power_spectrum[i] > max_power {
                max_power = power_spectrum[i];
                dominant_idx = i;
            }
        }

        // 5. If power is virtually zero, there is no pulse (AI Generation)
        if max_power < EPSILON {
            return Some(0.0); // "Dead" pixels
        }

        // 6. Convert dominant index back to BPM
        let dominant_hz = (dominant_idx as f64) * hz_per_bin;
        let bpm = dominant_hz * 60.0;
        
        Some(bpm)
    }
}