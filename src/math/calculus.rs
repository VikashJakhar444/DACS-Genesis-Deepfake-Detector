// =================================================================
//  DACS GENESIS: MODULE 5 - CALCULUS & NUMERICAL METHODS
// =================================================================
//  Version: 1.0.0
//  Purpose: Simulates Continuous Time, Motion, and Intersections.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::constants::EPSILON;
use crate::math::geometry::Vec3;

/// The engine for continuous change and temporal physics.
pub struct Calculus;

impl Calculus {
    // =================================================================
    //  1. DIFFERENTIATION (Rate of Change)
    // =================================================================

    /// Central Difference Method.
    /// Calculates the derivative f'(x) at a given point.
    /// Deepfake Usage: Calculating the exact velocity of a moving pixel to check if it violates inertia.
    pub fn central_difference<F>(f: F, x: f64, h: f64) -> f64 
    where 
        F: Fn(f64) -> f64 
    {
        (f(x + h) - f(x - h)) / (2.0 * h)
    }

    // =================================================================
    //  2. INTEGRATION (Accumulation & Motion)
    // =================================================================
    
    /// Runge-Kutta 4th Order (RK4) for Vector Fields.
    /// The gold standard for Physics Engines. 
    /// Solves differential equations of the form dy/dt = f(t, y).
    /// Far more stable than Euler integration; prevents objects from drifting through walls over long simulations.
    /// - f: The function defining the derivative (e.g., Force/Mass).
    /// - t: Current time.
    /// - y: Current state (Position or Velocity).
    /// - dt: Time step (Delta Time).
    pub fn rk4_step_vec3<F>(f: F, t: f64, y: Vec3, dt: f64) -> Vec3 
    where 
        F: Fn(f64, Vec3) -> Vec3 
    {
        let k1 = f(t, y);
        let k2 = f(t + dt * 0.5, y + k1 * (dt * 0.5));
        let k3 = f(t + dt * 0.5, y + k2 * (dt * 0.5));
        let k4 = f(t + dt, y + k3 * dt);

        y + (k1 + k2 * 2.0 + k3 * 2.0 + k4) * (dt / 6.0)
    }

    /// Simpson's 1/3 Rule for Definite Integrals.
    /// Calculates the Area Under the Curve.
    /// Deepfake Usage: Calculating total energy expended in a motion to see if it exceeds human biological limits.
    pub fn integrate_simpson<F>(f: F, a: f64, b: f64, n: usize) -> f64 
    where 
        F: Fn(f64) -> f64 
    {
        // n must be even
        let n_even = if n % 2 != 0 { n + 1 } else { n };
        let h = (b - a) / (n_even as f64);
        
        let mut sum = f(a) + f(b);
        for i in 1..n_even {
            let x = a + (i as f64) * h;
            if i % 2 == 0 {
                sum += 2.0 * f(x);
            } else {
                sum += 4.0 * f(x);
            }
        }
        sum * h / 3.0
    }

    // =================================================================
    //  3. ROOT FINDING (Collision & Time of Impact)
    // =================================================================

    /// Newton-Raphson Method.
    /// Finds 'x' where f(x) = 0.
    /// Deepfake Usage: Continuous Collision Detection (CCD). Finding the exact microsecond a synthetic shadow hits a surface.
    /// Returns (Estimated Root, Converged Successfully).
    /// OMEGA PATCH 1.2a: Derivative Collapse Guard - prevents NaN from zero-derivative.
    /// OMEGA PATCH 1.2b: Damped step clamp to prevent infinite two-cycle oscillation.
    pub fn newton_raphson<F, DF>(f: F, df: DF, initial_guess: f64, max_iter: usize) -> (f64, bool) 
    where 
        F: Fn(f64) -> f64, 
        DF: Fn(f64) -> f64 
    {
        let mut x = initial_guess;
        for _ in 0..max_iter {
            let fx = f(x);
            if fx.abs() < EPSILON { 
                return (x, true); // Successfully converged
            }
            
            let dfx = df(x);
            // OMEGA PATCH 1.2a: Derivative Collapse Guard
            if dfx.abs() < EPSILON { 
                return (x, false); // Derivative is zero, method fails safely instead of NaN
            }
            
            let delta = fx / dfx;
            // OMEGA PATCH 1.2b: Damped step to prevent infinite two-cycle oscillation
            let damped_delta = delta.clamp(-1.0, 1.0); 
            
            x -= damped_delta;
        }
        (x, false) // Did not converge within max_iter
    }

    // =================================================================
    //  4. ADVANCED DIFFERENTIATION (Acceleration & Multi-Variable)
    // =================================================================

    /// Second Derivative (Central Difference).
    /// Calculates f''(x). 
    /// Deepfake Usage: Extracting exact Acceleration from Position data to verify F=ma.
    pub fn second_derivative<F>(f: F, x: f64, h: f64) -> f64 
    where 
        F: Fn(f64) -> f64 
    {
        (f(x + h) - 2.0 * f(x) + f(x - h)) / (h * h)
    }

    /// The Gradient (Nabla / Del).
    /// Calculates the 3D slope of a scalar field at point (x, y, z).
    /// Deepfake Usage: Finding the direction of fastest temperature change in a thermal simulation, or detecting artificial edge-smoothing in pixels.
    pub fn gradient<F>(f: F, p: Vec3, h: f64) -> Vec3 
    where 
        F: Fn(Vec3) -> f64 
    {
        let dx = (f(Vec3::new(p.x + h, p.y, p.z)) - f(Vec3::new(p.x - h, p.y, p.z))) / (2.0 * h);
        let dy = (f(Vec3::new(p.x, p.y + h, p.z)) - f(Vec3::new(p.x, p.y - h, p.z))) / (2.0 * h);
        let dz = (f(Vec3::new(p.x, p.y, p.z + h)) - f(Vec3::new(p.x, p.y, p.z - h))) / (2.0 * h);
        
        Vec3::new(dx, dy, dz)
    }

    // =================================================================
    //  5. SCALAR INTEGRATION (1D Time Evolution)
    // =================================================================

    /// Runge-Kutta 4th Order (RK4) for Scalar values.
    /// Solves dy/dt = f(t, y) where y is a single number (f64).
    /// Deepfake Usage: Simulating the exponential decay of a synthesized audio echo or biological heat loss.
    pub fn rk4_step_f64<F>(f: F, t: f64, y: f64, dt: f64) -> f64 
    where 
        F: Fn(f64, f64) -> f64 
    {
        let k1 = f(t, y);
        let k2 = f(t + dt * 0.5, y + k1 * (dt * 0.5));
        let k3 = f(t + dt * 0.5, y + k2 * (dt * 0.5));
        let k4 = f(t + dt, y + k3 * dt);

        y + (k1 + k2 * 2.0 + k3 * 2.0 + k4) * (dt / 6.0)
    }

    // =================================================================
    //  DAY-0 PATCH: RED TEAM AUDIT MITIGATIONS
    //  Strike 4: Adaptive Integration (RKF45)
    // =================================================================

    /// Runge-Kutta-Fehlberg (RKF45) Adaptive Step for Vector Fields.
    /// Calculates a 4th-order and 5th-order estimate simultaneously to determine mathematical error.
    /// Deepfake Usage: When a video shows a high-speed collision, RKF45 automatically slows the simulation's `dt` down to the exact microsecond of impact, ensuring the Deepfake cannot hide physics errors between frames.
    /// Returns: (New State `y`, Suggested Next Time Step `dt`).
    pub fn rkf45_step_vec3<F>(f: &F, t: f64, y: Vec3, dt: f64, tolerance: f64) -> (Vec3, f64) 
    where 
        F: Fn(f64, Vec3) -> Vec3 
    {
        // RKF45 Butcher Tableau Constants
        let a21 = 1.0 / 4.0;
        let a31 = 3.0 / 32.0;       let a32 = 9.0 / 32.0;
        let a41 = 1932.0 / 2197.0;  let a42 = -7200.0 / 2197.0; let a43 = 7296.0 / 2197.0;
        let a51 = 439.0 / 216.0;    let a52 = -8.0;             let a53 = 3680.0 / 513.0;   let a54 = -845.0 / 4104.0;
        let a61 = -8.0 / 27.0;      let a62 = 2.0;              let a63 = -3544.0 / 2565.0; let a64 = 1859.0 / 4104.0; let a65 = -11.0 / 40.0;

        // 4th Order Weights
        let b41 = 25.0 / 216.0; let b43 = 1408.0 / 2565.0; let b44 = 2197.0 / 4104.0; let b45 = -1.0 / 5.0;
        
        // 5th Order Weights
        let b51 = 16.0 / 135.0; let b53 = 6656.0 / 12825.0; let b54 = 28561.0 / 56430.0; let b55 = -9.0 / 50.0; let b56 = 2.0 / 55.0;

        // Calculate the 6 intermediate slopes
        let k1 = f(t, y) * dt;
        let k2 = f(t + (1.0/4.0)*dt, y + k1 * a21) * dt;
        let k3 = f(t + (3.0/8.0)*dt, y + k1 * a31 + k2 * a32) * dt;
        let k4 = f(t + (12.0/13.0)*dt, y + k1 * a41 + k2 * a42 + k3 * a43) * dt;
        let k5 = f(t + dt, y + k1 * a51 + k2 * a52 + k3 * a53 + k4 * a54) * dt;
        let k6 = f(t + (1.0/2.0)*dt, y + k1 * a61 + k2 * a62 + k3 * a63 + k4 * a64 + k5 * a65) * dt;

        // 4th order estimate
        let y4 = y + k1 * b41 + k3 * b43 + k4 * b44 + k5 * b45;
        // 5th order estimate
        let y5 = y + k1 * b51 + k3 * b53 + k4 * b54 + k5 * b55 + k6 * b56;

        // Calculate truncation error between the two estimates
        let error_vec = y5 - y4;
        let error = error_vec.len() / dt;

        // Calculate the optimal next time step
        // We use 0.9 as a safety factor to prevent endless oscillation
        let mut dt_next = dt;
        if error > EPSILON {
            let scale = 0.9 * (tolerance / error).powf(0.2);
            // Clamp the change so dt doesn't explode or shrink to literal zero instantly
            let clamped_scale = scale.clamp(0.1, 5.0); 
            dt_next *= clamped_scale;
        } else {
            dt_next *= 2.0; // If error is effectively zero, double the time step to save CPU
        }

        // We accept the 5th order result as the new state for maximum precision
        (y5, dt_next)
    }

    // =================================================================
    //  6. INVERSE OPTIMIZATION (Gradient Descent)
    // =================================================================

    /// Zero-Dependency Gradient Descent Optimizer.
    /// Finds the local minimum of a scalar field f(x, y, z).
    /// Deepfake Usage: Tracing a synthetic image's latent space representation back to 
    /// its noise origin — proving it was algorithmically generated by finding the
    /// exact starting noise vector that minimizes a loss function.
    /// - `p_initial`: Starting point guess.
    /// - `learning_rate`: Step size multiplier.
    /// - `max_iter`: Failsafe iteration limit (Law 5: no infinite loops).
    pub fn gradient_descent<F>(f: &F, p_initial: Vec3, learning_rate: f64, max_iter: usize) -> Vec3
    where
        F: Fn(Vec3) -> f64,
    {
        let mut p = p_initial;
        let h = 1e-5; // Finite difference delta

        for _ in 0..max_iter {
            let grad = Self::gradient(f, p, h);

            // Convergence check — gradient magnitude effectively zero
            if grad.mag_sq() < EPSILON {
                break;
            }

            // Move in the opposite direction of the gradient (downhill)
            p = p - (grad * learning_rate);
        }
        p
    }
}