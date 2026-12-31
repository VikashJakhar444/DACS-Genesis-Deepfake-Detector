# FORENSICS MODULE 02: COMPRESSION SCARS (QUANTIZATION GHOSTS)

**Version:** 1.0.0 (Codex Compliant - 5x Audited)
**Dependencies:** None (Pure Rust Autocorrelation)



## 1. Philosophy: The Forgery of the Grid
When a digital artifact is saved, compression algorithms (JPEG, MP4, MP3) divide the signal into grids (e.g., $8\times8$ pixel blocks, 1024-sample audio windows) and discard high-frequency data. This leaves a permanent mathematical "scar" at the block boundaries. If a Deepfaker splices an AI face onto a real video, or alters the audio and re-saves it, they overlay a *second* grid on top of the first. DACS detects this forgery by finding overlapping, mathematically conflicting grids.

## 2. The 5x Immortality Protections
* **Format Independence:** The algorithm completely ignores file headers, metadata, and container extensions (`.mp4`, `.jpg`). It operates directly on the decoded raw pixels or PCM audio, guaranteeing it will never break due to a format deprecation.
* **Crop & Shift Immunity:** By using the Autocorrelation of the second derivative, the math is phase-agnostic. It detects the distance between block boundaries, meaning an attacker cannot hide the grid by simply cropping the image by 3 pixels.
* **O(N) Complexity Projection:** To achieve computational minimalism (Law 4), DACS avoids massive 2D Fast Fourier Transforms. Instead, it processes 1D spatial slices, achieving real-time forensic speeds on edge devices.
* **Cross-Modal Universality:** The same mathematical primitive `verify_double_quantization` traps deepfake audio splicing (searching for AAC windowing overlaps) and image/video splicing (searching for DCT block overlaps). 
* **The Aliasing Trap:** The engine calculates the ratio between the primary expected grid and the strongest out-of-phase competing grid. High aliasing ratios act as unforgeable proof of a "Frankenstein" file stitched together from different sources.

## 3. The Omega Mitigations
* **The Neural Compression Exploit:** Future video codecs will abandon DCT macroblocks entirely in favor of Neural Latent Compression. DACS preempts this via **Generation-Agnostic Spectral Slope Verification**. Neural networks unnaturally smooth mid-to-high frequencies, breaking the physical $1/f^\beta$ noise distribution. By comparing the noise variance across multiple octaves (scales), the engine traps the mathematical "kink" left by AI latent compression, surviving the death of grid-based formats like MP4 and JPEG.
