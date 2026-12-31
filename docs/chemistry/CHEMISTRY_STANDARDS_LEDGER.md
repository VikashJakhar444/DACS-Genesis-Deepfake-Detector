# THE MASTER LEDGER: MATERIAL & CHEMICAL CONSTRAINTS

**System Layer:** 3 (Chemistry)
**Scope:** Exhaustive mapping of all Phase 3 Code Primitives to their Physical/Chemical origins.
**Purpose:** To provide unquestionable legal validity when proving an image lacks a physical hardware footprint.

---

## MODULE 1: SILICON SENSORS (`silicon.rs`)
**Governing Standard:** Solid-State Physics and Signal Processing.

| Code Primitive | Scientific Origin / Chemical Law | Forensic Application |
| :--- | :--- | :--- |
| `SensorProfile` | Photoelectric Effect & Thermodynamics | Defines absolute constraints of physical cameras (electron well depth, thermal read noise limits). |
| `bayer_cross_correlation_score` | Color Filter Array Demosaicing Mathematics | Detects synthetic RGB generation by searching for the mathematical artifacts left by physical RGGB chemical dye interpolation. |
| `verify_prnu_consistency` | Silicon Wafer Manufacturing Defects | Extracts the "ballistic fingerprint" of the camera. Detects localized AI face-swaps by proving the pixels lack the host camera's physical hardware defects. |
| `verify_dead_pixel_persistence` (new) | Physical Hardware Degradation | Scans for mathematically dead or hot pixels stuck across frames. 0 dead pixels in a long video proves a perfectly synthetic non-physical sensor. |

---

## MODULE 2: GLASS DISPERSION (`dispersion.rs`)
**Governing Standard:** Optical Physics and Material Refraction.

| Code Primitive | Scientific Origin / Chemical Law | Forensic Application |
| :--- | :--- | :--- |
| `GlassProfile` | Abbe Number ($V_D$) | Defines the physical dispersion limits of silica glass, preventing division-by-zero mathematical singularities. |
| `expected_chromatic_shift` | Lateral Chromatic Aberration ($\Delta r \approx r/V$) | Calculates the exact radial pixel separation of light wavelengths. Establishes the unforgeable physical baseline for edge-of-frame objects. |
| `chromatic_anomaly_score` | Spatial Composite Detection | Proves local pixel injections (Face-Swaps) by detecting a mismatch between a pasted object's sharpness and the surrounding lens dispersion field. |

---

## MODULE 3: TRANSDUCERS & HARDWARE (`transducer.rs`)
**Governing Standard:** Electroacoustics and Thermodynamics.

| Code Primitive | Scientific Origin / Physical Law | Forensic Application |
| :--- | :--- | :--- |
| `TransducerProfile` | Electromagnetism & Mass | Defines the absolute hardware boundaries of physical recording equipment (Slew Rate, Thermal limits). |
| `transient_acceleration_score` (updated) | Diaphragm Mass & Slew-Rate Normalization | Detects AI (Voice, SFX) infinite-acceleration transients. Uses Full-Scale per Second (FSS) normalization to enforce diaphragm mass limits unconditionally across any arbitrary sample rate. |
| `noise_floor_consistency` | Johnson-Nyquist Thermal Noise | Scans audio "silence" for baseline electron vibration. Perfect variance = 0.0 mathematically proves digital splicing or pure AI generation. |
| `verify_adc_clipping_hard_limit` (new) | Analog-to-Digital Converter Electronics | Real hardware ADCs brickwall clip exactly at 1.0 (0 dBFS). Detects soft-rounding or float overshoots > 1.0 caused by generative AI models. |

---

## MODULE 4: SUBSTRATES & INK (`substrate.rs`)
**Governing Standard:** Photolithography and Material Science.

| Code Primitive | Scientific Origin / Chemical Law | Forensic Application |
| :--- | :--- | :--- |
| `PrintProfile` | Substrate Topography | Defines the absolute physical variance limits of crushed wood fibers (cellulose) and mechanical dot-gain. |
| `verify_halftone_rosette` | CMYK Spatial Frequency | Uses FFT to detect the microscopic periodic ink dots left by physical printheads. 0 spikes = Digitally injected text/fraud. |
| `verify_cellulose_substrate` | Substrate Light Scattering | Scans the document's background variance. Absolute 0.0 variance mathematically proves the file is an AI hallucination or a pure digital vector. |

---

## MODULE 5: OSCILLATORS & TIME (`oscillator.rs`)
**Governing Standard:** Thermodynamics and Piezoelectricity.

| Code Primitive | Scientific Origin / Chemical Law | Forensic Application |
| :--- | :--- | :--- |
| `OscillatorProfile` | Quartz Thermal Drift | Defines the physical Parts-Per-Million (PPM) variance limits of hardware clocks under thermal load. |
| `verify_allan_variance` (updated) | Allan Variance & Median Absolute Deviation (MAD) | Proves timestamps originated from physical vibrating quartz. Uses MAD to filter legitimate Network Time Protocol (NTP) jumps, preventing false positives on production servers. |
| `detect_synthetic_injection` | Thermodynamic Continuity | Scans for abrupt interruptions in the thermal drift curve to pinpoint the exact index of a digitally spliced timestamp or forged log entry. |

---

## MODULE 6: COMPRESSION ENTROPY (`codec.rs`)
**Governing Standard:** Information Theory and Lossy Quantization.

| Code Primitive | Scientific Origin / Chemical Law | Forensic Application |
| :--- | :--- | :--- |
| `calculate_block_artifact_energy` (updated) | Discrete Cosine Transform (DCT) Macroblocks | Dynamically solves for grid phase offset ($\phi$) to neutralize adversarial image cropping. Detects structural 8x8 grid scars left by physical hardware encoders. |
| `quantization_mismatch_score` | Double Quantization (DQ) Discrepancy | Proves localized forgery by detecting a mismatch in compression history (e.g., Background compressed twice, deepfake face compressed once). |

---

## MODULE 7: PHOSPHORS & RE-CAPTURE (`phosphor.rs`)
**Governing Standard:** Optical Interference and Spatial Aliasing.

| Code Primitive | Scientific Origin / Chemical Law | Forensic Application |
| :--- | :--- | :--- |
| `detect_moire_interference` (updated) | Spatial Aliasing & Depth-Stratified Zonal FFT | Eliminates fabric false positives. Proves the "Analog Hole" by verifying that a high-frequency geometric sub-pixel grid is completely invariant across varying physical depth zones. |