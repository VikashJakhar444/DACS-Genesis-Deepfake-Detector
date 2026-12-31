# MODULE 04: FORENSIC STATISTICS

**Version:** 1.1.0 *(Deep Audit Hardened — 2026-03-01)*
**Dependencies:** Module 01 (Constants)

## 1. Philosophy: The Judge
Physics dictates how objects *should* behave. Statistics tells us if the data *actually* matches that behavior. Deepfakes are, at their core, statistical approximations of reality. By running rigorous statistical forensics on the raw data stream, we expose the underlying approximation.

## 2. Information Theory (Shannon Entropy)

Generative Adversarial Networks (GANs) and Diffusion models notoriously struggle to perfectly replicate high-frequency chaotic data (like microscopic skin pores, fabric textures, or individual strands of hair).

We calculate Shannon Entropy using the mathematical formula:
$$H(X) = - \sum p(x) \log_2 p(x)$$

* **The Reality Rule:** Real textures have high entropy due to micro-chaos. AI generation is inherently "lazy" and produces lower-entropy, mathematically smoothed textures. If the calculated entropy of a suspect facial region drops below `THRESHOLD_SKIN_ENTROPY` (defined in Module 01), the engine flags it as a synthetic "smoothing" artifact.

## 3. Relational Forensics (Correlation)

Deepfakes often paste a new mouth onto a face, driven by a completely separate synthesized audio track. To catch this, we must measure the relational synchronization between different data streams.
* We use the **Pearson Correlation Coefficient** to compare the volume waveform of the audio against the vertical pixel displacement of the jaw.
* **The Reality Rule:** `1.0` = Perfect Lip Sync. `0.0` = Disconnected Audio/Video. If the jaw moves dramatically but the mathematical correlation to the audio wave plummets to 0.0, the audio and video were generated separately. **FAKE.**

## 4. Advanced Noise Forensics (Kurtosis & Skewness)

Sophisticated deepfakers know that AI generates overly smooth skin. To hide this, they artificially add "grain" or "noise" over the final video composition.
* Real camera noise is physically bounded (photon shot noise, thermal resistance noise) and has a specific mathematical footprint known as **Kurtosis** (the "tailedness" of the distribution) and **Skewness** (the asymmetry of the distribution).
* **The Reality Rule:** Injected software noise often uses flawed random number generators or pure uniform/Gaussian distributions. This results in mathematically incorrect Skewness or Excess Kurtosis values when compared against the rest of the unmanipulated frame. The engine detects this mismatch.

## 5. Data Binning (Histograms & PDFs)

You cannot calculate the exact Information Entropy of a raw, continuous analog signal. You must first understand its distribution across discrete states.
* **The Process:** We take an area of skin (e.g., 1000 pixels). We define `min = 0.0` (pure black) and `max = 1.0` (pure white), and divide the spectrum into 256 `bins`.
* `histogram()` iterates over the data and counts exactly how many pixels fall into each brightness level.
* `to_probabilities()` converts those raw counts into a Percentage / Probability Density Function (e.g., "5% of pixels are at exactly brightness level 128").
* **Deepfake Detection:** We pass this finalized probability array directly to `shannon_entropy()`. If the AI generated the skin, the histogram will be too "clumped" (resulting in mathematically low entropy). Real physical skin has micro-shadows and highlights spread across many bins (high entropy).

## 6. Robust Statistics — Median & MAD

Standard statistics like mean and variance are not resistant to adversarial manipulation. A deepfaker who knows we check the average pixel intensity can strategically hallucinate a cluster of pixels around the mean to fool it.

* **`median()`:** The middle value of a sorted dataset. Resistant to up to 50% adversarial corruption — an attacker would need to manipulate more than half the data to shift the median.
* **`mad()` (Median Absolute Deviation):** The median of the absolute deviations from the median. The single most robust measure of spread in statistics.
    * *Deepfake Rule:* An AI-hallucinated facial region will scatter outlier pixels in ways that variance cannot expose, but which the MAD catches precisely because it is not distorted by those same outliers.

## 7. Generative Text Detection — Markov Chain Predictability

Language models generate text by sampling from a learned probability distribution over tokens. This mathematical process leaves a measurable forensic signature.

* **`markov_chain_predictability(tokens, vocab_size)`:** Builds a 1st-order Markov transition matrix over the observed token sequence. For each transition `A → B`, computes `P(B|A)`. Averages the probability over all observed transitions.
    * *Deepfake Rule:* Human writing has low average transition probability — we choose diverse, contextually surprising words. LLM-generated text has high average transition probability — the model always picks the highest-probability next token. A score near `1.0` flags AI generation. A score near `0.0` is authentic human writing.

## 8. Deep Audit Mitigations (OMEGA PATCH 5.1)

* **The Markov OOM Trap:** The transition matrix allocation is `vocab_size × vocab_size × sizeof(u32)`. For a vocabulary of 1,000,000 tokens (standard in modern LLMs), this allocates `4 TB` of memory — an instant system kill.
* **The Fix (OMEGA 5.1):** A hard vocabulary cap of `VOCAB_CAP = 4096` is enforced. This caps the matrix at `4096 × 4096 × 4 = 64 MB` — safe under any condition. Tokens with values ≥ 4096 are gracefully skipped without affecting statistical validity of the observed transitions.

> **Known Limitation (S-1):** `variance()` uses population variance (divides by `N`). Forensically, Bessel's correction divides by `N-1` (sample variance). The difference is negligible for DACS signal windows, which always operate on sample sizes >> 30. This is documented as a known limitation, not a defect.