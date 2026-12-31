# FORENSICS MODULE 06: ANALOG RE-CAPTURE (THE ANALOG HOLE)

**Version:** 1.0.0 (Codex Compliant - Omega Build)
**Dependencies:** None (Pure Rust standard library)

## 1. Philosophy: The Physics of the Screen
When an adversary uses the "Analog Hole" (recording a deepfake playing on an iPad using a real physical camera), they successfully destroy the digital compression scars (like DCT blocks). However, they introduce the physics of optical re-capture. A physical monitor is a discrete grid emitting light in pulses. A camera is a discrete grid absorbing light in shutters. DACS mathematically proves the collision of these two discrete systems.

## 2. The Omega Mitigations
* **Temporal Flicker Aliasing:** Detects the "beat frequency" between a monitor's refresh rate and a camera's shutter speed by running temporal autocorrelation on the mean frame luminance, exposing an artificial pulse that cannot exist in sunlight.
* **Spatial Moiré Interference:** Isolates the high-frequency sub-pixel emission grid of the monitor using the discrete second derivative, proving the image contains a rigid, microscopic grid structure foreign to natural physics.
