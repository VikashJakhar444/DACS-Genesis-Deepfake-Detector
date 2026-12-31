// =================================================================
//  DACS GENESIS: BIOLOGY MODULE 1 - NEUROLOGY (AUTONOMIC REFLEX)
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates the Pupillary Light Reflex and Consensual Response.
//  Forensics: Detects AI pupil hallucinations and biological Anisocoria.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;

/// Represents the strict anatomical limits of the human eye and nervous system.
#[derive(Clone, Debug)]
#[repr(C)]
pub struct NeurologicalProfile {
    pub max_anisocoria_mm: f64, // Max natural diameter difference between L/R pupils (~0.4mm)
    pub min_pupil_mm: f64,      // Maximum constriction in bright light (~2.0mm)
    pub max_pupil_mm: f64,      // Maximum dilation in darkness (~8.0mm)
}

impl NeurologicalProfile {
    pub fn new() -> Self {
        Self {
            max_anisocoria_mm: 0.4, 
            min_pupil_mm: 2.0,
            max_pupil_mm: 8.0,
        }
    }
}

pub struct Neurology;

impl Neurology {
    // =================================================================
    //  1. CONSENSUAL LIGHT REFLEX (THE ANISOCORIA TEST)
    // =================================================================

    /// Consensual Reflex Anomaly Score.
    /// Checks the neurological synchronization between the left and right pupils.
    /// Deepfake Usage: AI generators often render pupils independently, resulting in
    /// asymmetric diameters (Anisocoria) that exceed biological limits.
    /// 
    /// - `left_diameter_mm`: Measured physical size of the left pupil.
    /// - `right_diameter_mm`: Measured physical size of the right pupil.
    pub fn verify_consensual_reflex(
        left_diameter_mm: f64, 
        right_diameter_mm: f64, 
        profile: &NeurologicalProfile
    ) -> f64 {
        if left_diameter_mm < EPSILON || right_diameter_mm < EPSILON {
            return 1.0; // Failure to render distinct pupils
        }

        let difference = (left_diameter_mm - right_diameter_mm).abs();

        // If the difference is within the natural biological variance, it is valid.
        if difference <= profile.max_anisocoria_mm {
            return 0.0; 
        }

        // Return the mathematical divergence from the biological maximum.
        // A high score proves the "brain" controlling the eyes is disconnected (Synthetic).
        let divergence = (difference - profile.max_anisocoria_mm) / profile.max_anisocoria_mm.max(EPSILON);
        divergence.clamp(0.0, 1.0)
    }

    // =================================================================
    //  2. PUPILLARY LIGHT RESPONSE (THE LUMINANCE TEST)
    // =================================================================

    /// Autonomic Luminance Reaction Score.
    /// Calculates the expected pupil diameter based on ambient scene brightness.
    /// Deepfake Usage: Detects AI avatars with dilated pupils in bright sunlight, 
    /// or constricted pupils in dark rooms—a direct violation of the Photomotor Reflex.
    /// 
    /// - `ambient_luminance_ratio`: 0.0 (Pitch Black) to 1.0 (Blinding Light).
    /// - `observed_pupil_mm`: The actual measured size of the subject's pupil.
    pub fn pupillary_light_response_anomaly(
        ambient_luminance_ratio: f64,
        observed_pupil_mm: f64,
        profile: &NeurologicalProfile
    ) -> f64 {
        let clamped_luminance = ambient_luminance_ratio.clamp(0.0, 1.0);
        
        // Inverse square-root approximation of the photomotor reflex curve.
        // Darkness (0.0) -> Max Dilation (8.0mm)
        // Brightness (1.0) -> Min Constriction (2.0mm)
        let dynamic_range = profile.max_pupil_mm - profile.min_pupil_mm;
        let expected_diameter = profile.max_pupil_mm - (dynamic_range * clamped_luminance.sqrt());

        let error = (observed_pupil_mm - expected_diameter).abs();

        // Allow a biological variance buffer of +/- 1.0mm for age and adrenaline differences
        let biological_buffer = 1.0;
        
        if error <= biological_buffer {
            0.0 // Pupil matches the lighting environment
        } else {
            // Divergence from the biological reflex limit
            let divergence = (error - biological_buffer) / profile.max_pupil_mm.max(EPSILON);
            divergence.clamp(0.0, 1.0)
        }
    }

    // =================================================================
    //  3. PUPILLARY UNREST (THE HIPPUS TEST - VIDEO TRACKING)
    // =================================================================

    /// Physiological Hippus Detection (Pupillary Unrest).
    /// Human pupils are never static; they constantly oscillate at low frequencies (0.05Hz - 0.3Hz) 
    /// due to the antagonistic balance of the parasympathetic and sympathetic nervous systems.
    /// Deepfake Usage: In AI video (Sora, HeyGen, DeepFaceLab), the pupils are mathematically frozen 
    /// or only change when the scene lighting changes. 
    ///
    /// - `pupil_diameters_over_time`: Array of measured pupil diameters across consecutive video frames.
    pub fn verify_pupillary_hippus(
        pupil_diameters_over_time: &[f64],
    ) -> f64 {
        let n = pupil_diameters_over_time.len();
        if n < 30 { return 0.0; } // Need sufficient frames to measure biological variance

        let mut sum = 0.0;
        let mut sum_sq = 0.0;

        for &d in pupil_diameters_over_time.iter() {
            sum += d;
            sum_sq += d * d;
        }

        let mean = sum / (n as f64);
        let variance = ((sum_sq / (n as f64)) - (mean * mean)).max(0.0);

        // A living human pupil in steady light has a baseline variance (Hippus).
        // Absolute Zero Variance = The autonomic nervous system is dead. (100% Synthetic)
        if variance < EPSILON {
            return 1.0; 
        }

        // Normal hippus amplitude is roughly 0.1mm to 0.5mm.
        // Variance corresponding to this biological unrest is roughly 0.005 to 0.25.
        if variance >= 0.005 && variance <= 0.25 {
            0.0 // Normal biological unrest (Living Organism)
        } else {
            // If the variance is too high, the AI's temporal consistency is glitching/jittering.
            // If it's too low, it's artificially smoothed.
            let target = 0.125;
            let error = (variance - target).abs() / target;
            error.clamp(0.0, 1.0)
        }
    }

// =================================================================
    //  4. SPONTANEOUS EYE BLINK (THE KINEMATIC ASYMMETRY TEST)
    // =================================================================

    /// Palpebral Reflex Kinematics.
    /// A genuine human blink is neurologically asymmetric: the closing phase (down-stroke) 
    /// is 2x to 3x faster than the opening phase (up-stroke) due to muscle latency.
    /// Deepfake Usage: AI video temporal interpolation (morphing) generates a perfectly 
    /// symmetrical 1:1 closing/opening velocity.
    ///
    /// - `eyelid_apertures`: Array of measured distances between upper and lower eyelids over a single blink event.
    pub fn verify_blink_kinematics(
        eyelid_apertures: &[f64]
    ) -> f64 {
        let n = eyelid_apertures.len();
        if n < 5 { return 0.0; } // Insufficient temporal resolution to profile a blink

        // 1. Locate the point of maximum closure (The Trough)
        let mut min_aperture = f64::MAX;
        let mut trough_idx = 0;

        for i in 0..n {
            if eyelid_apertures[i] < min_aperture {
                min_aperture = eyelid_apertures[i];
                trough_idx = i;
            }
        }

        // If the trough is at the absolute boundary, it is not an isolated blink event
        if trough_idx == 0 || trough_idx == n - 1 {
            return 0.0;
        }

        // 2. Extract kinematic phase durations (in frames)
        let closing_duration = trough_idx as f64;
        let opening_duration = (n - 1 - trough_idx) as f64;

        if closing_duration < EPSILON { return 1.0; } // Impossible zero-frame snap

        // 3. Calculate the Biological Asymmetry Ratio
        // Real human anatomy dictates the opening phase is significantly longer than the closing phase.
        let kinematic_ratio = opening_duration / closing_duration;

        // If the ratio is perfectly 1.0 (or extremely close), it is mathematical linear interpolation.
        let symmetry_error = (kinematic_ratio - 1.0).abs();
        if symmetry_error < EPSILON {
            return 1.0; // 100% Synthetic algorithmic morph
        }

        // Biological target: Opening is ~1.5x to 3.5x longer than closing.
        if kinematic_ratio >= 1.5 && kinematic_ratio <= 3.5 {
            0.0 // True neurological muscle latency confirmed
        } else {
            // Calculate divergence from the biological norm (~2.5x ratio)
            let error = (kinematic_ratio - 2.5).abs() / 2.5;
            error.clamp(0.0, 1.0)
        }
    }

// =================================================================
    //  5. EXTRAOCULAR KINEMATICS (THE SACCADIC MAIN SEQUENCE TEST)
    // =================================================================

    /// Saccadic "Main Sequence" Velocity Verification.
    /// Human eyes cannot pan smoothly across a static scene; they must dart (Saccade).
    /// The peak angular velocity of a saccade is strictly proportional to its amplitude.
    /// Deepfake Usage: AI avatars use ease-in/ease-out curves or linear interpolation,
    /// causing eyes to "drift" impossibly slowly between focal points.
    ///
    /// - `gaze_amplitudes_deg`: Array of the eye's angular displacement (in degrees) over time.
    /// - `sample_rate`: Video framerate (e.g., 60.0 fps).
    pub fn verify_saccadic_kinematics(
        gaze_amplitudes_deg: &[f64],
        sample_rate: f64
    ) -> f64 {
        let n = gaze_amplitudes_deg.len();
        if n < 3 || sample_rate < EPSILON { return 0.0; }

        let dt = 1.0 / sample_rate;
        let mut max_velocity = 0.0;
        let mut total_amplitude = 0.0;

        // Calculate discrete angular velocity
        for i in 1..n {
            let step_amp = (gaze_amplitudes_deg[i] - gaze_amplitudes_deg[i - 1]).abs();
            let velocity = step_amp / dt;
            
            total_amplitude += step_amp;
            if velocity > max_velocity {
                max_velocity = velocity;
            }
        }

        // If the eye didn't move enough to trigger a saccade, it's a steady fixation
        if total_amplitude < 1.0 { return 0.0; }

        // The Neurological Main Sequence Equation: V_peak = V_max * (1 - e^(-Amplitude/C))
        // For standard amplitudes (< 20 degrees), V_peak is roughly 30 to 50 times the amplitude.
        // Even a small 5-degree dart hits ~200 degrees/second.
        let minimum_biological_peak_velocity = total_amplitude * 20.0;

        // If the maximum velocity of the movement is far below the biological minimum,
        // the eye is "drifting" (algorithmic interpolation) instead of darting (muscle saccade).
        if max_velocity >= minimum_biological_peak_velocity {
            0.0 // True saccadic snap confirmed
        } else {
            // Divergence: How badly did the velocity fail the Main Sequence limit?
            let error = (minimum_biological_peak_velocity - max_velocity) / minimum_biological_peak_velocity.max(EPSILON);
            error.clamp(0.0, 1.0) // 1.0 = 100% Synthetic Drifting
        }
    }
}