# PHYSICS MODULE 03: ACOUSTICS

**Version:** 1.1.0 (Omega Patched + Pro Enhancements)
**Dependencies:** Mathematics Layer (Geometry, Constants)

## 1. Philosophy: The Speed of Sound
Light travels at roughly 299,792,458 m/s; for terrestrial distances, it is instantaneous. Sound travels at roughly 343 m/s. This staggering difference means that physics natively watermarks every video containing distant audio events. Deepfakers and Generative AI models focus heavily on lip-syncing, often completely forgetting that audio must obey spatial geometry and thermodynamics.

## 2. Kinetic Acoustics (The Doppler Effect)
When a sound source moves relative to a microphone, the sound waves compress or expand, permanently shifting the pitch of the audio recording.
* **The Forensic Protocol:** We use `dynamics.rs` to track the exact 3D velocity vectors of the speaker and the camera. We feed those vectors into `doppler_shift()`. 
* **Deepfake Detection:** If an AI video shows a vehicle rushing toward the camera, but the mathematical spectrogram extracted by `signal.rs` (Phase 1) remains completely flat, the audio is a synthetic paste. The laws of physics dictate the pitch *must* bend.

## 3. The Studio Illusion (Sabine's Equation)
A common deepfake attack is "Zero-Shot Voice Cloning" (e.g., generating a politician's voice and putting it over a cell phone video). The clone is usually generated in an acoustically "dry" artificial environment.
* **The Forensic Protocol:** Every enclosed room has a mathematically precise reverberation decay time (RT60) based on its volume and material. We calculate `sabine_rt60()` based on the visual walls in the video. We then analyze the audio tail using the `exponential()` distributions from our Math layer.
* **Deepfake Detection:** If the video shows a person in a glass-and-tile bathroom ($RT60 \approx 1.5s$), but the audio track decays instantly like a padded studio ($RT60 \approx 0.2s$), the DACS Engine mathematically flags the environment spoof.

## 4. Attenuation & Latency
If an event happens 34.3 meters away, the sound *must* arrive exactly 0.1 seconds (or approx 3 frames at 30fps) after the visual impact. Furthermore, by the Inverse-Square Law, the amplitude of the sound must decay proportionally to $1/r^2$. The engine uses `time_of_flight()` and `attenuation()` to enforce these physical boundaries rigorously. Instant audio-visual synchronization at long distances is immediate proof of a digital composite.

## 5. Omega Audit Mitigations (Sonic Boom Singularity)
* **The Mach Trap:** If a deepfake inadvertently generates an object moving at or above the speed of sound ($343 m/s$), the denominator in the standard Doppler equation becomes zero or negative. This causes an instantaneous `INFINITY` or `NaN` collapse in the audio forensic pipeline.
* **The Fix:** The engine enforces a strict `MACH_GUARD_FACTOR` ($0.98c$) to clamp the physical calculation, absolutely preventing division by zero. Furthermore, it outputs an `is_supersonic` flag. If the visual velocity estimator trips this flag, the engine records a massive forensic anomaly, as subsonic objects suddenly breaking the sound barrier is a definitive deepfake signature.
* **Absolute Zero Guard:** Added temperature bounds to prevent imaginary/NaN speed of sound calculations.

## 6. Time-Domain Impulse Response Flatness
Real rooms have exponential, diffuse acoustic decays. AI synthesizers generating "reverb" in the frequency domain produce temporally smeared, highly correlated impulses when converted back to the time-domain.
* **Forensic Protocol:** `verify_impulse_response_flatness()` computes the autocorrelation lag-1 ratio of the inverse impulse response. A mathematically flat tail (score $> 0.6$) is a physical impossibility for a natural room, flagging the reverb as an AI-generated frequency-domain hallucination.