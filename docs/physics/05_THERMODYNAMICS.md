# DACS GENESIS: PHYSICS MODULE 5 — THERMODYNAMICS

**Version:** 1.1.0 (Immortal Codex Compliant — Deep Audit Verified)
**Module File:** `src/physics/thermodynamics.rs`

---

## Purpose

Thermodynamics enforces the laws of heat transfer, blackbody radiation, and thermal noise as physical constraints on digital media. Generative AI models construct pixels and waveforms from latent mathematical distributions — they cannot reproduce the precise stochastic thermal noise signatures that emerge from real physical temperature gradients in sensor hardware.

---

## The Governing Law: The Planck Blackbody Radiation Law

Real photographic sensors capture light from surfaces radiating photons according to a precise spectral power distribution governed by:

```
B(λ, T) = (2hc²/λ⁵) × 1/(e^(hc/λkT) - 1)
```

This law dictates that the *color temperature* of a light source determines the exact mathematical curve of its spectral intensity. A camera sensor converts this into a measurable RGB ratio. Forged AI images fail this test because they select lighting colors aesthetically rather than thermodynamically.

---

## Forensic Application

| Standard | What It Proves |
| :--- | :--- |
| **Blackbody Color Consistency** | The ratio of R:G:B channels in illuminated regions must conform to a physically plausible blackbody temperature (2500K – 10000K). AI images hallucinate arbitrary warm/cool tones that mathematically violate Planck's curve. |
| **Thermal Noise Floor Uniformity** | Real CMOS sensors exhibit spatially non-uniform thermal noise (PRNU), dependent on pixel temperature. Perfect flat noise floors indicate a post-hoc injection or a generative origin. |
| **Stefan-Boltzmann Energy Law** | The total radiated power must scale as T⁴. A scene with a bright sun and a freezing foreground subject must maintain the correct luminance differential — AI-generated scenes routinely fail ambient energy balance. |

---

## Immortality Notes

- This module operates entirely on `f64` arithmetic against physical constants from `constants.rs`.
- All division operations are guarded against ε-collision before execution.
- **Version 1.1.0 Audit:** Confirmed that all temperature ratio calculations correctly apply `.max(0.0)` before any logarithm or power root operation.
