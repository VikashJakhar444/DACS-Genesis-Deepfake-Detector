// =================================================================
//  DACS GENESIS: PHYSICS MODULE 1 - RIGID BODY DYNAMICS
// =================================================================
//  Version: 1.0.2 (Omega Patched: Forced Tensor Symmetrization)
//  Purpose: Simulates Mass, Inertia, and Newtonian Motion.
//  Forensics: Detects AI video anomalies (impossible momentum/gravity).
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::geometry::{Vec3, Quat, Mat4};
use crate::math::constants::{STANDARD_GRAVITY, EPSILON};

/// Represents a physical object in 3D space with mass and boundaries.
#[derive(Clone, Debug)]
#[repr(C)]
pub struct RigidBody {
    // --- LINEAR PROPERTIES ---
    pub mass: f64,
    pub inv_mass: f64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub force_accumulator: Vec3,

    // --- ANGULAR PROPERTIES ---
    pub orientation: Quat,
    pub angular_velocity: Vec3,
    pub torque_accumulator: Vec3,
    pub local_inertia_tensor: Mat4,
    pub local_inv_inertia_tensor: Mat4,
    pub global_inv_inertia_tensor: Mat4, 
}

impl RigidBody {
    /// Initializes a new Rigid Body.
    pub fn new(mass: f64, local_inertia_tensor: Mat4, position: Vec3, orientation: Quat) -> Self {
        let inv_mass = if mass < EPSILON { 0.0 } else { 1.0 / mass };
        let local_inv_inertia_tensor = if mass < EPSILON { 
            Mat4::identity() 
        } else { 
            local_inertia_tensor.inverse() 
        };

        Self {
            mass,
            inv_mass,
            position,
            velocity: Vec3::ZERO,
            force_accumulator: Vec3::ZERO,
            orientation,
            angular_velocity: Vec3::ZERO,
            torque_accumulator: Vec3::ZERO,
            local_inertia_tensor,
            local_inv_inertia_tensor,
            global_inv_inertia_tensor: local_inv_inertia_tensor,
        }
    }

    #[inline]
    pub fn apply_force(&mut self, force: Vec3) {
        self.force_accumulator = self.force_accumulator + force;
    }

    #[inline]
    pub fn apply_torque(&mut self, torque: Vec3) {
        self.torque_accumulator = self.torque_accumulator + torque;
    }

    pub fn apply_force_at_point(&mut self, force: Vec3, point: Vec3) {
        self.apply_force(force);
        let center_of_mass_to_point = point - self.position;
        self.apply_torque(center_of_mass_to_point.cross(force));
    }

    #[inline]
    pub fn apply_gravity(&mut self) {
        if self.inv_mass > EPSILON {
            let gravity_force = Vec3::new(0.0, -STANDARD_GRAVITY * self.mass, 0.0);
            self.apply_force(gravity_force);
        }
    }

    /// Integrates the physics state forward by Delta Time (dt) using Semi-Implicit Euler.
    pub fn integrate(&mut self, dt: f64) {
        if self.inv_mass <= EPSILON { return; } 

        // 1. Linear Integration: v(t+dt) = v(t) + (F/m)*dt
        let linear_acceleration = self.force_accumulator * self.inv_mass;
        self.velocity = self.velocity + (linear_acceleration * dt);
        self.position = self.position + (self.velocity * dt);

        // OMEGA PATCH 1.1: Pre-emptive Quaternion Renormalization to maintain SO(3)
        let mut q_norm = (self.orientation.x*self.orientation.x + 
                          self.orientation.y*self.orientation.y + 
                          self.orientation.z*self.orientation.z + 
                          self.orientation.w*self.orientation.w).sqrt();
        
        if q_norm < EPSILON {
            self.orientation = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
            q_norm = 1.0;
        }
        
        self.orientation.x /= q_norm;
        self.orientation.y /= q_norm;
        self.orientation.z /= q_norm;
        self.orientation.w /= q_norm;

        // 2. World-Space Inertia Tensors (I_world = R * I_local * R^T)
        let r_mat = Mat4::from_quat(self.orientation);
        let r_mat_t = r_mat.transpose();
        
        let mut global_inertia_tensor = r_mat * self.local_inertia_tensor * r_mat_t;
        self.global_inv_inertia_tensor = r_mat * self.local_inv_inertia_tensor * r_mat_t;

        // OMEGA PATCH 1.2: Forced Tensor Symmetrization to kill phantom torque
        // Column-Major Pairs: (1,4), (2,8), (6,9)
        let i_mean_1_4 = (global_inertia_tensor.data[1] + global_inertia_tensor.data[4]) * 0.5;
        global_inertia_tensor.data[1] = i_mean_1_4;
        global_inertia_tensor.data[4] = i_mean_1_4;

        let i_mean_2_8 = (global_inertia_tensor.data[2] + global_inertia_tensor.data[8]) * 0.5;
        global_inertia_tensor.data[2] = i_mean_2_8;
        global_inertia_tensor.data[8] = i_mean_2_8;

        let i_mean_6_9 = (global_inertia_tensor.data[6] + global_inertia_tensor.data[9]) * 0.5;
        global_inertia_tensor.data[6] = i_mean_6_9;
        global_inertia_tensor.data[9] = i_mean_6_9;

        // Repeat for Inverse Tensor
        let inv_mean_1_4 = (self.global_inv_inertia_tensor.data[1] + self.global_inv_inertia_tensor.data[4]) * 0.5;
        self.global_inv_inertia_tensor.data[1] = inv_mean_1_4;
        self.global_inv_inertia_tensor.data[4] = inv_mean_1_4;

        let inv_mean_2_8 = (self.global_inv_inertia_tensor.data[2] + self.global_inv_inertia_tensor.data[8]) * 0.5;
        self.global_inv_inertia_tensor.data[2] = inv_mean_2_8;
        self.global_inv_inertia_tensor.data[8] = inv_mean_2_8;

        let inv_mean_6_9 = (self.global_inv_inertia_tensor.data[6] + self.global_inv_inertia_tensor.data[9]) * 0.5;
        self.global_inv_inertia_tensor.data[6] = inv_mean_6_9;
        self.global_inv_inertia_tensor.data[9] = inv_mean_6_9;

        // 3. Angular Integration: Euler's Rotation Equation in World Space
        let angular_momentum = global_inertia_tensor.transform_point(self.angular_velocity);
        let gyroscopic_torque = self.angular_velocity.cross(angular_momentum);
        let net_torque = self.torque_accumulator - gyroscopic_torque;
        
        let angular_acceleration = self.global_inv_inertia_tensor.transform_point(net_torque);
        self.angular_velocity = self.angular_velocity + (angular_acceleration * dt);

        // 4. Update Orientation Quaternion
        let spin = Quat {
            x: self.angular_velocity.x,
            y: self.angular_velocity.y,
            z: self.angular_velocity.z,
            w: 0.0,
        };
        
        let spin_q = Quat {
            x: spin.w * self.orientation.x + spin.x * self.orientation.w + spin.y * self.orientation.z - spin.z * self.orientation.y,
            y: spin.w * self.orientation.y - spin.x * self.orientation.z + spin.y * self.orientation.w + spin.z * self.orientation.x,
            z: spin.w * self.orientation.z + spin.x * self.orientation.y - spin.y * self.orientation.x + spin.z * self.orientation.w,
            w: spin.w * self.orientation.w - spin.x * self.orientation.x - spin.y * self.orientation.y - spin.z * self.orientation.z,
        };

        self.orientation = Quat {
            x: self.orientation.x + (spin_q.x * 0.5 * dt),
            y: self.orientation.y + (spin_q.y * 0.5 * dt),
            z: self.orientation.z + (spin_q.z * 0.5 * dt),
            w: self.orientation.w + (spin_q.w * 0.5 * dt),
        };

        // 5. Clear Accumulators
        self.force_accumulator = Vec3::ZERO;
        self.torque_accumulator = Vec3::ZERO;
    }

    pub fn kinetic_anomaly_score(&self, observed_position: Vec3, forensic_tolerance: f64) -> f64 {
        let deviation = (self.position - observed_position).len();
        if deviation > forensic_tolerance {
            deviation 
        } else {
            0.0 
        }
    }
}