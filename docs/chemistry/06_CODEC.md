# CHEMISTRY MODULE 06: COMPRESSION ENTROPY

**Version:** 1.1.0
**Dependencies:** Mathematics Layer (Constants)

## 1. Philosophy: The Scars of Memory
Digital memory is not infinite. Real recording hardware (Cameras, Phones) must instantly compress data using JPEG or MPEG codecs to save it to physical silicon storage. This compression is violent; it permanently carves the image into 8x8 macroblocks and discards data. 
AI models generating raw imagery do not have these scars. When a deepfaker attempts to "compress" their fake video to hide their tracks, they unwittingly compress the real background for a *second* time, creating an unforgeable mismatch in the digital decay.

## 2. Block Artifact Energy (The 8x8 Grid Test)
* **The Forensic Law:** If a file was written by a physical hardware encoder, the mathematical difference between pixels across an 8x8 boundary ($i \bmod 8 = 0$) will be statistically higher than the difference between pixels *inside* the 8x8 block.
* **The Deepfake Detection:** `calculate_block_artifact_energy()` scans the suspect pixels. If an AI generated the face, it will lack the 8-pixel alignment seams. `quantization_mismatch_score()` directly compares the face to the background. If the background shows heavy Macroblock grid scars, but the face shows none, the face is a digitally pasted hallucination (Single vs Double Quantization).

## 3. Omega Audit Mitigations (Macroblock Phase Misalignment)
* **The JPEG Crop Trap:** A known adversarial technique to defeat DCT macroblock analysis is to crop the deepfake image by a non-multiple of 8 (e.g., 3 pixels). This visually changes nothing but shifts the mathematical grid out of phase ($i \bmod 8 \neq 0$), blinding naive block artifact detectors.
* **The Fix:** The engine utilizes a **Phase Discovery Algorithm**. Before calculating artifact energy, it performs a finite difference gradient sweep across all 8 possible spatial offsets ($\phi \in \{0..7\}$). By locking onto the maximum discontinuity, it dynamically recovers the true compression grid regardless of adversarial cropping. As a forensic bonus, if the algorithm returns an offset $\phi > 0$, it mathematically proves the image was manipulated (cropped) after its initial hardware compression.