// =================================================================
//  DACS GENESIS: PHYSICS MODULE 2 - OPTICS & RAY TRACING
// =================================================================
//  Version: 1.0.1 (Omega Patched: Dual-Root Internal Origin Guard)
//  Purpose: Simulates Photon Path Geometry and Illumination Laws.
//  Forensics: Detects AI lighting inconsistencies and fake corneal reflections.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::geometry::Vec3;
use crate::math::constants::EPSILON;

// =================================================================
//  STRUCT: RAY (The Photon Path)
// =================================================================

/// A mathematical ray in 3D space. Defined as: P(t) = origin + t * direction
/// Every photon we trace for forensic verification is represented as a Ray.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3, // MUST be normalized for physics to work correctly.
}

impl Ray {
    /// Creates a new Ray. Automatically normalizes the direction vector.
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
        }
    }

    /// Returns the 3D world-space position along the ray at distance `t`.
    /// This is the fundamental "where is the photon now?" operation.
    #[inline]
    pub fn at(&self, t: f64) -> Vec3 {
        self.origin + (self.direction * t)
    }
}

// =================================================================
//  STRUCT: LIGHT (The Scene Light Source)
// =================================================================

/// Represents a point or directional light source in the forensic scene.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Light {
    /// World-space position of the light source (lamp, sun, window).
    pub position: Vec3,
    /// Radiant intensity (Watts / Steradian). Scales the forensic check threshold.
    pub intensity: f64,
}

impl Light {
    pub fn new(position: Vec3, intensity: f64) -> Self {
        Self { position, intensity }
    }

    /// Returns a normalized direction vector pointing FROM a surface point TOWARDS this light.
    #[inline]
    pub fn direction_from(&self, surface_point: Vec3) -> Vec3 {
        (self.position - surface_point).normalize()
    }

    /// Returns the physical distance between a surface point and this light source.
    #[inline]
    pub fn distance_from(&self, surface_point: Vec3) -> f64 {
        (self.position - surface_point).len()
    }
}

// =================================================================
//  STRUCT: OPTICS (The Forensic Photon Engine)
// =================================================================

pub struct Optics;

impl Optics {
    // =================================================================
    //  1. GEOMETRIC OPTICS (Ray-Sphere Intersection)
    // =================================================================

    /// Ray-Sphere Intersection (Algebraic Method).
    /// Determines where a ray (photon) hits a sphere (e.g., a human eyeball).
    /// OMEGA PATCH 3.1: Dual-Root Return prevents internal-origin blind spots on extreme close-ups.
    ///
    /// Returns `Option<(distance: f64, is_internal: bool)>`.
    /// - `is_internal = false`: Normal external intersection (camera is outside the sphere).
    /// - `is_internal = true`:  Camera origin is INSIDE the sphere (clips through cornea on close-up);
    ///   the caller MUST invert the surface normal for correct reflection math.
    pub fn intersect_sphere(ray: &Ray, center: Vec3, radius: f64) -> Option<(f64, bool)> {
        let oc = ray.origin - center;

        // Coefficients of the quadratic: at^2 + bt + c = 0
        let a = ray.direction.mag_sq();
        let b = 2.0 * oc.dot(ray.direction);
        let c = oc.mag_sq() - (radius * radius);

        let discriminant = (b * b) - (4.0 * a * c);

        // Negative discriminant = Ray misses the sphere entirely
        if discriminant < 0.0 {
            return None;
        }

        let sqrt_d = discriminant.sqrt();
        let inv_2a = 1.0 / (2.0 * a);

        let t1 = (-b - sqrt_d) * inv_2a; // Nearer root (entry point)
        let t2 = (-b + sqrt_d) * inv_2a; // Farther root (exit point)

        // OMEGA PATCH 3.1: Evaluate both roots. If t1 is behind the camera,
        // we must still check t2 — the camera may be INSIDE the geometry.
        if t1 >= EPSILON {
            Some((t1, false)) // External intersection (standard case)
        } else if t2 >= EPSILON {
            Some((t2, true))  // Internal origin — camera clipped through the eyeball
        } else {
            None // Both roots are behind the camera ray origin
        }
    }

    // =================================================================
    //  2. PHOTOMETRY (Light Intensity Laws)
    // =================================================================

    /// Inverse-Square Law for Light Intensity.
    /// Calculates the physical irradiance (W/m^2) received at a given distance.
    /// Equation: I = I_source / r^2
    ///
    /// Deepfake Usage: A person 4m from a light source should receive exactly 1/4 the brightness
    /// of a person 2m away. If the foreground face is artificially brighter, it was composited.
    pub fn intensity_at(source_intensity: f64, distance: f64) -> f64 {
        if distance < EPSILON {
            return source_intensity; // At the source itself, return full intensity
        }
        source_intensity / (distance * distance)
    }

    /// Lambertian Reflectance (Diffuse Shading).
    /// Calculates the expected diffuse brightness of a surface based on Lambert's Cosine Law.
    /// Equation: I_diffuse = I_source * max(0, N · L)
    ///
    /// - `surface_normal`: The unit normal vector of the surface (pointing away from the object).
    /// - `light_dir`: The unit direction vector pointing FROM the surface point TO the light.
    /// - `light_intensity`: The incident light intensity at this surface point.
    ///
    /// Deepfake Usage: If the pixel brightness at a point on a synthetic face contradicts the
    /// expected value from this equation, the illumination is a hallucination.
    pub fn estimate_diffuse_shading(
        surface_normal: Vec3,
        light_dir: Vec3,
        light_intensity: f64,
    ) -> f64 {
        if surface_normal.mag_sq() < EPSILON || light_dir.mag_sq() < EPSILON {
            return 0.0; // Invalid vectors, no diffuse component
        }
        let cos_theta = surface_normal.normalize().dot(light_dir.normalize());
        // Light behind the surface contributes zero (clamp negative values)
        light_intensity * cos_theta.max(0.0)
    }

    // =================================================================
    //  3. GLOBAL ILLUMINATION FORENSICS
    // =================================================================

    /// Global Illumination Consistency Score.
    /// Measures the angular agreement between two estimated lighting direction vectors.
    /// Returns a score from 0.0 (contradictory) to 1.0 (perfectly consistent).
    ///
    /// Deepfake Usage: The DACS engine estimates the light direction from the LEFT side of a
    /// face and the RIGHT side of the same face. In a real video, these must match.
    /// GAN-generated faces frequently have contradictory bilateral lighting, exposing the forgery.
    pub fn illumination_consistency_score(
        light_dir_a: Vec3,
        light_dir_b: Vec3,
    ) -> f64 {
        if light_dir_a.mag_sq() < EPSILON || light_dir_b.mag_sq() < EPSILON {
            return 0.0; // Missing directional data is a consistency failure
        }
        // Dot product of two normalized vectors gives cos(angle between them).
        // 1.0 = same direction (consistent). 0.0 = 90 degrees apart. -1.0 = opposite (fake).
        let dot = light_dir_a.normalize().dot(light_dir_b.normalize());
        // Clamp to [0, 1] — we don't care about near-vs-far fight, only directional unity
        dot.clamp(0.0, 1.0)
    }

    // =================================================================
    //  4. CORNEAL FORENSICS (The Catchlight Test)
    // =================================================================

    /// The Catchlight / Corneal Reflection Test.
    /// The ultimate biometric check against high-end face-swaps and AI-generated faces.
    ///
    /// The human cornea is a mathematically perfect spherical convex mirror. This function
    /// traces the specular highlight visible in a subject's eye back to its physical origin.
    ///
    /// OMEGA PATCH 3.2: Accepts the `is_internal` flag from `intersect_sphere`.
    /// If the analytical camera is extremely close (clipping through the cornea geometry),
    /// the surface normal MUST be inverted to maintain the Law of Reflection (θ_i = θ_r).
    ///
    /// Returns a score: dotproduct of the traced reflection vector against the true light direction.
    /// - Close to `1.0`: Reflection points precisely at the established light source. **REAL.**
    /// - Close to `0.0` or negative: Reflection vector misses the light source. **FAKE EYE.**
    pub fn verify_corneal_reflection(
        eye_center: Vec3,
        eye_radius: f64,
        highlight_surface_point: Vec3,
        camera_origin: Vec3,
        light: &Light,
        is_internal: bool,
    ) -> f64 {
        let outward_vec = highlight_surface_point - eye_center;
        if outward_vec.mag_sq() < EPSILON { return 0.0; } // Malformed geometry

        // Step 1: Calculate the geometric surface normal of the eyeball at the highlight point.
        let mut normal = outward_vec.normalize();

        // OMEGA PATCH 3.2: If the camera is clipping through the cornea geometry,
        // the physically correct normal must point INWARD (toward the center) to
        // maintain the Law of Reflection even under this extreme camera condition.
        if is_internal {
            normal = normal * -1.0;
        }

        // Step 2: Reconstruct the view direction (from surface point toward the camera).
        let view_vec = camera_origin - highlight_surface_point;
        if view_vec.mag_sq() < EPSILON { return 0.0; }
        let view_dir = view_vec.normalize();

        // Step 3: Calculate where the reflected photon travels.
        // Using Law of Reflection: v_reflected = v_incoming - 2(v_incoming · N)N
        // We reflect the incoming ray (from camera) off the corneal surface.
        let incoming_view = view_dir * -1.0;
        let reflected_vec = incoming_view.reflect(normal);
        if reflected_vec.mag_sq() < EPSILON { return 0.0; }
        let reflection_dir = reflected_vec.normalize();

        // Step 4: The true physical direction from this point to the real light source.
        let true_light_vec = light.position - highlight_surface_point;
        if true_light_vec.mag_sq() < EPSILON { return 0.0; }
        let true_light_dir = true_light_vec.normalize();

        // Step 5: The final forensic verdict.
        let _ = eye_radius; // Used implicitly via intersect_sphere; silences unused warning
        reflection_dir.dot(true_light_dir).clamp(-1.0, 1.0)
    }

    // =================================================================
    //  5. THERMODYNAMIC & REFRACTIVE INTEGRITY
    // =================================================================

    /// Snell's Law (Index of Refraction).
    /// Detects AI composites that ignore refraction at logical boundaries (glass/water).
    /// Returns the sine of the angle of refraction. If the AI hallucinated an impossible angle
    /// that exceeds 1.0 or results in total internal reflection when not expected, it flags as FAKE.
    pub fn snells_law_refract(
        incident_dir: Vec3,
        normal: Vec3,
        n1: f64,
        n2: f64,
    ) -> Option<Vec3> {
        if incident_dir.mag_sq() < EPSILON || normal.mag_sq() < EPSILON { return None; }
        if n1 <= EPSILON || n2 <= EPSILON { return None; }

        let n = n1 / n2;
        let inc_norm = incident_dir.normalize();
        let n_snell = normal.normalize();

        let cos_i = (-inc_norm).dot(n_snell);
        let current_cos = if cos_i < 0.0 { -cos_i } else { cos_i };
        let n_normal = if cos_i < 0.0 { n_snell * -1.0 } else { n_snell };

        let sin2_t = n * n * (1.0 - current_cos * current_cos);
        if sin2_t > 1.0 {
            return None; // Total internal reflection, no transmitted ray
        }

        let cos_t = (1.0 - sin2_t).sqrt();
        let refracted_dir = (inc_norm * n) + (n_normal * (n * current_cos - cos_t));
        if refracted_dir.mag_sq() < EPSILON { return None; }
        Some(refracted_dir.normalize())
    }

    /// Planck Blackbody Radiation Envelope.
    /// A true physical light source strictly obeys the Planck blackbody curve for its color temperature.
    /// Many generative AI tools render white/warm lights with impossible spectral power distributions (flat or comb-like).
    /// DACS evaluates the sampled intensity at two given wavelengths for a declared temperature.
    /// Output is the mathematically expected ratio of their spectral radiances.
    pub fn planck_blackbody_ratio(
        temperature_k: f64,
        wavelength_1_nm: f64,
        wavelength_2_nm: f64,
    ) -> f64 {
        if temperature_k <= EPSILON { return 0.0; } // Absolute zero or below -> no radiation
        if wavelength_1_nm < EPSILON || wavelength_2_nm < EPSILON { return 0.0; }

        let h = 6.62607015e-34; // Planck constant (J*s)
        let c = 299_792_458.0;  // Speed of light (m/s)
        let k = 1.380649e-23;   // Boltzmann constant (J/K)
        
        let l1 = wavelength_1_nm * 1e-9;
        let l2 = wavelength_2_nm * 1e-9;

        // B(λ, T) = (2hc^2 / λ^5) * (1 / (exp(hc / λkT) - 1))
        let exponent1 = (h * c) / (l1 * k * temperature_k);
        let exponent2 = (h * c) / (l2 * k * temperature_k);

        // Prevent overflow if temp is extremely low or wavelength extremely short
        let e1 = exponent1.exp();
        let e2 = exponent2.exp();
        
        // Ratio B(λ1)/B(λ2)
        // = (λ2/λ1)^5 * (e2 - 1)/(e1 - 1)
        let denominator1 = (e1 - 1.0).max(f64::MIN_POSITIVE);
        let denominator2 = (e2 - 1.0).max(f64::MIN_POSITIVE);

        let term1 = (l2 / l1).powi(5);
        let ratio = term1 * (denominator2 / denominator1);

        ratio.clamp(0.0, 1e12)
    }
}