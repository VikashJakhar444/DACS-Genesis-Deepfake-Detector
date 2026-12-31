# MODULE 05: CALCULUS & NUMERICAL METHODS

**Version:** 1.1.0 *(Deep Audit Hardened — 2026-03-01)*
**Dependencies:** Module 01 (Constants), Module 02 (Geometry)

## 1. Philosophy: The Arrow of Time
A single, static image can be faked relatively easily using generative AI. A moving video, however, is exponentially harder to forge because it must strictly obey the laws of Calculus. Derivatives define exactly how things change over time. Integrals define how things accumulate. This module serves as the primary gateway for bringing continuous Time into the DACS Engine.

## 2. Motion Integration (Runge-Kutta 4)

Why do we enforce `rk4_step_vec3` instead of standard Euler integration (`position += velocity * time`)?
* **The Problem:** Standard Euler integration is merely a linear approximation of a curved trajectory. Over hundreds of video frames, it mathematically accumulates floating-point drift, inevitably causing simulated objects to artificially lose kinetic energy or "clip" through solid walls.
* **The Solution:** Runge-Kutta 4th Order (RK4) samples the curvature of the motion vector *four separate times* per frame. It is mathematically rigid and stable.
* **Deepfake Detection:** We use RK4 to project the true physical trajectory of objects moving in a video. If the video's visible object diverges from our internal RK4 simulation path, the video's physics have been artificially tampered with by a compositor.

## 3. Root Finding (Newton-Raphson)

In advanced forensic analysis, we frequently need to pinpoint the exact "Time of Impact" (the precise moment physical distance equals exactly 0.0).
* `newton_raphson` mathematically zeroes in on the exact microsecond an event occurs by iteratively following the function's slope (derivative).
* **Forensic Utility:** This is mandatory for Continuous Collision Detection (CCD), such as verifying if the audible sound wave of an impact matches the exact visual frame the impact occurred.

## 4. Advanced Derivatives (Acceleration & Gradient)
To verify Newton's Second Law of Motion ($F=ma$) within a suspect video, we must accurately extract Acceleration.
* `second_derivative()` calculates the rate of change of the rate of change.
    * *Deepfake Rule:* If a generated video shows a vehicle accelerating at $15 \text{ m/s}^2$ based on visual pixel tracking, but the pitch of the synthesized engine audio mathematically implies an acceleration of only $5 \text{ m/s}^2$, the math exposes the forgery.
* `gradient()` computes the 3D vector $\nabla f$, which points in the direction of the steepest mathematical ascent.
    * *Deepfake Rule:* We map the gradient over 3D facial meshes to detect if the topographical "slope" of an artificially generated nose matches the natural biological curvature of the subject's skull.

## 5. Scalar Integration (1D RK4)
While `rk4_step_vec3` handles 3D spatial motion, `rk4_step_f64` handles 1-Dimensional state changes.
* **Forensic Utility:** Used exclusively for tracking scalar variables that must decay or grow smoothly over time. Examples include verifying the exponential decay of a synthesized audio echo or tracking realistic biological heat loss in thermal imaging forensics.

## 6. Adaptive Time Integration (RKF45)

Standard RK4 fails during extreme, localized physical events (like high-velocity collisions or bullet impacts) because a fixed simulation time step (`dt`) cannot capture the intense curvature of the sudden deceleration.

**Runge-Kutta-Fehlberg (RKF45)** solves this catastrophic failure by calculating two simultaneous futures:
* A 4th-order trajectory (`y4`).
* A 5th-order trajectory (`y5`).

It measures the absolute mathematical distance between these two predictions. If the distance exceeds our strict `tolerance` (defined via EPSILON), the engine automatically rejects the frame, mathematically shrinks `dt` to the microsecond level, and recalculates the physics. This absolute guarantee ensures that no matter how fast an object moves in a Deepfake video, our engine will automatically slow down its internal clock to catch the physics violation.

## 7. Inverse Optimization — Gradient Descent

* **`gradient_descent(f, p_initial, learning_rate, max_iter)`:** Iteratively moves point `p` in the direction opposite to the gradient of a scalar field until convergence, finding the local minimum.
    * *Deepfake Usage:* Allows DACS to trace a synthetic image's latent representation backward toward its origin noise vector — essentially reversing the generative process. If the backward path converges to a valid low-dimensional noise vector, the content is algorithmically generated.
    * *Law 5 Guard:* `max_iter` enforces a hard iteration limit. The convergence check (`grad.mag_sq() < EPSILON`) exits early when the gradient effectively disappears.

## 8. Omega Audit Mitigations (Root Finding Collapse)
* **Newton-Raphson Oscillation & Collapse:** The standard Newton-Raphson method fails catastrophically if the derivative equals exactly zero (division by zero yielding `NaN`), or if the curve forces the algorithm into an infinite two-cycle oscillation.
* **The Fix:** We implemented a strict epsilon guard against derivative collapse (`dfx.abs() < EPSILON`). Furthermore, the calculated step delta is strictly damped via `.clamp(-1.0, 1.0)`. This guarantees the simulation gracefully reports a non-convergence rather than crashing the physics engine during sub-frame deepfake collision checks.