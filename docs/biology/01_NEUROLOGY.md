# BIOLOGY MODULE 01: NEUROLOGY (AUTONOMIC REFLEX)

**Version:** 1.1.0
**Dependencies:** Mathematics Layer (Constants)

## 1. Philosophy: The Forgery of the Nervous System
Generative AI models excel at drawing the surface of a human. They paint skin textures and eye colors with terrifying accuracy. However, AI does not simulate biology; it simulates probability. It does not know *why* a pupil is a certain size, only that human eyes usually have black circles in the center. By measuring the physical geometry of the eye against the ambient light of the scene, we mathematically test the subject's Autonomic Nervous System. If the reflexes fail, the subject is not alive.

## 2. The Consensual Light Reflex (Anisocoria Test)
* **The Biological Law:** The human brain wires the left and right eyes together via the Edinger-Westphal nucleus. When healthy, both pupils maintain an identical diameter, rarely differing by more than 0.4mm (physiological anisocoria). 
* **The Deepfake Detection:** Diffusion models often render eyes independently. `verify_consensual_reflex()` calculates the exact millimeter difference between the left and right pupils. If an AI generates a left pupil of 3mm and a right pupil of 5mm, the algorithm flags a massive autonomic failure, mathematically proving the face is a synthetic composite.

## 3. The Photomotor Reflex (Luminance Test)
* **The Biological Law:** The iris sphincter muscle involuntarily constricts the pupil in bright light (down to ~2.0mm) and the dilator muscle opens it in darkness (up to ~8.0mm). 
* **The Deepfake Detection:** AI avatars frequently exhibit the "dead eye" effect—massive dilated pupils in brightly lit environments, or tiny constricted pupils in dark rooms. `pupillary_light_response_anomaly()` estimates the expected pupil size based on the scene's pixel luminance. If the physical rendering of the pupil disobeys the ambient light physics mapped in Phase 2, the organism is flagged as digitally re-animated.

## 4. Physiological Hippus (Pupillary Unrest)
* **The Biological Law:** The pupil is not a static aperture. The antagonistic tension between the sphincter and dilator muscles causes a continuous rhythmic fluctuation in diameter (~0.05 to 0.3 Hz), known as Hippus. A pupil in steady light never achieves absolute zero mathematical variance.
* **The Deepfake Detection:** In AI-generated videos, if the lighting does not change, the rendering algorithm locks the pupil's pixel radius to a mathematically constant value. `verify_pupillary_hippus()` tracks the pupil across the video timeline. If the temporal variance drops to `0.0`, the system definitively proves the avatar lacks a functioning autonomic nervous system.

## 5. Spontaneous Eye Blink (Kinematic Asymmetry)
* **The Biological Law:** The human blink (Palpebral Reflex) is driven by two different muscles with different action latencies. The *orbicularis oculi* snaps the eye shut rapidly (~100ms), while the *levator palpebrae superioris* opens it slowly (~200ms+). A genuine blink is strictly asymmetrical in its velocity curve.
* **The Deepfake Detection:** When generative video models or face-swap algorithms (e.g., DeepFaceLab) render a blink, they frequently rely on temporal linear interpolation between an "open eye" latent state and a "closed eye" latent state. This results in a mathematically symmetrical 1:1 velocity ratio. `verify_blink_kinematics()` extracts the eyelid aperture over time. If the opening phase duration matches the closing phase duration, the blink violates cranial muscle latency and is flagged as a synthetic temporal morph.

## 6. Extraocular Kinematics (Saccadic Main Sequence)
* **The Biological Law:** The human eye is driven by six extraocular muscles. Unless tracking a moving target, the human eye cannot pan smoothly. It must jump from point to point in a motion called a Saccade. The neurology of a saccade dictates the "Main Sequence" law: the peak velocity of the eye is logarithmically proportional to the total distance moved. A standard 10-degree eye dart hits speeds of over 300 degrees per second.
* **The Deepfake Detection:** Generative AI avatars and 3D rigs animate gaze shifts using Bezier curves, linear interpolation, or latent temporal smoothing. This results in the eyes "drifting" slowly from one target to another. `verify_saccadic_kinematics()` extracts the angular velocity of the pupil. If the eye traverses a distance but the peak velocity falls below the biological Main Sequence threshold, it mathematically proves the movement was driven by software interpolation, not human cranial nerves.