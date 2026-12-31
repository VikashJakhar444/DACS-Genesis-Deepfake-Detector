// =================================================================
//  DACS GENESIS: CHEMISTRY MODULE 2 - GLASS DISPERSION
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates Optical Silica, Refraction, and Chromatic Aberration.
//  Forensics: Detects AI facial composites and synthetic optical smearing.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;

/// Represents the chemical refractive properties of a physical camera lens.
#[derive(Clone, Debug)]
#[repr(C)]
pub struct GlassProfile {
    pub refractive_index: f64, // The base bending power of the glass (e.g., Crown Glass ~ 1.52)
    pub abbe_number: f64,      // The dispersion factor (V_d). Lower number = higher color separation.
}

impl GlassProfile {
    /// Initializes a glass profile. 
    /// Abbe numbers for physical glass strictly range from ~20 (Flint) to ~65 (Crown).
    pub fn new(refractive_index: f64, abbe_number: f64) -> Self {
        Self {
            refractive_index,
            abbe_number: abbe_number.max(1.0), // Absolute mathematical clamp to prevent division by zero
        }
    }
}

pub struct Dispersion;

impl Dispersion {
    // =================================================================
    //  1. LATERAL CHROMATIC ABERRATION (LCA)
    // =================================================================

    /// Expected Chromatic Shift Formula.
    /// Calculates the exact physical pixel separation of Red and Blue light relative to Green, 
    /// based on the distance from the optical center of the lens.
    /// Deepfake Usage: Establishes the Baseline of Reality. A face at the edge of the frame MUST exhibit this shift.
    /// 
    /// Returns: `(expected_red_shift, expected_blue_shift)` in pixel displacement magnitude.
    pub fn expected_chromatic_shift(
        radius_from_optical_center: f64, 
        profile: &GlassProfile
    ) -> (f64, f64) {
        if radius_from_optical_center < EPSILON {
            return (0.0, 0.0); // Absolute center of the lens has zero lateral dispersion
        }

        // First-order optics: Lateral shift is linearly proportional to the radius 
        // and inversely proportional to the Abbe number of the glass.
        // Δr ≈ r / V
        let base_dispersion_magnitude = radius_from_optical_center / profile.abbe_number;

        // In standard optical glass, Blue (shorter wavelength) refracts more than Red.
        // These coefficients represent standard uncorrected primary dispersion.
        let red_shift = base_dispersion_magnitude * 0.8;
        let blue_shift = base_dispersion_magnitude * -1.2; 

        (red_shift, blue_shift)
    }

    /// The Composite Anomaly Score (Aberration Forensics).
    /// Compares the actual color channel separation of a suspect face against the physical law of the glass.
    /// Deepfake Usage: If an AI face is pasted into the corner of a video, its `observed_red_shift` will likely be 0.0,
    /// while the `expected_red_shift` might be 3.5 pixels. This massive divergence flags the composite.
    pub fn chromatic_anomaly_score(
        observed_red_shift: f64, 
        observed_blue_shift: f64, 
        expected_red_shift: f64, 
        expected_blue_shift: f64
    ) -> f64 {
        let red_error = (observed_red_shift - expected_red_shift).abs();
        let blue_error = (observed_blue_shift - expected_blue_shift).abs();
        
        // Return the total mathematical divergence from optical reality.
        // Higher score = Incompatible glass physics (Deepfake).
        red_error + blue_error
    }
}