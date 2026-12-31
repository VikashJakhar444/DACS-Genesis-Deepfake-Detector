// =================================================================
//  DACS GENESIS: BIOLOGY MODULE 4 - KINESIOLOGY (MOTOR CONTROL)
// =================================================================
//  Version: 1.0.0 (5x Verified)
//  Purpose: Simulates Human Motor Control and Minimum Jerk Trajectories.
//  Forensics: Detects robotic mouse movements, forged signatures, and deepfake limbs.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;

pub struct Kinesiology;

impl Kinesiology {
    // =================================================================
    //  1. VELOCITY PROFILE (THE BELL CURVE TEST)
    // =================================================================

    /// Log-Normal Velocity Profile Verification.
    /// Biological movements (e.g., a signature stroke or mouse swipe) follow a 
    /// bell-shaped velocity curve. They accelerate, peak, and decelerate.
    /// Deepfake Usage: Bot scripts often use constant velocity (Linear) or 
    /// perfect sine waves, which fail the asymmetric bell curve test.
    ///
    /// - `velocities`: Array of scalar velocities over the movement duration.
    pub fn verify_lognormal_velocity(velocities: &[f64]) -> f64 {
        let n = velocities.len();
        if n < 10 { return 0.0; } // Movement too short to profile

        let mut max_v = 0.0;
        let mut min_v = f64::MAX;
        let mut sum_v = 0.0;

        for &v in velocities.iter() {
            if v > max_v { max_v = v; }
            if v < min_v { min_v = v; }
            sum_v += v;
        }

        if max_v < EPSILON { return 1.0; } // No movement (Static)

        // 1. Check for Robotic Constant Velocity (The Boxcar Profile)
        // If the velocity is constant, the variance is near zero.
        let mean_v = sum_v / (n as f64);
        let mut sum_sq_diff = 0.0;
        for &v in velocities.iter() {
            sum_sq_diff += (v - mean_v).powi(2);
        }
        let variance = sum_sq_diff / (n as f64);
        
        // Bots moving at constant speed have Variance ~ 0.0
        if variance < EPSILON * 100.0 {
            return 1.0; // 100% Synthetic (Robotic Linear Interpolation)
        }

        // 2. Check for Biological Bell Shape (Kurtosis check simplified)
        // A real movement starts near 0, peaks, and ends near 0.
        // The average velocity should be roughly 50-60% of the peak velocity.
        // A Boxcar profile (Bot) has Average ~= Peak.
        
        let peak_ratio = mean_v / max_v;

        // Biological range: 0.35 to 0.65 (Bell curve shape)
        // Bot range: > 0.85 (Flat top)
        if peak_ratio > 0.85 {
            return 1.0; // Synthetic (Constant Speed)
        }

        0.0 // Consistent with biological muscle acceleration
    }

    // =================================================================
    //  2. TRAJECTORY SMOOTHNESS (THE MINIMUM JERK TEST)
    // =================================================================

    /// Minimum Jerk Optimization Score.
    /// The Central Nervous System optimizes hand/limb movements to minimize the
    /// rate of change of acceleration (Jerk).
    /// Deepfake Usage: "Jittery" AI movements have massive jerk. 
    /// "Smoothed" AI movements have unnaturally low, mathematically perfect jerk.
    ///
    /// - `positions`: Vector of (x, y) coordinates representing the path.
    /// - `sample_rate`: Sampling frequency of the path.
    pub fn verify_trajectory_jerk(
        positions: &[(f64, f64)],
        sample_rate: f64
    ) -> f64 {
        let n = positions.len();
        if n < 4 || sample_rate < EPSILON { return 0.0; }

        let dt = 1.0 / sample_rate;
        let dt_3 = dt.powi(3);

        let mut total_jerk_cost = 0.0;

        // Calculate 3rd Derivative (Jerk) using finite differences
        // Jerk ~ (x[i+2] - 3x[i+1] + 3x[i] - x[i-1]) / dt^3
        for i in 1..(n - 2) {
            let (x0, y0) = positions[i - 1];
            let (x1, y1) = positions[i];
            let (x2, y2) = positions[i + 1];
            let (x3, y3) = positions[i + 2];

            let jerk_x = (x3 - 3.0 * x2 + 3.0 * x1 - x0) / dt_3;
            let jerk_y = (y3 - 3.0 * y2 + 3.0 * y1 - y0) / dt_3;

            // Cost function: J = ∫ |jerk|^2 dt
            total_jerk_cost += jerk_x.powi(2) + jerk_y.powi(2);
        }

        // Normalize cost by distance (longer paths have more jerk naturally)
        // This is a simplified normalized jerk metric.
        let normalized_jerk = total_jerk_cost / (n as f64).max(1.0);

        // 1. The Trap: The Perfect Spline (AI)
        // Pure math splines have extremely low, uniform jerk cost.
        if normalized_jerk < EPSILON {
            return 1.0; // 100% Synthetic (Perfect Math)
        }

        // 2. The Trap: The Jittery GAN (AI)
        // Unstable AI generation creates massive jerk spikes.
        // We set a high "biological maximum" threshold (heuristic).
        let biological_max_jerk = 1_000_000.0; // Context-dependent, set high for safety

        if normalized_jerk > biological_max_jerk {
             let error = (normalized_jerk - biological_max_jerk) / biological_max_jerk;
             return error.clamp(0.0, 1.0);
        }

        0.0 // Biologically valid movement
    }

    // =================================================================
    //  3. PHYSIOLOGICAL TREMOR (THE 8-12Hz & CARDIO SWAY TEST)
    // =================================================================

    /// Alpha Motor Neuron Tremor & Cardiovascular Coupling Verification.
    /// OMEGA PATCH 3: Elite Stability Protection.
    /// Distinguishes between:
    /// 1. "Perfect Spline" (AI) -> No Tremor, No Sway.
    /// 2. "Normal Human" -> 8-12Hz Physiological Tremor.
    /// 3. "Elite Professional" (Surgeon/Sniper) -> Suppressed Tremor, but visible 1-2Hz Cardiovascular Sway.
    ///
    /// - `positions`: Vector of (x, y) coordinates.
    /// - `sample_rate`: Sampling frequency (must be > 25Hz).
    pub fn verify_physiological_tremor(
        positions: &[(f64, f64)],
        sample_rate: f64
    ) -> f64 {
        let n = positions.len();
        if n < 32 || sample_rate < 25.0 { return 0.0; } 

        // 1. Extract Displacement Signal (Distance from smooth path)
        let mut jitter_signal = Vec::with_capacity(n);
        let window_size = 5; // Small window to isolate micro-movements
        
        for i in 0..n {
            let start = i.saturating_sub(window_size / 2);
            let end = (i + window_size / 2).min(n - 1);
            let mut sum_x = 0.0;
            let mut sum_y = 0.0;
            let count = (end - start + 1) as f64;
            
            for j in start..=end {
                sum_x += positions[j].0;
                sum_y += positions[j].1;
            }
            
            let smooth_x = sum_x / count;
            let smooth_y = sum_y / count;
            
            let dx = positions[i].0 - smooth_x;
            let dy = positions[i].1 - smooth_y;
            // Euclidean distance from the "ideal" smooth path
            jitter_signal.push((dx.powi(2) + dy.powi(2)).sqrt());
        }

        // 2. Frequency Analysis (Zero-Crossing Estimation)
        // We calculate the dominant frequency of the deviation.
        let mut mean_jitter = 0.0;
        for &j in jitter_signal.iter() { mean_jitter += j; }
        mean_jitter /= n as f64;

        if mean_jitter < EPSILON { return 1.0; } // Zero deviation = Perfect Spline (AI)

        let mut zero_crossings = 0;
        for i in 1..n {
            if (jitter_signal[i] > mean_jitter && jitter_signal[i-1] <= mean_jitter) ||
               (jitter_signal[i] < mean_jitter && jitter_signal[i-1] >= mean_jitter) {
                zero_crossings += 1;
            }
        }

        let duration = n as f64 / sample_rate;
        let frequency_est = (zero_crossings as f64 / 2.0) / duration;

        // 3. The Trap: The Perfect Spline (AI)
        // If frequency is < 0.5Hz, it is not biological noise; it's drift or math.
        if frequency_est < 0.5 {
            return 1.0; // 100% Synthetic (Dead Hand)
        }

        // 4. The Trap: The Random Noise Generator (Bot)
        if frequency_est > 20.0 {
             return 1.0; // Synthetic White Noise
        }

        // 5. Biological Validation (Multi-Band)
        // Band A: Cardiovascular Sway (0.8Hz - 2.5Hz) -> Elite Human / Surgeon
        // Band B: Physiological Tremor (4.0Hz - 15.0Hz) -> Normal Human
        
        if (frequency_est >= 0.8 && frequency_est <= 2.5) || 
           (frequency_est >= 4.0 && frequency_est <= 15.0) {
            0.0 // Biologically valid (either Heart or Muscle driven)
        } else {
            // Frequency is in the "Uncanny Valley" (e.g., 3Hz or 18Hz)
            // Not consistent with known biological motor drivers.
            let dist_cardio = (frequency_est - 1.5).abs();
            let dist_tremor = (frequency_est - 10.0).abs();
            let min_dist = dist_cardio.min(dist_tremor);
            
            let error = min_dist / 10.0;
            error.clamp(0.0, 1.0)
        }
    }
    
// =================================================================
    //  4. VELOCITY-CURVATURE COUPLING (THE TWO-THIRDS POWER LAW)
    // =================================================================

    /// Two-Thirds Power Law Verification.
    /// Biological motion is constrained by a strict relationship between velocity
    /// and curvature. We slow down when turning.
    /// Relationship: V = K * (Radius_of_Curvature)^(1/3)
    /// Deepfake Usage: AI trajectories and robotic scripts often maintain constant 
    /// velocity regardless of path curvature, or violate the 1/3 power exponent.
    ///
    /// - `positions`: Path coordinates.
    /// - `velocities`: Scalar velocity at each point.
    pub fn verify_velocity_curvature_power_law(
        positions: &[(f64, f64)],
        velocities: &[f64]
    ) -> f64 {
        let n = positions.len();
        if n < 10 { return 0.0; }

        let mut log_radius = Vec::with_capacity(n);
        let mut log_velocity = Vec::with_capacity(n);

        // Calculate Radius of Curvature (R) at each point
        // R = |(1 + y'^2)^(3/2) / y''| (Simplified for discrete data)
        // Here we use the circumcircle of 3 points approximation.
        
        for i in 1..(n - 1) {
            let (x1, y1) = positions[i - 1];
            let (x2, y2) = positions[i];
            let (x3, y3) = positions[i + 1];

            // Calculate Area of triangle to find Curvature (K = 4*Area / |d1*d2*d3|)
            let area = 0.5 * (x1*(y2 - y3) + x2*(y3 - y1) + x3*(y1 - y2)).abs();
            let d1 = ((x1-x2).powi(2) + (y1-y2).powi(2)).sqrt();
            let d2 = ((x2-x3).powi(2) + (y2-y3).powi(2)).sqrt();
            let d3 = ((x3-x1).powi(2) + (y3-y1).powi(2)).sqrt();

            if area > EPSILON && d1 > EPSILON && d2 > EPSILON && d3 > EPSILON {
                let curvature = (4.0 * area) / (d1 * d2 * d3);
                let radius = 1.0 / curvature;
                
                // Filter out straight lines (infinite radius) and stops (zero velocity)
                if radius < 1000.0 && velocities[i] > EPSILON {
                    log_radius.push(radius.ln());
                    log_velocity.push(velocities[i].ln());
                }
            }
        }

        if log_radius.len() < 5 { return 0.0; } // Insufficient curved data

        // Perform Linear Regression on Log-Log data: ln(V) = ln(K) + beta * ln(R)
        // Theoretical Beta for biological motion is ~0.33 (1/3).
        
        let count = log_radius.len() as f64;
        let mut sum_r = 0.0;
        let mut sum_v = 0.0;
        let mut sum_rv = 0.0;
        let mut sum_rr = 0.0;

        for i in 0..log_radius.len() {
            sum_r += log_radius[i];
            sum_v += log_velocity[i];
            sum_rv += log_radius[i] * log_velocity[i];
            sum_rr += log_radius[i] * log_radius[i];
        }

        let denom = count * sum_rr - sum_r * sum_r;
        let slope_beta = if denom.abs() > EPSILON { (count * sum_rv - sum_r * sum_v) / denom } else { 0.0 };

        // 1. The Trap: Velocity Independence (Bot)
        // If speed doesn't change with curvature, slope ~ 0.0
        if slope_beta.abs() < 0.1 {
            return 1.0; // 100% Synthetic (Constant Velocity Turn)
        }

        // 2. The Trap: Hyper-Agile (AI)
        // If slope > 0.6, the agent accelerates into turns (Physically impossible)
        if slope_beta > 0.6 {
            return 1.0; 
        }

        // Biological Range: Beta is typically 0.33, allowing 0.2 to 0.5 variance.
        if slope_beta >= 0.2 && slope_beta <= 0.5 {
            0.0 // True Power Law compliance
        } else {
            // Divergence from the 1/3 Law
            let error = (slope_beta - 0.33).abs() / 0.33;
            error.clamp(0.0, 1.0)
        }
    }
}
