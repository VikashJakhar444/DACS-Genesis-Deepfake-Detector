# THE MASTER LEDGER: PHYSICAL LAWS & REALITY CONSTRAINTS

**System Layer:** 2 (Physics)
**Scope:** Exhaustive mapping of all Phase 2 Code Primitives to their Immutable Physical Laws.
**Purpose:** To provide unquestionable legal and scientific validity when proving a video violates physical reality.

---

## MODULE 1: DYNAMICS (`dynamics.rs`)
**Governing Standard:** Classical Newtonian Mechanics and Rigid Body Kinematics.

| Code Primitive | Scientific Origin / Physical Law | Forensic Application |
| :--- | :--- | :--- |
| `RigidBody` | Classical Mechanics | Defines the absolute constraints of physical matter (mass cannot be negative, orientation cannot be undefined). |
| `apply_gravity` | Newton's Law of Universal Gravitation | Enforces the $9.80665 m/s^2$ constant downward acceleration vector. Destroys "floaty" AI physics. |
| `apply_force_at_point` | Torque Generation ($\tau = r \times F$) | Proves if a visual impact physically corresponds to the resulting rotation of the struck object. |
| `integrate` (Linear) | Newton's Second Law ($F = ma$) | Determines exact future position by aggregating force over time. |
| `integrate` (Angular) | Euler's Equations for Rigid Bodies | Calculates exact gyroscopic precession ($\tau = I\alpha + \omega \times (I\omega)$) to verify complex tumbling motions. |
| `global_inv_inertia_tensor` (updated) | Similarity Transformation & Tensor Symmetrization | Transforms mass into World Space ($R \cdot I \cdot R^T$) and mathematically averages off-diagonals to prevent phantom torque from floating-point drift. |
| `kinetic_anomaly_score` | Error Divergence / Kinematics | The definitive forensic threshold. Maps the divergence between the AI hallucination and the strict mathematical reality. |



---

## MODULE 2: OPTICS (`optics.rs`)
**Governing Standard:** Geometric Optics and Photometry.

| Code Primitive | Scientific Origin / Physical Law | Forensic Application |
| :--- | :--- | :--- |
| `Ray::at` | Euclidean Linear Extrapolation | Traces photon paths linearly through 3D space to ensure light is not mathematically "bending" in a deepfake. |
| `intensity_at` | Inverse-Square Law ($1/r^2$) | Mathematically degrades point-light intensity over distance to detect artificially relit or composited foreground elements. |
| `intersect_sphere` (updated) | Quadratic Roots / Discriminant Math | Reconstructs the human eyeball. Calculates both $t_1$ and $t_2$ to prevent internal camera clipping from creating forensic blind-spots on close-up deepfakes. |
| `estimate_diffuse_shading` | Lambert's Cosine Law ($N \cdot L$) | Proves if pixel brightness matches the geometric angle of the surface relative to the light. Exposes AI shadow hallucinations. guarded against NaN. |
| `verify_corneal_reflection` | Law of Reflection ($\theta_i = \theta_r$) | "The Catchlight Test." Strictly traces specular highlights in the pupil back to the light source. If the vector misses, the eye was painted by AI. |
| `illumination_consistency_score` | Global Illumination Constraint | Ensures the lighting vector estimated for the left side of the screen mathematically matches the lighting vector for the right side of the screen. |
| `snells_law_refract` | Snell's Law ($n_1 \sin \theta_1 = n_2 \sin \theta_2$) | Detects internal hallucination in synthetic materials failing Index of Refraction math (e.g. Total Internal Reflection impossibilities). |
| `planck_blackbody_ratio` | Planck's Law of Black-body Radiation | Solves the radiometric ratio corresponding to the physical color temperature. AI engines generate visually white lights but their spectral profile is mathematically flat. |

---

## MODULE 3: ACOUSTICS (`acoustics.rs`)
**Governing Standard:** Classical Acoustics and Wave Mechanics.

| Code Primitive | Scientific Origin / Physical Law | Forensic Application |
| :--- | :--- | :--- |
| `speed_of_sound` | Ideal Gas Law Thermodynamics | Computes baseline propagation velocity ($c \approx 331.3 \sqrt{1+T/273.15}$) bounded against Absolute Zero to prevent NaN root collapse. |
| `doppler_shift` (updated) | Doppler Effect / Mach Cone Limit | Enforces frequency modulation ($f' = f \frac{c - v_o}{c - v_s}$). Clamps at Mach 0.98 to prevent mathematical singularities ($v_s = c$), flagging supersonic pixel anomalies directly. |
| `attenuation` | Inverse-Square Law ($1/r^2$) | Mathematically degrades sound pressure over distance to expose artificial studio-amplification in spatial scenes. |
| `time_of_flight` | Wave Propagation Delay | Computes exact millisecond offset required for distant events (strikes, explosions). Instant sync = Artificial composite. |
| `sabine_rt60` | Sabine's Reverberation Equation | Correlates visual room volume ($V$) and material absorption ($A$) to mathematically predict audio decay. Exposes environment spoofing. |
| `verify_impulse_response_flatness` | Auto-correlation / Diffuse Decay | Isolates artificial reverberation frequency-domain synthesis by proving the time-domain impulse response tail is physically too perfect / correlated vs natural exponential air scatter. |

---

## MODULE 4: BIOMECHANICS (`biomechanics.rs`)
**Governing Standard:** Human Anatomy, Kinematics, and Photoplethysmography.

| Code Primitive | Scientific Origin / Physical Law | Forensic Application |
| :--- | :--- | :--- |
| `verify_bone_rigidity` | Euclidean Invariance / Rigid Body Dynamics | Proves that distance between joint vertices must remain constant over time. Detects AI "morphing" and limb stretching. |
| `verify_hinge_constraint` | Anatomical Range of Motion (ROM) | Enforces strict angular limits (via vector dot products) to expose AI puppetry errors (e.g., backwards joints). Guarded mathematically against zero-length overlapping bone vectors. |
| `extract_rppg_bpm` | Remote Photoplethysmography (rPPG) & Nyquist Theorem | Mathematically extracts cardiovascular rhythms from sub-dermal light absorption (Green channel). Zero pulse = Synthetic AI skin. |