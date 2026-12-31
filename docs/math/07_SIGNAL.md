# MODULE 07: SIGNAL PROCESSING

**Version:** 1.1.0 *(Deep Audit Hardened — 2026-03-01)*
**Dependencies:** None

## 1. Philosophy: The Invisible Signatures
A deepfake video looks terrifyingly real to the human eye. An AI voice clone sounds authentic to the human ear. However, digital sensors capture mathematical data far beyond our biological limits. Advanced signal processing allows the DACS Engine to mathematically "see" sound and "hear" pixels by shifting raw data into the Frequency Domain.

## 2. Complex Numbers
We implemented the `Complex` struct ($a + bi$) completely from scratch without external crates. Why? Because the mathematics of frequencies relies heavily on circular rotation and phase, which is perfectly described by Euler's formula on the complex plane. 

## 3. The Fast Fourier Transform (FFT)

The Cooley-Tukey Radix-2 FFT algorithm transforms a continuous signal from the Time Domain (Amplitude over milliseconds) into the Frequency Domain (Power over Hertz). It operates efficiently in $O(N \log N)$ time.
* **The Reality Rule:** Human biological vocal cords inevitably produce organic harmonic overtones. If a human sings a fundamental note at 440Hz, the physical tract simultaneously produces mathematically linked resonance at 880Hz, 1320Hz, etc. 
* **Deepfake Detection:** Generative AI Voice Models almost universally fail to perfectly replicate these high-frequency harmonic chains. They frequently introduce "spectral gaps" or uniform synthetic "hiss." By passing a suspect audio clip through `power_spectrum()`, we extract the exact frequency footprint and pass it to the Statistical Judge (Module 4) to unequivocally catch the forgery.

## 4. Signal Analysis Toolkit

### 4.1 Anti-Leakage (Windowing)
If we run a raw FFT on an arbitrarily sliced 1-second audio clip, the sudden digital cut-off at the edges creates mathematical "noise" that does not actually exist in the physical recording. To prevent this contamination, we multiply the audio slice by a **Hann or Hamming Window**. This explicitly fades the edges to absolute zero, ensuring the FFT engine only extracts the true, uncontaminated frequencies.

### 4.2 Signal Reconstruction (iFFT)
The **Inverse Fast Fourier Transform** (`ifft`) perfectly reverses the transformation from the Frequency Domain back to the Time Domain. In deepfake forensics, we use this to mathematically isolate digital anomalies. 
* *Forensic Utility:* If we detect a mathematically impossible frequency spike at exactly 15kHz, we can zero-out (delete) the "real" human voice frequencies in the spectrum, run `ifft`, and reconstruct just the isolated synthetic AI artifact into an audio file for playback and auditory proof.

### 4.3 MFCC (The Mathematical Ear)
An AI can easily mimic the fundamental *pitch* of a celebrity's voice, but mimicking the exact biological 3D shape of their throat and nasal cavity is exponentially harder. 
* **Mel Scale:** Human ears hear logarithmically (we can easily distinguish 100Hz from 200Hz, but we cannot easily distinguish 10,000Hz from 10,100Hz). `freq_to_mel` translates raw machine Hz into this biological perceptual scale.
* **DCT-II (Discrete Cosine Transform):** The DCT mathematically isolates the "envelope" of the sound, yielding the Mel-Frequency Cepstral Coefficients (MFCCs). 
    * *Deepfake Rule:* If a voice clone has perfect pitch but the extracted MFCCs indicate a mathematically impossible vocal tract shape, it is unequivocally an AI Voice Clone.

## 5. 2D Signal Processing (Spatial Frequencies)

Audio is 1D (Amplitude over Time). Images are 2D (Brightness over Space). An image can also be transformed into the Frequency Domain.

* **`fft_2d()`:** Slices an N-Dimensional Tensor (Image/Frame) and recursively applies the Radix-2 FFT across all rows, then all columns. This shifts the 2D image from Spatial coordinates (x, y) into Spatial Frequencies (u, v).
* **Deepfake Usage:** Generative models like Stable Diffusion and Midjourney leave distinct, artificial grid-like patterns in the high-frequency domain due to their upsampling convolutions. When passed through `fft_2d()`, these microscopic artifacts mathematically "light up" in the four corners of the frequency spectrum. Human skin never produces these patterns natively.

## 6. Omega Audit Mitigations (Mathematical Purity)

### 6.1 Spectral Energy & Normalization
If the raw mathematics of the audio pipeline drift across different frames, the Statistical Judge will flag a real video as a deepfake (False Positive). We implemented two critical mathematical laws to prevent this.
* **Pre-Padding Windowing & Energy Compensation:** Standard FFT requires perfect power-of-2 input arrays. If you pad an audio clip with zeros, then apply windowing, you warp the frequency energy bins. `power_spectrum()` strictly applies the Hann window *before* zero-padding, and mathematically scales the magnitude by `2.0 * (N_padded / N_original)`. This guarantees exact spectral energy preservation.
* **DCT-II Orthonormal Scaling:** We mathematically enforce orthonormal scaling on the components ($1/\sqrt{N}$ for DC, $\sqrt{2/N}$ for AC). This allows the engine to accurately compare the MFCCs of a 1-second audio clip directly against a 1-minute clip without magnitude drift.

### 6.2 Deep Audit Hardening (OMEGA PATCH 4.0)

* **The FFT Power-of-2 Trap:** The Fast Fourier Transform (Cooley-Tukey algorithm) is mathematically undefined for any signal length $N$ that is not a true power of 2 ($2, 4, 8, 16...$). Calling `fft()` on a 500-sample array produces silent, mathematically invalid frequency spikes with zero internal panics.
* **The Fix (OMEGA 4.0):** Added a definitive guard: `if !n.is_power_of_two() { return vec![]; }` at the absolute entry point of the recursive transform. Graceful degradation requires DACS to yield an empty spectrum over a corrupted spectrum.
* **Real Signal Reconstructive Helper:** Added `ifft_real()` to discard $0i$ imaginary terms and perfectly recreate real $f64$ waveforms. 