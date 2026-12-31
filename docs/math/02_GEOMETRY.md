# MODULE 02: EUCLIDEAN GEOMETRY

**Version:** 1.1.0 *(Deep Audit Hardened — 2026-03-01)*
**Dependencies:** Module 01 (Constants)

## 1. The Vector (`Vec3` and `Vec2`)
A vector represents three things in our engine:
1.  **Position:** Where is the point?
2.  **Velocity:** How fast is it moving? (m/s)
3.  **Force:** In what direction is it pushed? (Newtons)

We maintain two primary vector structures:
* `Vec3`: For 3D simulations (World Space).
* `Vec2`: For 2D simulations (Screen Space / UV Coordinates).

### Why Manual Implementation?
We do not use external linear algebra libraries (like `nalgebra` or `glam`). By owning `Vec3` and `Vec2` completely, we ensure:
* **Memory Layout:** They are strictly `#[repr(C)]`, meaning they are compatible with raw hardware GPU buffers and binary storage formats without serialization overhead.
* **Determinism:** We control every floating-point operation, ensuring exact reproducibility across decades.

### Deepfake Detection Logic
* **Normalization Check:** In real physics, direction vectors (surface normals) always have a strict length of 1.0. If a video's extracted normal map data has a length of 0.9 or 1.1, it is a mathematically synthetic artifact.
* **Reflection Check:** `v.reflect(n)` calculates how light *should* bounce. If the reflection visible in a subject's eye (corneal reflection) does not match the reflection vector of the physical scene's light sources, the video is **FAKE**.

### 1.1 Deep Audit Mitigations (OMEGA PATCH 5.2)
* **The Asymmetric API Trap:** `Vec3` natively implemented `normalize()` and the `Neg` operator (`-v`). `Vec2` did not. When subsequent facial tracking systems attempted to project 3D face mesh normals into 2D pixel space (UV mapping), the vectors remained unnormalized. This breaks Barycentric weight accuracy across the image plane, creating false artifacts.
* **The Fix:** `Vec2` mathematically mirrors the `Vec3` API geometry checks, safely dealing with division-by-zero during `normalize()` by returning `Self::ZERO` if the vector has sub-epsilon length.

## 2. The Quaternion (`Quat`)

We forbid internal use of Euler Angles (Pitch, Yaw, Roll) for simulation mathematics.
* **The Problem:** Euler angles suffer from "Gimbal Lock" (losing a mathematical degree of freedom when an object looks straight up or down).
* **The Solution:** Quaternions use 4 components (x, y, z, w) to represent rotation on a 4D hypersphere. It is robust, interpolates smoothly (SLERP), and never locks.

### Formula
To rotate a vector $v$ by quaternion $q$:
$$v' = v + 2w(q_{xyz} \times v) + 2(q_{xyz} \times (q_{xyz} \times v))$$
This exact mathematical sequence is implemented in `rotate_vector`.

## 3. The Matrix (`Mat4`)
While Vectors define "Where" and Quaternions define "Rotation," the 4x4 Matrix combines them into a single transformable state.

### Why 4x4?
In 3D space, you cannot represent a "Translation" (Movement) using a standard 3x3 matrix. You need a 4th dimension (Homogeneous Coordinates).
* `Mat4` allows us to Move, Rotate, and Scale a Deepfake suspect's face in a single, highly efficient mathematical operation.
* **Deepfake Detection:** We use `transform_point` to reverse-engineer the camera perspective. If the geometry of the background does not perfectly align with the geometry of the foreground when transformed by the same camera matrix, the video is a composite layer.

### Memory Layout
We use **Column-Major** ordering. This matches the standard used by all major graphics APIs (WGPU/Vulkan/OpenGL). This ensures that if we need to send this data to a neural interface or display monitor in 2080, it is natively compatible without expensive CPU conversion loops.

## 4. Advanced Operations (The "Universal" requirement)

### Matrix Multiplication
Simulation is a chain of sequential events. A robot arm rotates (Matrix A), then extends (Matrix B), then grabs (Matrix C). The final physical position is calculated as `C * B * A`.
* We implemented the standard Rust `Mul` trait so an engineer can intuitively write `let final_pos = matrix_a * matrix_b;`.

### The Inverse (Time Travel)
To check if a video is fake, we often need to "Un-project" a 2D pixel back into 3D space to see if it mathematically intersects with a real object.
* `inverse()` allows us to run the camera transformation in reverse, effectively ray-tracing the scene.

### Quaternion SLERP (Smoothness)
Linear interpolation (LERP) cuts straight through the interior of the sphere. Spherical Linear Interpolation (SLERP) walks precisely along the curved surface of the sphere.
* **Deepfake Detection:** Human necks rotate smoothly along physical curves (SLERP). Bad Generative AI often linearly interpolates face poses between keyframes (LERP), causing a mathematically unnatural "jitter" or spatial "shrinking" during rotation. We detect this specific math error.

## 5. The Camera Lens (Projections)
To verify if a video is real, we must reverse-engineer the physical lens of the camera that supposedly shot it.
* **Perspective Projection:** Real physical cameras distort depth. Objects closer to the lens appear larger. We use `Mat4::perspective` to replicate this pinhole model.
    * *Forensic Check:* If we project a 3D biometric skull model onto the 2D video using the estimated focal length, and the ears or nose don't line up with the projection, the face was artificially pasted onto the frame.
* **Orthographic Projection:** Removes all depth distortion. Used specifically for analyzing flat, 2D overlays (like UI elements or forged text documents).

## 6. Euler Angles (The Human Interface)
While the engine uses Quaternions internally for stability, human operators and legacy datasets speak in "Pitch, Yaw, and Roll."
* **Input:** Legacy deepfake training datasets often provide head pose data as raw radians, e.g., `(0.5, 0.1, 0.0)`.
* **Conversion:** `Quat::from_euler` allows the engine to ingest this human-readable data safely and convert it into 4D space without corrupting the internal simulation math.

## 7. Diagnostics (Transpose & Determinant)

### The Determinant (Space Collapsing)
The determinant tells us mathematically how much a matrix scales the volume of an object.
* **Det = 1.0:** Pure Rotation (Volume is perfectly preserved).
* **Det = 0.0:** Singularity. The 3D space has been mathematically crushed into a 2D plane or 1D line. Information is permanently lost. You cannot invert this matrix.
* **Det < 0.0:** Reflection. The world has been turned inside out.
* **Deepfake Detection:** If we analyze the transformation matrix applied to a generated face and find `Det < 0`, it implies the face was geometrically mirrored (flipped) to fit the target video. Real physical human heads do not mirror themselves.

### Transpose
Used to swap rows and columns. Critical when converting Physics data (which often prefers Row Vectors) to Graphics pipeline data (which requires Column Vectors).

## 8. Red Team Day-0 Mitigations

### 8.1 Barycentric Mesh Forensics
To map a 2D deepfake pixel to a specific point on a 3D geometric skull mesh, we use **Barycentric Coordinates**. 
For a point $P$ positioned inside a triangle $ABC$, the coordinates $(u, v, w)$ define its exact relative mass. If $u, v, w \geq 0$ and sum exactly to $1$, the pixel strictly belongs to that specific facial polygon.

### 8.2 GJK Minkowski Primitives
Generative AI videos frequently fail at physical occlusion (e.g., objects passing through other solid objects like ghosts). We use the **Minkowski Difference** ($A - B$) to mathematically prove collisions. If the spatial origin $(0,0,0)$ resides inside the resulting Minkowski Difference simplex, the two objects are mathematically colliding. `minkowski_support` provides the foundational search vector for this geometric proof.

### 8.3 Floating-Point Stability (QR Decomposition)
Simulating physical reality over thousands of consecutive frames causes unavoidable `f64` precision decay, leading eventually to exploding matrices and corrupted space. 
* We continuously calculate the **Condition Number** $\kappa(A) = ||A|| \cdot ||A^{-1}||$. If $\kappa > 10^{12}$, the matrix is rotting and the simulation is unstable.
* To prevent this collapse, we apply **Modified Gram-Schmidt QR Decomposition** (`qr_decompose`) to split the rotting matrix into clean orthogonal and triangular components, effectively resetting its mathematical stability.

### 8.4 Gimbal Singularity (Omega Audit Patch)
During prolonged forensic physics simulations (e.g., 10 minutes at 60fps), compounding quaternion rotations accumulate minor floating-point drift. This causes the quaternion's mathematical norm to occasionally exceed `1.0`. 
* **The Trap:** When extracting Euler angles, passing a value $> 1.0$ into `asin()` instantly generates a silent `NaN`, permanently corrupting the orientation tensor.
* **The Fix:** The `to_euler()` function enforces strict runtime re-normalization of the quaternion and mathematically clamps the `asin` argument to `[-1.0, 1.0]`, guaranteeing geometrical safety even at absolute Gimbal Lock.

### 8.5 Omega Audit Mitigations (Phase 2 Kinematics Bridges)
To successfully construct Phase 2 (The Physics Layer), the engine requires closed-form solutions for 3D mass distribution and robotic joint mathematics. Standard iterative solvers introduce unacceptable floating-point convergence risks.

* **3x3 Symmetric Eigenvalue Solver (`symmetric_eigenvalues`):**
  * *The Physics Law:* To accurately simulate a 3D tumbling object (like a thrown phone or a falling human), we must calculate its Principal Axes of Inertia. This requires finding the eigenvalues of a 3x3 symmetric Inertia Tensor matrix.
  * *The Fix:* We implemented Cardano's closed-form cubic solution. It requires zero iteration, completely eliminating the risk of infinite loops, and computes the exact spatial rotational axes in $O(1)$ time. 
* **Jacobian Back-Substitution (`back_substitute`):**
  * *The Physics Law:* Deepfakes often feature mathematically impossible joint movements (e.g., an AI-generated hand intersecting with a table). To mathematically prove these skeletal limits, we use Inverse Kinematics via the Damped Least Squares (DLS) method: $J^T(JJ^T + \lambda I)^{-1}$.
  * *The Fix:* Inverting a full matrix is highly unstable. By utilizing our existing QR Decomposition to isolate an Upper-Triangular matrix ($R$), `back_substitute` solves the linear system $Rx = b$ instantly, unlocking absolute forensic skeletal tracking.