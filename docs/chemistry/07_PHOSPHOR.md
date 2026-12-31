# CHEMISTRY MODULE 07: PHOSPHORS & RE-CAPTURE

**Version:** 1.1.0
**Dependencies:** Mathematics Layer (Signal Processing, Constants)

## 1. Philosophy: The Analog Laundering Trap
The ultimate deepfake attack is the "Analog Hole." An adversary generates a perfect AI audio/video file, plays it on a high-end OLED monitor and studio monitors, and records it with a physical DSLR and microphone. This "launders" the deepfake, embedding it with real lens dispersion, real silicon noise, and real acoustic echo. 
However, a physical camera cannot lie about what it sees. It does not see a human; it sees a grid of glowing diodes. We expose the Analog Hole by mathematically proving the presence of this grid.

## 2. Spatial Aliasing (The Moiré Test)
* **The Forensic Law:** An LCD or OLED screen is a rigid grid of RGB sub-pixels. A camera's silicon sensor is a rigid grid of photon wells. When you photograph a grid with another grid, the geometric mismatch creates Spatial Aliasing, manifesting as a low-frequency optical wave called a Moiré pattern.
* **The Deepfake Detection:** When scanning a suspect video, the engine isolates a region that should be physically smooth (like a person's forehead). It extracts the pixels and runs `detect_moire_interference()`, which pushes the data through a Fast Fourier Transform. Real human skin rolls off smoothly in the frequency domain. A monitor emits a violent, isolated energy spike in the high-frequency spectrum corresponding to its pixel pitch. If this spike is detected, the video is a screen recording of a digital forgery.

## 3. Omega Audit Mitigations (The Fabric False Positive)
* **The Houndstooth Trap:** Any periodic physical structure—such as a pinstripe suit, a brick wall, or a wire mesh—produces a sharp periodic peak in the 2D spatial FFT that is mathematically identical to an OLED monitor's sub-pixel grid. A naive FFT scanner will falsely flag a real person wearing a patterned shirt as a deepfake.
* **The Fix:** The engine deploys a **Zonal FFT Comparison**. A physical shirt occupies a specific spatial scale in the image based on its distance from the lens. A monitor's grid is global and depth-independent. `detect_moire_interference` splits the frame into three horizontal depth zones (Top, Mid, Bottom). If the exact same frequency spike appears in the background zone *and* the foreground zone (Variance < 0.5), it is mathematically proven to be an active emission screen. If the spike is localized, it is passively reflected light from physical fabric.