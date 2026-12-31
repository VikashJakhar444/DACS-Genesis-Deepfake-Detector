# BIOLOGY MODULE 02: VASCULAR (CIRCULATORY SYSTEM)

**Version:** 1.1.0
**Dependencies:** Mathematics Layer (Signal Processing, Constants)

## 1. Philosophy: The Forgery of the Heart
Deepfakes emulate the light bouncing off the surface of the skin. They do not simulate the internal fluid dynamics of the body. A living human is a cardiovascular machine; every heartbeat pumps oxygenated blood through the capillary bed of the face. Because hemoglobin mathematically absorbs green light wavelengths, a camera inherently captures this invisible pulse. Generative AI does not have a heartbeat. Its pixels are temporally flat or filled with mathematically random generation noise. 

## 2. Remote Photoplethysmography (The Pulse Test)
* **The Biological Law:** The human cardiovascular band is strictly bounded between ~40 BPM (0.66 Hz) and ~200 BPM (3.33 Hz). A living subject will produce a massive, high-SNR frequency spike in this exact band within the green pixel channel.
* **The Deepfake Detection:** `extract_pulse_frequency_and_snr()` uses the Phase 1 FFT to map the temporal energy of the skin. If the algorithm extracts an SNR below the biological threshold, the pixels are just random diffusion noise. The avatar is a dead algorithmic construct.

## 3. Systemic Vascular Coherence (The Spatial Pump Test)
* **The Biological Law:** The heart is a centralized systemic pump. The capillary beds in the forehead, left cheek, and right cheek are pressurized simultaneously. Their pulse frequencies must mathematically match.
* **The Deepfake Detection:** If a deepfaker attempts to bypass the rPPG test by artificially oscillating the brightness of the video, `verify_cardiovascular_coherence()` will trap them. True biological pulses have an incredibly tight spatial frequency variance (`< 0.05 Hz`). If the forehead is pulsing at 1.2 Hz and the cheek is pulsing at 1.8 Hz, the blood flow is biologically impossible. The video is a synthetic composite.

## 4. Signal Normalization (AC/DC Detrending)
* **The Biological Law:** The variation in skin color due to blood flow (the AC component) is extremely small—often less than 1% of the total reflected light (the DC component). Furthermore, the absolute brightness of the signal depends on environmental lighting, not biology.
* **The Deepfake Detection:** To prevent lighting conditions or head motion from corrupting the pulse analysis, `extract_pulse_frequency_and_snr` performs **AC/DC Normalization** (`(Signal / Mean) - 1.0`) and **Linear Detrending**. This ensures the algorithm is measuring the *percentage change* of hemoglobin absorption, making it robust against dark rooms, bright sunlight, or slow head movements that would otherwise mask the lack of a heartbeat in an AI avatar.

## 5. Hemoglobin Chrominance (Blood vs. Light)
* **The Biological Law:** Hemoglobin has a specific absorption spectrum peaking near 540nm (Green). It absorbs very little light at 660nm (Red). Therefore, a remote photoplethysmography (rPPG) signal must have a significantly higher AC amplitude in the Green channel compared to the Red or Blue channels.
* **The Deepfake Detection:** If a video exhibits a pulse that is identical in magnitude across Red, Green, and Blue channels, it is a Global Illumination artifact (flickering light) or a naive AI oscillation. `verify_hemoglobin_chrominance()` enforces the spectral dominance of Green light, filtering out false positives caused by environmental lighting changes.

## 6. Omega Audit Mitigations (The Melanin Exploit)
* **The Racial Bias Trap:** High melanin content (dark skin) strongly absorbs green light (540nm). Systems relying solely on the green channel for rPPG will fail to detect heartbeats in dark-skinned subjects, flagging them as deepfakes. This is a critical forensic failure.
* **The Fix:** The engine employs **Adaptive Chromatic Weighting**. It calculates a Skin Tone Index (STI) based on the ratio of Green/Red DC reflectance. It then dynamically mixes the AC signals: prioritizing Green for low-melanin subjects (better hemoglobin contrast) and Red for high-melanin subjects (better skin penetration). This ensures the "Heartless" flag is reserved only for true synthetic avatars, regardless of human phenotype.

## 7. Omega Audit Mitigations (The 60Hz Grid Hum Exploit)
* **The Flicker Trap:** Indoor lighting (AC Mains) flickers at 50Hz or 60Hz. At standard camera framerates (e.g., 24fps, 30fps), this high-frequency flicker aliases down into the low-frequency cardiac band (0.66Hz - 3.33Hz), creating false-positive "heartbeats" in inanimate objects or dead pixels.
* **The Fix:** The engine employs a **Digital IIR Notch Filter**. It calculates the exact aliased frequency of the mains hum based on the input sample rate. If that alias falls within the biological cardiac band, the filter surgically removes it (and only it) from the signal path before FFT analysis. This ensures that a detected pulse is biological hemoglobin absorption, not a flickering lightbulb.