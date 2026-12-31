# PSYCHOLOGY MODULE 03: EMOTIONAL PROSODY (AUDIO INTENT)

**Version:** 1.1.0 (Codex Compliant)
**Dependencies:** None (Pure Rust standard library)

## 1. Philosophy: The Forgery of Emotion
In human speech, acoustic features are driven by cognitive and emotional intent. When a human experiences a surge of emotion or urgency, the autonomic nervous system tightens the vocal folds (increasing pitch, $F_0$) and pushes more air from the lungs (increasing amplitude). This creates a mandatory biomechanical coupling. AI Voice Clones (e.g., ElevenLabs) simulate acoustic waveforms based on text tokens. They frequently fail to synchronize these independent acoustic parameters, resulting in "Emotionally Hollow" speech where the pitch signals excitement but the amplitude signals apathy.

## 2. Pitch-Amplitude Coupling (The Intent Test)
* **The Cognitive Law:** Vocal effort dictates that pitch and amplitude are positively correlated in biological speech, though subject to natural organic noise (typically $r \approx 0.3$ to $0.85$). 
* **The Deepfake Detection:** `verify_intent_coupling()` calculates the Pearson Correlation between the $F_0$ contour and the RMS amplitude envelope. If the correlation is near zero, the AI's latent space has decoupled pitch from physical energy. If the correlation is near 1.0, the AI has used a perfect, mathematical modulation multiplier, lacking biological chaos.

## 3. Rhythmic Entropy (The Cognitive Load Test)
* **The Cognitive Law:** Spontaneous human speech is generated simultaneously with thought. Humans experience "Cognitive Load" while searching for words, resulting in highly irregular speech burst durations separated by irregular pauses.
* **The Deepfake Detection:** AI models read pre-generated text. They pause at commas and periods, lacking the mid-thought cognitive hesitations of a real mind. `verify_rhythmic_entropy()` calculates the Coefficient of Variation ($CV$) of continuous speech bursts. A low $CV$ indicates a mathematically metronomic rhythm incapable of human thought generation.

## 4. Omega Audit Mitigations
* **The Tonal Language Exploit:** Global pitch-amplitude correlation fails on languages like Mandarin, where pitch is lexical rather than purely emotional. DACS fixes this by using **Windowed Local Correlation**. It enforces acoustic physics in 250ms bursts, respecting linguistic tone shifts while trapping AI models that generate physically decoupled acoustic envelopes.
* **The Broadcaster Exploit:** Humans reading teleprompters (news anchors) lack spontaneous cognitive load, resulting in low rhythmic variance. DACS fixes this by lowering the coefficient of variation ($CV$) threshold to trap only **Absolute Metronomes** ($CV < 0.05$) and checks for mathematical quantization (exact identical burst durations) which humans cannot physically reproduce.

* **The Flat Affect / Neurodivergence Exploit:** Previous metrics punished voices with low emotional variance, falsely flagging conditions like Parkinson's or Autism. DACS mitigates this via **Causal Phase Consistency**. Instead of requiring emotional variance, it requires biomechanical causality. It mathematically proves via cross-correlation that Amplitude (air pressure) leads Pitch (vocal fold vibration) by 15-80ms. Flat affect humans pass this physics test; AI latent spaces (which generate channels simultaneously) fail it.