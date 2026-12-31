# MODULE 01: UNIVERSAL CONSTANTS

**Version:** 1.0.0
**Date:** 2026-02-18
**Source:** CODATA 2018

## 1. Philosophy
In a simulation of reality, "Magic Numbers" (hardcoded values like `9.81` scattered throughout the code) are dangerous. They drift. They lack context. 
This module provides a **Central Source of Truth**.
If the definition of the kilogram or gravitational constant changes in 2035, we update it *here*, and the entire Physics Engine and Forensics Layer updates automatically.

## 2. Mathematical Constants
We use `f64` (64-bit floating point) which gives us 15-17 significant decimal digits of precision.
* **PI & TAU:** Critical for rotation, waves, and Fourier Transforms (Audio analysis). We use Tau ($2\pi$) for gimbal-lock-free quaternion math.
* **E & GOLDEN_RATIO:** Critical for modeling organic growth (Biology layer) and structural limits.
* **SQRT_2 & SQRT_3:** Fundamental for exact geometric bounding box calculations and 3D tensor limits.

## 3. Physical Constants (SI Units)
All constants are in **Standard International (SI)** units to ensure strict interoperability between sub-systems:
* Length: Meters (m)
* Mass: Kilograms (kg)
* Time: Seconds (s)
* Charge: Coulombs (C)
* Temperature: Kelvin (K)

### Key Values:
* **c (Speed of Light):** 299,792,458 m/s. (Exact). Used for ray-tracing latency and optical limits.
* **G (Gravitation):** 6.67430 x 10^-11. (Empirical). Used for macro-mass interaction.
* **h (Planck):** 6.62607015 x 10^-34. (Exact). Used for sensor noise quantization and thermal profiling.

## 4. Deepfake Detection Thresholds
These values act as the explicit "Tripwires" for the forensic engine. If media crosses these numbers, the system flags it.
* **THRESHOLD_SKIN_ENTROPY (4.25):** Real human skin is chaotic. It has pores, hair, and microscopic oil variations. AI models (GANs/Diffusion) often output a mathematically averaged, smooth texture resulting in low entropy. Any skin texture falling below 4.25 triggers a synthetic artifact flag.
* **THRESHOLD_SURFACE_NOISE (0.005):** The maximum Variance allowed for a uniform "flat" surface. Above this, the noise is mathematically inconsistent, implying spliced/injected visual grain.
* **THRESHOLD_LIGHT_DEVIATION (0.98):** Light travels in straight lines. If a shadow vector on the face contradicts the shadow vector on the neck by more than this cosine threshold (~11 degrees), the lighting is fake, and the video is a composite.

## 5. Computational & Environmental Limits
To ensure simulation stability across different hardware (2026 Silicon vs 2080 Optical Architecture), we define the machine limits explicitly.

* **EPSILON (f64::EPSILON):** The smallest difference between two numbers. 
    * *Critical Usage Rule:* Never check `if x == y` in floating-point math, as micro-errors will cause failures. Always check `if (x - y).abs() < EPSILON`.
* **INFINITY:** Used strictly for initializing bounding box limiters and "Min/Max" search algorithms.
* **STANDARD_GRAVITY (9.80665):** The baseline acceleration for Earth-based physical simulations ($m/s^2$).
* **STANDARD_ATMOSPHERE (101,325 Pa):** The baseline pressure for Fluid Dynamics (Layer 3) and acoustic wave propagation.