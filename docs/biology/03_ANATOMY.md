# BIOLOGY MODULE 03: ANATOMY (MUSCULOSKELETAL)

**Version:** 1.1.0
**Dependencies:** Mathematics Layer (Statistics)

## 1. Philosophy: The Forgery of the Skeleton
A human face is not a floating texture; it is a mechanism of pulleys (muscles) draped over a rigid frame (skull). Generative AI treats the face as a fluid image, often allowing bones to warp or drift frame-by-frame. It also struggles with **Muscle Synergism**—the biological law that certain muscles must fire together due to hardwired neurological pathways (e.g., the Duchenne Smile). We detect deepfakes by proving the subject violates the rigidity of calcium and the interconnectedness of the facial muscles.

## 2. Cranial Rigidity (The Bone Lock Test)
* **The Biological Law:** The distance between fixed bony landmarks (like the inner corners of the eyes or the width of the nose bridge) is constant. These points are anchored to the skull.
* **The Deepfake Detection:** `verify_cranial_rigidity()` tracks the ratio of these distances over time. While perspective changes can cause minor mathematical variance, deepfakes exhibit "drifting" or "breathing" where the bone structure expands and contracts. If the variance exceeds the `rigid_bone_limit`, the subject is composed of digital rubber, not bone.

## 3. FACS Kinematics (The Duchenne Marker)
* **The Biological Law:** The Facial Action Coding System (FACS) maps human expressions. A genuine smile involves the **Zygomaticus Major** (Action Unit 12) and the **Orbicularis Oculi** (Action Unit 6). The Limbic system fires them simultaneously.
* **The Deepfake Detection:** Re-enactment deepfakes (like those used in fraud) often drive the mouth using a puppet master's voice/video but leave the upper face static. `verify_muscle_synergism()` checks for this disconnection. If the mouth smiles broadly but the eyes remain dead (no contraction), the subject is a puppet.

## 4. Bilateral Symmetry (The Mirror Test)
* **The Biological Law:** Biological organisms exhibit fluctuating asymmetry. The left and right sides of the human face are never identical clones. This is due to environmental stressors during developmental instability in the womb.
* **The Deepfake Detection:** Computer-generated imagery (CGI) and efficient AI models often default to perfect symmetry to reduce computational load or satisfy "beauty" weights in the latent space. `verify_biological_asymmetry()` measures the geometric error between the left face and the mirrored right face. If the error is zero (or statistically negligible), the face is a mathematical construct, not a biological one.

## 5. Omega Audit Mitigations (The Stroke/Bell's Palsy Exploit)
* **The Medical Ethics Trap:** Previous algorithms flagged any high-asymmetry face as a "failed deepfake." This incorrectly identified stroke survivors and Bell's Palsy patients (who have permanent facial droop) as synthetic.
* **The Fix:** The engine now enforces **Temporal Asymmetry Stability**. It distinguishes between **Pathological Asymmetry** (High Magnitude + Zero Variance) and **Generative Artifacts** (High Magnitude + High Variance). If a face is crooked but the crookedness is mathematically frozen over time, it is classified as a valid medical condition. If the crookedness jitters, it is classified as a synthetic hallucination.