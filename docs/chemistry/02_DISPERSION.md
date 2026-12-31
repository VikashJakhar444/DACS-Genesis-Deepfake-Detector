# CHEMISTRY MODULE 02: GLASS DISPERSION

**Version:** 1.1.0
**Dependencies:** Mathematics Layer (Constants)

## 1. Philosophy: The Forgery of the Lens
A generative AI has no concept of optical silica. When it renders an image, it renders perfect pixels. Even when AI models attempt to "simulate" lens effects to look more realistic, they apply uniform synthetic blurs that do not obey the geometric laws of refraction. Light must physically bend through curved glass, and that bending leaves an absolute, measurable mathematical trace.

## 2. Lateral Chromatic Aberration (LCA)
Because the refractive index of glass is dependent on the wavelength of light, a lens cannot focus all colors to the exact same convergence point. Blue light (shorter wavelength) bends more sharply than Red light. 
* **The Forensic Law:** At the optical center of an image, all color channels align perfectly ($r = 0$). As you move radially outward toward the edges of the frame, the Red and Blue color channels physically separate from the Green channel. The magnitude of this separation is linearly proportional to the distance from the center and inversely proportional to the glass's Abbe Number ($\Delta r \approx r / V$).
* **The Deepfake Detection:** Face-swaps (e.g., DeepFaceLab, Roop) typically extract a face, manipulate it, and paste it back into the frame. If that face is located in the top-right corner of the video, it *must* exhibit lateral chromatic aberration. `expected_chromatic_shift()` calculates exactly what that smearing should be. `chromatic_anomaly_score()` measures the pixels. If the AI face is perfectly sharp (0.0 shift) while the background tree leaves exhibit a 4.0 pixel shift, the face is mathematically proven to be a digitally injected composite.