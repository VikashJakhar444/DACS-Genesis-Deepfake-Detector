# PHASE 6 DIGITAL FORENSICS: SensorPRNU (Photo-Response Non-Uniformity)

**Classification:** LAW 11 & LAW 9 ENFORCEMENT (Physical Noise)
**Status:** DACS IMMORTALITY CODEX - V2.0 COMPLIANT
**Version:** 1.1.0

## Mathematical Underpinnings
Every digital image created by a physical camera contains a unique, imperceptible noise signature called Photo-Response Non-Uniformity (PRNU). This originates from microscopic variations in the silicon lattice of the CMOS/CCD sensor during manufacturing.

PRNU is a constant multiplicative noise factor:
`I(x,y) = I_0(x,y) + I_0(x,y) * K(x,y) + N(x,y)`
Where `K(x,y)` is the permanent hardware PRNU mask, `I_0` is the ideal noiseless image, and `N` is thermal noise.

## 0% Synthetic, 100% Deterministic Attack Vectors
Generative models (GANs, Diffusion) construct images procedurally from latent space. They do not possess a physical silicon die, and therefore they cannot generate an authentic PRNU noise map.
1. **The Smoothed Void:** The image is completely mathematically clean. Zero PRNU existence. (AI Generation)
2. **The Incoherent Splice:** A face is swapped into a photograph. The background contains the real PRNU of the host camera, but the face contains *no* PRNU (or the mismatched PRNU of a different origin). (Deepfake Injection / Forgery)

## The DACS Hardening
DACS isolates the high-frequency PRNU layer via a [1, -2, 1] wave-filter approximation (without external FFT crates).
It chops the extracted grid into macroscopic patches and calculates the **Photo-Response Variance Coherence (Coefficient of Variation)**.
*   **Real Media:** Variance of the PRNU noise is globally constant across the entire image (low CV).
*   **AI Media:** Variance wildly fluctuates or is entirely absent at boundaries (high CV).

## Law 5 Survivability (Graceful Degradation)
`sensor_prnu.rs` uses `.max(0.0)` wrappers around all variance deductions to prevent mathematical `NaN` propagation against `-0.0` floating-point traps. If the image is smaller than the grid dimension requested, the standard gracefully aborts with `0.0`.
