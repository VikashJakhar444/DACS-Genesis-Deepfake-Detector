# PHYSICS MODULE 04: BIOMECHANICS & KINEMATICS

**Version:** 1.1.0 (Omega Patched + Pro Enhancements)
**Dependencies:** Mathematics Layer (Geometry, Constants, Signal Processing)

## 1. Philosophy: The Forgery of Flesh
Generative AI views humans as clusters of color patterns. It does not understand that beneath the skin lies an inflexible skeleton, and beneath the skeleton lies a cardiovascular system. By forcing the video to submit to biological constraints and Fourier analysis, we can instantly differentiate between living tissue and synthetic pixels.

## 2. Skeletal Kinematics (Bone & Joint Logic)
AI models generating full-body video (e.g., dancing, walking) struggle with occlusion and temporal coherence. 
* **Bone Rigidity Test:** In reality, the physical length of a human femur does not change from frame to frame. Generative AI frequently elongates or shrinks limbs as they move across the screen. `verify_bone_rigidity()` tracks 3D spatial points extracted from the video and flags any biological morphing exceeding normal perspective distortion.
* **Range of Motion (ROM) Test:** Joints are mechanical hinges. `verify_hinge_constraint()` calculates the dot product between two vector bones. If a knee bends forward, or a neck rotates 270 degrees, the mathematical constraint violently fails.

## 3. The Pulse Test (rPPG Forensics)

This is the ultimate biometric defense against Deepfake Face-Swaps. Every time a human heart beats, the sudden rush of blood causes a microscopic absorption of light in the skin. This causes the Green pixel channel of a video to rhythmically dim and brighten.
* **Forensic Protocol:** We average the green pixels of a suspect's forehead over a 5-second window. We run this data through the **Cooley-Tukey Radix-2 FFT** (`power_spectrum` from `signal.rs`).
* **The Death Blow:** We isolate the specific frequency bins corresponding to a living human heart rate (40 BPM to 220 BPM). 
    * If we find a dominant, rhythmic frequency peak: **LIVING HUMAN.**
    * If the spectrum is entirely flat, uniform noise, or perfectly 0.0: **SYNTHETIC AI PIXELS (NO PULSE).**

## 4. Omega Audit Mitigations (Kinematic Singularity Guard)
* **The Broken Bone Trap:** When an AI generates a human extending a joint completely straight (like a locked elbow), the Inverse Kinematics Jacobian loses rank. This creates a zero on the diagonal of the mathematical matrix. A standard IK solver divides by this zero, propagating `NaN` across the entire skeleton and crashing the biomechanical forensic tracker.
* **The Fix:** The Math Layer's `back_substitute` function was patched with a direct diagonal guard (`IK_SINGULARITY_THRESHOLD = 1e-6`). Instead of crashing, the engine mathematically projects the singularity to `0.0`, forcing the deepfake joint to "stall" exactly as a real human joint physically would at maximum extension. If the AI video shows the joint continuing to move smoothly through the singularity, it is mathematically proven to be a synthetic hallucination.
* **The Zero-Length Bone Collapse:** Added EPSILON magnitude checks to the `verify_hinge_constraint()` to guard against completely overlapping frames (zero-length vector collapse) causing division-by-zero panics inside angle evaluations.