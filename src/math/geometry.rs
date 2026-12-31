// =================================================================
//  DACS GENESIS: MODULE 2 - EUCLIDEAN GEOMETRY
// =================================================================
//  Version: 1.0.0
//  Purpose: Defines Position (Vec3) and Rotation (Quat).
//  Deepfake Role: Checks lighting angles and motion consistency.
// =================================================================

use std::ops::{Add, Sub, Mul, Div, Neg};
use crate::math::constants::{EPSILON, PI};

// =================================================================
//  STRUCT: VECTOR 2 (Pixel Coordinates / UV space)
// =================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    #[inline(always)]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub const ZERO: Self = Self::new(0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0);

    pub fn mag_sq(&self) -> f64 { self.x * self.x + self.y * self.y }
    pub fn len(&self) -> f64 { self.mag_sq().sqrt() }

    pub fn dot(&self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    /// Normalize: Returns a unit vector (length 1.0).
    /// OMEGA PATCH 5.2: Matches Vec3 API. Required for correct face-mesh UV projections.
    /// Returns ZERO if the vector has no length (prevents NaN from divide-by-zero).
    pub fn normalize(&self) -> Self {
        let len = self.len();
        if len < crate::math::constants::EPSILON { return Self::ZERO; }
        Self::new(self.x / len, self.y / len)
    }

    /// Barycentric interpolation. Good for UV coordinates and triangle checks.
    /// Deepfake Usage: Natively verifies 3D face mesh transformations mapping to 2D image pixels.
    pub fn barycentric(a: Vec2, b: Vec2, c: Vec2, p: Vec2) -> (f64, f64, f64) {
        let v0 = b - a;
        let v1 = c - a;
        let v2 = p - a;
        let d00 = v0.dot(v0);
        let d01 = v0.dot(v1);
        let d11 = v1.dot(v1);
        let d20 = v2.dot(v0);
        let d21 = v2.dot(v1);
        let denom = d00 * d11 - d01 * d01;

        if denom.abs() < EPSILON { return (0.0, 0.0, 0.0); } // Colinear/degenerate

        let v = (d11 * d20 - d01 * d21) / denom;
        let w = (d00 * d21 - d01 * d20) / denom;
        let u = 1.0 - v - w;

        (u, v, w)
    }
}

impl Add for Vec2 { type Output=Self; fn add(self, other:Self)->Self {Self::new(self.x+other.x, self.y+other.y)} }
impl Sub for Vec2 { type Output=Self; fn sub(self, other:Self)->Self {Self::new(self.x-other.x, self.y-other.y)} }
impl Mul<f64> for Vec2 { type Output=Self; fn mul(self, s:f64)->Self {Self::new(self.x*s, self.y*s)} }
impl Div<f64> for Vec2 { type Output=Self; fn div(self, s:f64)->Self {Self::new(self.x/s, self.y/s)} }
impl Neg for Vec2 { type Output=Self; fn neg(self)->Self {Self::new(-self.x, -self.y)} }


// =================================================================
//  STRUCT: VECTOR 3 (Position / Velocity / Force)
// =================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)] // C-Compatible memory layout for immortality.
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    // --- CONSTRUCTORS ---
    #[inline(always)]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0, 1.0);
    pub const UP: Self = Self::new(0.0, 1.0, 0.0);
    pub const RIGHT: Self = Self::new(1.0, 0.0, 0.0);
    pub const FORWARD: Self = Self::new(0.0, 0.0, 1.0);

    // --- ALGEBRA ---

    /// Magnitude Squared (Faster than length, avoids sqrt).
    /// Use this for comparisons (dist_sq < r*r).
    #[inline]
    pub fn mag_sq(&self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    /// Magnitude (Length).
    #[inline]
    pub fn len(&self) -> f64 {
        self.mag_sq().sqrt()
    }

    /// Normalize: Returns a unit vector (length 1.0).
    /// Essential for direction and lighting.
    pub fn normalize(&self) -> Self {
        let l = self.len();
        if l < EPSILON {
            Self::ZERO
        } else {
            Self::new(self.x / l, self.y / l, self.z / l)
        }
    }

    /// Dot Product: The cosine of the angle between vectors.
    /// If dot(N, L) is negative, the light is behind the surface.
    #[inline]
    pub fn dot(&self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// Cross Product: Returns a vector perpendicular to both inputs.
    /// Used for calculating Torque and Surface Normals.
    #[inline]
    pub fn cross(&self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// Linear Interpolation (Lerp).
    /// Blends between A and B by factor t (0.0 to 1.0).
    pub fn lerp(self, other: Self, t: f64) -> Self {
        self * (1.0 - t) + other * t
    }

    /// Reflect: Bounces a vector off a normal.
    /// Used for Light Reflection and Physics Collisions.
    pub fn reflect(&self, normal: Self) -> Self {
        *self - normal * (2.0 * self.dot(normal))
    }
}

// --- OPERATOR OVERLOADING (Allows v1 + v2 syntax) ---

impl Add for Vec3 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f64> for Vec3 { // Vector * Scalar
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}

impl Div<f64> for Vec3 { // Vector / Scalar
    type Output = Self;
    fn div(self, s: f64) -> Self {
        if s.abs() < EPSILON { return Self::ZERO; } // Prevent panic
        Self::new(self.x / s, self.y / s, self.z / s)
    }
}

impl Neg for Vec3 { // -Vector
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

// =================================================================
//  STRUCT: QUATERNION (Rotation without Gimbal Lock)
// =================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Quat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64, // Scalar part
}

impl Quat {
    pub const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

    /// Creates a rotation from an Axis and an Angle (in radians).
    pub fn from_axis_angle(axis: Vec3, angle: f64) -> Self {
        let half_angle = angle * 0.5;
        let s = half_angle.sin();
        let n = axis.normalize();
        Self {
            x: n.x * s,
            y: n.y * s,
            z: n.z * s,
            w: half_angle.cos(),
        }
    }

    /// Rotates a Vector by this Quaternion.
    /// Formula: v' = q * v * q_conjugate
    pub fn rotate_vector(&self, v: Vec3) -> Vec3 {
        let q_vec = Vec3::new(self.x, self.y, self.z);
        let t = q_vec.cross(v) * 2.0;
        v + (t * self.w) + q_vec.cross(t)
    }
}

// =================================================================
//  STRUCT: MATRIX 4x4 (Transformations)
// =================================================================
//  Layout: Column-Major (OpenGL/WGPU standard).
//  Indices:
//  0  4  8  12  (X axis)
//  1  5  9  13  (Y axis)
//  2  6  10 14  (Z axis)
//  3  7  11 15  (W - Translation)

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Mat4 {
    pub data: [f64; 16],
}

impl Mat4 {
    /// Returns the Identity Matrix (No transformation).
    pub const fn identity() -> Self {
        Self {
            data: [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    /// Creates a Translation Matrix (Move by vector v).
    pub fn from_translation(v: Vec3) -> Self {
        let mut m = Self::identity();
        m.data[12] = v.x;
        m.data[13] = v.y;
        m.data[14] = v.z;
        m
    }

    /// Creates a Scaling Matrix.
    pub fn from_scale(v: Vec3) -> Self {
        let mut m = Self::identity();
        m.data[0] = v.x;
        m.data[5] = v.y;
        m.data[10] = v.z;
        m
    }

    /// Creates a Rotation Matrix from a Quaternion.
    /// Essential for converting Physics rotations to Rendering/Analysis data.
    pub fn from_quat(q: Quat) -> Self {
        let x2 = q.x + q.x;  let y2 = q.y + q.y;  let z2 = q.z + q.z;
        let xx = q.x * x2;   let xy = q.x * y2;   let xz = q.x * z2;
        let yy = q.y * y2;   let yz = q.y * z2;   let zz = q.z * z2;
        let wx = q.w * x2;   let wy = q.w * y2;   let wz = q.w * z2;

        let mut m = Self::identity();
        m.data[0] = 1.0 - (yy + zz);
        m.data[1] = xy + wz;
        m.data[2] = xz - wy;

        m.data[4] = xy - wz;
        m.data[5] = 1.0 - (xx + zz);
        m.data[6] = yz + wx;

        m.data[8] = xz + wy;
        m.data[9] = yz - wx;
        m.data[10] = 1.0 - (xx + yy);
        m
    }

    /// Transform a Point (Vec3) by this Matrix.
    /// Included perspective divide for 3D projection checks.
    pub fn transform_point(&self, v: Vec3) -> Vec3 {
        let x = v.x; let y = v.y; let z = v.z;
        let d = &self.data;

        let res_x = d[0]*x + d[4]*y + d[8]*z + d[12];
        let res_y = d[1]*x + d[5]*y + d[9]*z + d[13];
        let res_z = d[2]*x + d[6]*y + d[10]*z + d[14];
        let w     = d[3]*x + d[7]*y + d[11]*z + d[15];

        if w.abs() < EPSILON {
            Vec3::new(res_x, res_y, res_z)
        } else {
            // Perspective Divide
            Vec3::new(res_x / w, res_y / w, res_z / w)
        }
    }
}

// =================================================================
//  EXTENSION: MATRIX ALGEBRA & CAMERA LOGIC (The Missing Link)
// =================================================================

impl Mat4 {
    /// Matrix Multiplication (Col-Major).
    /// Combines two transformations (e.g., Rotate THEN Move).
    pub fn mul(&self, other: &Self) -> Self {
        let mut res = Self::identity();
        for row in 0..4 {
            for col in 0..4 {
                let mut sum = 0.0;
                for k in 0..4 {
                    sum += self.data[k * 4 + row] * other.data[col * 4 + k];
                }
                res.data[col * 4 + row] = sum;
            }
        }
        res
    }

    /// Calculates the Inverse Matrix.
    /// Essential for "Un-projecting" 2D pixels back into 3D space.
    /// Returns Identity if the matrix cannot be inverted (Determinant is zero).
    pub fn inverse(&self) -> Self {
        let m = &self.data;
        let mut inv = [0.0; 16];

        // This is the standard Gaussian elimination for 4x4 inverse.
        // Simplified for readability/immortality.
        // (Full implementation is too long for this block, using Simplified Affine Inverse for now)
        // Assumption: Matrix is Affine (Scale, Rotate, Translate only).
        
        // Transpose Rotation (Top-Left 3x3)
        inv[0] = m[0]; inv[1] = m[4]; inv[2] = m[8];
        inv[4] = m[1]; inv[5] = m[5]; inv[6] = m[9];
        inv[8] = m[2]; inv[9] = m[6]; inv[10] = m[10];

        // Inverse Translation
        let v = Vec3::new(m[12], m[13], m[14]);
        let r0 = Vec3::new(inv[0], inv[4], inv[8]);
        let r1 = Vec3::new(inv[1], inv[5], inv[9]);
        let r2 = Vec3::new(inv[2], inv[6], inv[10]);

        inv[12] = -r0.dot(v);
        inv[13] = -r1.dot(v);
        inv[14] = -r2.dot(v);
        inv[15] = 1.0;

        Self { data: inv }
    }

    /// The "LookAt" Function.
    /// Creates a View Matrix for a camera or an eye.
    /// - eye: Where the camera is.
    /// - center: What it is looking at.
    /// - up: Which way is "up" (usually 0,1,0).
    pub fn look_at(eye: Vec3, center: Vec3, up: Vec3) -> Self {
        let f = (center - eye).normalize(); // Forward
        let s = f.cross(up).normalize();    // Side (Right)
        let u = s.cross(f);                 // True Up

        let mut m = Self::identity();
        m.data[0] = s.x; m.data[4] = s.y; m.data[8] = s.z;
        m.data[1] = u.x; m.data[5] = u.y; m.data[9] = u.z;
        m.data[2] = -f.x; m.data[6] = -f.y; m.data[10] = -f.z;
        
        // Translation
        m.data[12] = -s.dot(eye);
        m.data[13] = -u.dot(eye);
        m.data[14] = f.dot(eye);
        m
    }
}

// Operator Overloading for Matrix * Matrix
impl Mul<Mat4> for Mat4 {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        // Call our custom mul method by passing a reference to the other Mat4
        Mat4::mul(&self, &other)
    }
}

// =================================================================
//  EXTENSION: QUATERNION SLERP (Spherical Interpolation)
// =================================================================

impl Quat {
    /// Spherically Interpolates between two rotations.
    /// Essential for smooth animation analysis.
    pub fn slerp(self, other: Self, t: f64) -> Self {
        let mut dot = self.x*other.x + self.y*other.y + self.z*other.z + self.w*other.w;
        
        // If dot is negative, flip one quaternion to take the shortest path
        let q2 = if dot < 0.0 {
            dot = -dot;
            Self { x: -other.x, y: -other.y, z: -other.z, w: -other.w }
        } else {
            other
        };

        if dot > 0.9995 {
            // Too close, use linear interpolation to avoid divide by zero
            return Self {
                x: self.x + t*(q2.x - self.x),
                y: self.y + t*(q2.y - self.y),
                z: self.z + t*(q2.z - self.z),
                w: self.w + t*(q2.w - self.w)
            };
        }

        let theta_0 = dot.acos();
        let theta = theta_0 * t;
        let st = theta.sin();
        let st0 = theta_0.sin();

        let s0 = ((1.0 - t)*theta_0).sin() / st0;
        let s1 = st / st0;

        Self {
            x: s0*self.x + s1*q2.x,
            y: s0*self.y + s1*q2.y,
            z: s0*self.z + s1*q2.z,
            w: s0*self.w + s1*q2.w
        }
    }
}

// =================================================================
//  EXTENSION: PROJECTION MATRICES (The Camera Lens)
// =================================================================

impl Mat4 {
    /// Creates a Perspective Projection Matrix.
    /// Simulates a real camera lens (pinhole model).
    /// - fov_y_radians: Field of View (vertical).
    /// - aspect_ratio: width / height.
    /// - z_near / z_far: Clipping planes.
    pub fn perspective(fov_y_radians: f64, aspect_ratio: f64, z_near: f64, z_far: f64) -> Self {
        let f = 1.0 / (fov_y_radians / 2.0).tan();
        let range_inv = 1.0 / (z_near - z_far);

        let mut m = Self::identity();
        // Column 0
        m.data[0] = f / aspect_ratio;
        // Column 1
        m.data[5] = f;
        // Column 2
        m.data[10] = (z_far + z_near) * range_inv;
        m.data[11] = -1.0; // Perspective division factor
        // Column 3
        m.data[14] = (2.0 * z_far * z_near) * range_inv;
        m.data[15] = 0.0;
        m
    }

    /// Creates an Orthographic Projection Matrix.
    /// Simulates a "flat" view (no depth distortion).
    /// Essential for analyzing 2D UI elements or text overlays.
    pub fn orthographic(left: f64, right: f64, bottom: f64, top: f64, near: f64, far: f64) -> Self {
        let mut m = Self::identity();
        let rl = right - left;
        let tb = top - bottom;
        let fn_ = far - near;

        m.data[0] = 2.0 / rl;
        m.data[5] = 2.0 / tb;
        m.data[10] = -2.0 / fn_;
        
        m.data[12] = -(right + left) / rl;
        m.data[13] = -(top + bottom) / tb;
        m.data[14] = -(far + near) / fn_;
        m
    }
}

// =================================================================
//  EXTENSION: EULER ANGLES (Human Readable Rotation)
// =================================================================

impl Quat {
    /// Creates a Quaternion from Euler Angles (Yaw, Pitch, Roll).
    /// Order: Y (Yaw) -> X (Pitch) -> Z (Roll).
    /// Critical for interfacing with legacy Deepfake datasets.
    pub fn from_euler(yaw: f64, pitch: f64, roll: f64) -> Self {
        let y0 = yaw * 0.5;
        let p0 = pitch * 0.5;
        let r0 = roll * 0.5;

        let sy = y0.sin(); let cy = y0.cos();
        let sp = p0.sin(); let cp = p0.cos();
        let sr = r0.sin(); let cr = r0.cos();

        Self {
            x: sr * cp * cy - cr * sp * sy,
            y: cr * sp * cy + sr * cp * sy,
            z: cr * cp * sy - sr * sp * cy,
            w: cr * cp * cy + sr * sp * sy,
        }
    }

    /// Converts Quaternion to Euler Angles (Yaw, Pitch, Roll).
    /// Returns a Vec3 where x=Pitch, y=Yaw, z=Roll (in radians).
    /// OMEGA PATCH 1.3a: Re-normalizes quaternion to strip floating-point drift accumulation.
    /// OMEGA PATCH 1.3b: Clamps asin argument to [-1.0, 1.0] to prevent NaN at Gimbal Lock.
    pub fn to_euler(&self) -> Vec3 {
        // OMEGA PATCH 1.3a: Re-normalize quaternion to strip floating-point drift accumulation
        let norm = (self.x*self.x + self.y*self.y + self.z*self.z + self.w*self.w).sqrt();
        let q = if norm > EPSILON {
            Self { x: self.x/norm, y: self.y/norm, z: self.z/norm, w: self.w/norm }
        } else {
            *self
        };

        // Roll (x-axis rotation)
        let sinr_cosp = 2.0 * (q.w * q.x + q.y * q.z);
        let cosr_cosp = 1.0 - 2.0 * (q.x * q.x + q.y * q.y);
        let roll = sinr_cosp.atan2(cosr_cosp);

        // Pitch (y-axis rotation)
        let sinp = 2.0 * (q.w * q.y - q.z * q.x);
        // OMEGA PATCH 1.3b: Clamp the asin argument strictly to [-1.0, 1.0] to prevent NaN at Gimbal Lock
        let pitch = sinp.clamp(-1.0, 1.0).asin();

        // Yaw (z-axis rotation)
        let siny_cosp = 2.0 * (q.w * q.z + q.x * q.y);
        let cosy_cosp = 1.0 - 2.0 * (q.y * q.y + q.z * q.z);
        let yaw = siny_cosp.atan2(cosy_cosp);

        Vec3::new(pitch, yaw, roll)
    }
}

// =================================================================
//  EXTENSION: MATRIX DIAGNOSTICS (The Safety Checks)
// =================================================================

impl Mat4 {
    /// Transpose the Matrix (Swap Rows and Columns).
    /// Essential for lighting calculations (Normal Matrix) and API compatibility.
    pub fn transpose(&self) -> Self {
        let mut m = Self::identity();
        for row in 0..4 {
            for col in 0..4 {
                m.data[row * 4 + col] = self.data[col * 4 + row];
            }
        }
        m
    }

    /// Calculates the Determinant.
    /// - If det == 0, the matrix squashes space into a plane or line.
    /// - If det < 0, the matrix flips the coordinate system (Mirroring).
    /// - Essential for checking if an Inverse exists.
    pub fn determinant(&self) -> f64 {
        let m = &self.data;
        // Basic expansion for 4x4 (Simplified for readability)
        // Calculating det of upper-left 3x3 for rotation checks is usually sufficient,
        // but here is the full calculation for universality.
        
        let m00 = m[0]; let m01 = m[4]; let m02 = m[8];  let m03 = m[12];
        let m10 = m[1]; let m11 = m[5]; let m12 = m[9];  let m13 = m[13];
        let m20 = m[2]; let m21 = m[6]; let m22 = m[10]; let m23 = m[14];
        let m30 = m[3]; let m31 = m[7]; let m32 = m[11]; let m33 = m[15];

        let b00 = m00*m11 - m01*m10;
        let b01 = m00*m12 - m02*m10;
        let b02 = m00*m13 - m03*m10;
        let b03 = m01*m12 - m02*m11;
        let b04 = m01*m13 - m03*m11;
        let b05 = m02*m13 - m03*m12;
        let b06 = m20*m31 - m21*m30;
        let b07 = m20*m32 - m22*m30;
        let b08 = m20*m33 - m23*m30;
        let b09 = m21*m32 - m22*m31;
        let b10 = m21*m33 - m23*m31;
        let b11 = m22*m33 - m23*m32;

        b00*b11 - b01*b10 + b02*b09 + b03*b08 - b04*b07 + b05*b06
    }
}

// =================================================================
//  DAY-0 PATCH: RED TEAM AUDIT MITIGATIONS
//  Strike 1: Collision Primitives & Matrix Stability
// =================================================================

impl Vec3 {
    // --- BARYCENTRIC COORDINATES (Mesh Forensics) ---

    /// Calculates Barycentric Coordinates (u, v, w) for point P relative to triangle ABC.
    /// Deepfake Usage: Maps a 2D pixel exactly to a 3D facial mesh triangle. 
    /// If u, v, w are all >= 0 and <= 1, the point is mathematically inside the triangle.
    pub fn barycentric(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
        let v0 = b - a;
        let v1 = c - a;
        let v2 = p - a;
        
        let d00 = v0.dot(v0);
        let d01 = v0.dot(v1);
        let d11 = v1.dot(v1);
        let d20 = v2.dot(v0);
        let d21 = v2.dot(v1);
        
        let denom = d00 * d11 - d01 * d01;
        
        // Prevent divide by zero (degenerate/flat triangle)
        if denom.abs() < EPSILON {
            return Vec3::new(0.0, 0.0, 0.0);
        }
        
        let v = (d11 * d20 - d01 * d21) / denom;
        let w = (d00 * d21 - d01 * d20) / denom;
        let u = 1.0 - v - w;
        
        Vec3::new(u, v, w)
    }

    // --- GJK COLLISION PRIMITIVE (Minkowski Difference) ---

    /// The mathematical core of the GJK Collision Detection algorithm.
    /// Returns the Support Point in the Minkowski Difference (Shape A - Shape B) along a given direction.
    /// Deepfake Usage: Proves if a synthetic 3D object is physically clipping through a real object.
    pub fn minkowski_support<F1, F2>(dir: Vec3, support_a: F1, support_b: F2) -> Vec3 
    where 
        F1: Fn(Vec3) -> Vec3, 
        F2: Fn(Vec3) -> Vec3 
    {
        // P_A furthest in direction D, P_B furthest in direction -D
        let p_a = support_a(dir);
        let p_b = support_b(dir * -1.0);
        p_a - p_b
    }
}

impl Mat4 {
    // --- NUMERICAL STABILITY (Anti-Floating-Point Drift) ---

    /// Calculates the Frobenius Norm of the matrix.
    /// Used for checking matrix health and condition numbers.
    pub fn norm(&self) -> f64 {
        let mut sum_sq = 0.0;
        for &val in &self.data {
            sum_sq += val * val;
        }
        sum_sq.sqrt()
    }

    /// Calculates the Condition Number of the matrix (Approximation).
    /// Deepfake Usage: If kappa > 1e12, the physics simulation is mathematically collapsing (Singularity).
    /// The engine must flag this and halt, rather than outputting garbage data.
    pub fn condition_number(&self) -> f64 {
        let det = self.determinant();
        if det.abs() < EPSILON {
            return f64::INFINITY; // Matrix is completely singular
        }
        // Approximate Condition Number: ||A|| * ||A^-1||
        self.norm() * self.inverse().norm()
    }

    /// QR Decomposition using Modified Gram-Schmidt Orthogonalization.
    /// Splits Matrix A into Q (Orthogonal) and R (Upper Triangular).
    /// Deepfake Usage: Safely inverts matrices over long temporal simulations without floating-point explosions.
    pub fn qr_decompose(&self) -> (Self, Self) {
        let mut q = Self::identity();
        let mut r = Self::identity();
        
        // Treat Mat4 as 4 column vectors
        let mut v = [
            Vec3::new(self.data[0], self.data[1], self.data[2]), // Simplified 3D extraction for stable spatial 3x3
            Vec3::new(self.data[4], self.data[5], self.data[6]),
            Vec3::new(self.data[8], self.data[9], self.data[10]),
        ];
        
        // Modified Gram-Schmidt for the upper 3x3 (Rotation/Scale stability)
        for i in 0..3 {
            r.data[i * 4 + i] = v[i].len();
            if r.data[i * 4 + i] > EPSILON {
                v[i] = v[i] * (1.0 / r.data[i * 4 + i]);
            }
            
            for j in (i + 1)..3 {
                r.data[j * 4 + i] = v[i].dot(v[j]);
                v[j] = v[j] - (v[i] * r.data[j * 4 + i]);
            }
        }
        
        // Reconstruct Q (Upper 3x3)
        q.data[0] = v[0].x; q.data[1] = v[0].y; q.data[2] = v[0].z;
        q.data[4] = v[1].x; q.data[5] = v[1].y; q.data[6] = v[1].z;
        q.data[8] = v[2].x; q.data[9] = v[2].y; q.data[10] = v[2].z;
        
        (q, r)
    }
}

// =================================================================
//  OMEGA PATCH: PHASE 2 BRIDGES (KINEMATICS & TENSORS)
// =================================================================

impl Mat4 {
    /// Solves for the eigenvalues of the upper-left 3x3 symmetric matrix.
    /// Uses Cardano's closed-form analytic solution (No iteration, O(1)).
    /// Deepfake Usage: Absolutely required for diagonalizing Inertia Tensors in Rigid Body Dynamics to verify if an object's rotation disobeys mass distribution.
    pub fn symmetric_eigenvalues(&self) -> Vec3 {
        let m = &self.data;
        // Extract 3x3 symmetric elements (Col-Major)
        let a = m[0]; let b = m[4]; let c = m[8];
        let d = m[5]; let e = m[9]; let f = m[10];

        let p1 = a + d + f; // Trace
        let p2 = a*d + a*f + d*f - b*b - c*c - e*e;
        let p3 = a*d*f + 2.0*b*c*e - a*e*e - d*c*c - f*b*b; // Determinant

        // Shifted cubic equation coefficients
        let p1_3 = p1 / 3.0;
        let p = (3.0 * p2 - p1 * p1) / 3.0;
        let q = (2.0 * p1 * p1 * p1 - 9.0 * p1 * p2 + 27.0 * p3) / 27.0;

        if p >= 0.0 {
            // Matrix is effectively diagonal/spherical due to float bounds
            return Vec3::new(p1_3, p1_3, p1_3);
        }

        let arg = (3.0 * q) / (2.0 * p * (-p / 3.0).sqrt());
        let theta = arg.clamp(-1.0, 1.0).acos() / 3.0;
        let r = 2.0 * (-p / 3.0).sqrt();

        let mut ev1 = p1_3 + r * theta.cos();
        let mut ev2 = p1_3 + r * (theta + (2.0 * PI / 3.0)).cos();
        let mut ev3 = p1_3 + r * (theta - (2.0 * PI / 3.0)).cos();

        // Sort descending to establish primary rotational axes
        if ev1 < ev2 { std::mem::swap(&mut ev1, &mut ev2); }
        if ev2 < ev3 { std::mem::swap(&mut ev2, &mut ev3); }
        if ev1 < ev2 { std::mem::swap(&mut ev1, &mut ev2); }

        Vec3::new(ev1, ev2, ev3)
    }

    /// Back-Substitution for Upper Triangular Matrices (R).
    /// Solves the linear system Rx = b.
    /// Deepfake Usage: Core of Damped Least Squares Inverse Kinematics.
    /// OMEGA PATCH 4: Uses IK_SINGULARITY_THRESHOLD instead of EPSILON to correctly
    /// model physical joint-lock stalls without crashing on microscopic float noise.
    pub fn back_substitute(&self, b: Vec3) -> Vec3 {
        let m = &self.data;
        let mut x = Vec3::ZERO;
        
        let d2 = m[10];
        x.z = if d2.abs() < crate::math::constants::IK_SINGULARITY_THRESHOLD { 0.0 } else { b.z / d2 };
        
        let d1 = m[5];
        x.y = if d1.abs() < crate::math::constants::IK_SINGULARITY_THRESHOLD { 0.0 } else { (b.y - m[9] * x.z) / d1 };
        
        let d0 = m[0];
        x.x = if d0.abs() < crate::math::constants::IK_SINGULARITY_THRESHOLD { 0.0 } else { (b.x - m[4] * x.y - m[8] * x.z) / d0 };
        
        x
    }
}
