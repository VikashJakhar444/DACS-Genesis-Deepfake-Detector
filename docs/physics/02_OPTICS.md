# PHYSICS MODULE 02: OPTICS & RAY TRACING

**Version:** 1.1.0 (Omega Patched + Pro Enhancements)
**Dependencies:** Mathematics Layer (Geometry, Constants)

## 1. Philosophy: Photons Do Not Lie
Generative AI models (Diffusion, GANs) do not cast light; they approximate shading based on statistical pixel proximity. Therefore, AI-generated images and videos routinely fail global illumination consistency. A shadow on the chin might imply a light source 45 degrees to the left, while the reflection in the eye implies a light source 10 degrees to the right. 

In the real universe, a photon travels in an absolute straight line. By mathematically reverse-engineering the geometry of the light, we expose the forgery.

## 2. Lambertian Reflectance (The Shadow Test)
Lambert's Cosine Law dictates that the diffuse brightness of a surface is directly proportional to the cosine of the angle between the surface normal ($N$) and the light vector ($L$).
* **Equation:** $I = I_0 \cdot \max(0, N \cdot L)$
* **Forensic Protocol:** We extract a 3D topographic mesh of a suspect's face. We sample the brightness of the raw pixels. If `estimate_diffuse_shading()` mathematically proves that the right side of the face *must* be in shadow based on the identified light source, but the pixels are brightly lit, the engine flags a localized illumination violation.

## 3. The Catchlight Test (Corneal Forensics)

This is one of the most devastating weapons against high-end face-swapping (e.g., Roop, DeepFaceLab) and completely synthetic AI faces.
The thin layer of fluid over the human cornea acts as a mathematically perfect spherical convex mirror. It reflects the entire lighting environment (windows, ring lights, the sun).
* **Forensic Protocol:** `verify_corneal_reflection()` maps the eyeball as a strict 3D sphere using `intersect_sphere`. It traces a ray from the camera lens to the white highlight on the eye, bounces it off the calculated surface normal using the Law of Reflection ($\theta_i = \theta_r$), and checks if it hits the established Light Source.
* **The Death Blow:** If the mathematically calculated reflection vector misses the light source, or if the left eye's reflection vector wildly contradicts the right eye's reflection vector (a classic GAN artifact), the engine instantly categorizes the media as synthetic.

## 4. Inverse-Square Attenuation
Light intensity drops exponentially the further it travels from a point source. 
* **Equation:** $Intensity = I / r^2$
* **Forensic Protocol:** We map a light bulb in the background of a video. We measure the brightness of the light hitting a wall 2 meters away, and the brightness hitting the subject's face 4 meters away. If the subject's face is artificially brighter than $1/4$ the intensity of the wall, the subject was artificially composited into the scene post-production.

## 5. Omega Audit Mitigations (Optical Blind Spots)
* **The Internal Origin Trap:** Deepfake mapping often hallucinates the physical camera distance on extreme close-ups, mathematically pushing the ray-tracing origin *inside* the spherical geometry of the subject's eye. A standard ray-tracer discards negative roots (intersections behind the camera), resulting in a "miss" and allowing the deepfake to bypass the Catchlight Test.
* **The Fix:** `intersect_sphere` explicitly calculates the second (positive) exit root. It returns an `is_internal` boolean flag. `verify_corneal_reflection` reads this flag and automatically inverts the biological surface normal, forcing the mathematically perfect reflection of the light source even if the camera is virtually clipping through the cornea.

## 6. Snell's Law (Refraction Integrity)
Generative AI composites habitually ignore the index of refraction at optical boundaries like glass or water, painting light as traveling straight through. 
* **Equation:** $n_1 \sin \theta_1 = n_2 \sin \theta_2$
* **Forensic Protocol:** Using `snells_law_refract()`, we test boundary transmissions. If the AI hallucinates an angle that results in Total Internal Reflection (TIR) when it is mathematically impossible, or fails the expected transmission angle, the composite is a 2D fake lacking Euclidean depth.

## 7. Thermodynamic Planck Blackbody Radiation Envelope
True physical light sources obey the Planck blackbody curve for their declared color temperature. 
* **Forensic Protocol:** Many generative AI lighting models render "white" light with impossible, spectrally flat, or comb-like power distributions. `planck_blackbody_ratio()` evaluates the sampled intensity at two given wavelengths (e.g. 450nm Blue vs 650nm Red) against the theoretical ratio. Smeared/flat spectral lighting ratio ($\approx 1.0$) instantly flags an AI-hallucinated light source.