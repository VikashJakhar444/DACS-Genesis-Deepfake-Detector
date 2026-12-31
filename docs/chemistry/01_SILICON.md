# CHEMISTRY MODULE 01: SILICON SENSORS

**Version:** 1.1.0
**Dependencies:** Mathematics Layer (Statistics, Constants)

## 1. Philosophy: The Forgery of the Medium
In Phase 2, we proved that deepfakes hallucinate physical motion and light. In Phase 3, we prove they hallucinate the *recording equipment*. A digital image is not a window into reality; it is a chemical reaction mapped to a grid of silicon. Generative AI creates images out of mathematical latency space. It does not use silicon, and therefore, it leaves no silicon footprint.

## 2. The Color Filter Array (Bayer Grid) Test
A physical camera sensor cannot see color. It is covered by a chemical Bayer Filter (RGGB). Because there are twice as many Green filters as Red or Blue, the camera's image processor must mathematically interpolate (demosaic) the missing colors.
* **The Forensic Protocol:** `bayer_cross_correlation_score()` compares the high-frequency spatial variance (the 2D Laplacian sharpness) of the Green color channel against the Red/Blue channels. 
* **The Deepfake Detection:** AI models (like Midjourney or Sora) generate full RGB arrays simultaneously. They have a spatial variance ratio perfectly hovering around `1.0`. Physical cameras inherently skew this ratio due to the demosaicing algorithm. If the engine detects a ratio of exactly 1.0, the image never passed through a Bayer filter.

## 3. Photo-Response Non-Uniformity (PRNU)

When a camera factory manufactures a silicon wafer, microscopic imperfections cause some pixel wells to trap slightly more or fewer electrons than their neighbors. This creates a fixed, invisible noise pattern (PRNU) over the entire image. It is the ballistic fingerprint of the camera.
* **The Forensic Protocol:** We use `verify_prnu_consistency()` to calculate the Normalized Cross-Correlation (NCC) of the noise residuals extracted from the video frames.
* **The Deepfake Detection:** If an adversary pastes a deepfake face over a real video, the background will maintain a positive PRNU correlation with the camera that shot it. The deepfake face, however, will have a PRNU correlation of `0.0`. The engine mathematically isolates the face as a foreign, synthetic injection.

## 4. Sensor Defect Forensics (The Dead Pixel Test)
Real silicon sensors develop microscopic defects over time, causing pixels to become mathematically "stuck" (dead at 0.0 or hot at 1.0). These defects are spatially pinned across all frames of a video shot with that raw hardware.
* **The Forensic Protocol:** `verify_dead_pixel_persistence()` scans temporal slices of video for exact pixels that remain completely stationary in value across many frames.
* **The Deepfake Detection:** Generative AI models hallucinate every frame independently. They do not simulate hardware degradation. An AI video spanning hundreds of frames will have exactly zero dead pixels, indicating a perfectly synthetic non-physical sensor.