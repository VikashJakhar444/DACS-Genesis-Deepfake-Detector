# PSYCHOLOGY MODULE 01: STYLOMETRY (LINGUISTICS)

**Version:** 1.1.0 (Codex Compliant)
**Dependencies:** None (Pure Rust standard library)

## 1. Philosophy: The Forgery of Thought
Generative text models (LLMs) do not possess a conscious mind; they are advanced mathematical next-token predictors. Because they are optimized via Reinforcement Learning from Human Feedback (RLHF) to be universally "helpful, clear, and harmless," they inherently deviate from the chaotic, power-law-driven nature of real human linguistics. We can detect the synthetic mind by measuring the "flatness" of its statistical vocabulary.

## 2. Zipf's Law Compliance (The Power-Law Test)
* **The Cognitive Law:** Since 1932, linguistics has established that human language follows a strict power-law distribution (Zipf's Law). The frequency of a word is inversely proportional to its rank. Plotted on a log-log scale, this forms a line with a slope ($\alpha$) near -1.0.
* **The Deepfake Detection:** RLHF training punishes models for using hyper-obscure vocabulary (confusing) and punishes them for repeating simple words too often (robotic). This mathematically flattens their Zipfian distribution, pulling the slope ($\alpha$) down toward 0.7 - 0.85. `verify_zipfs_law()` detects this algorithmic flattening.

## 3. Lexical Burstiness (The Train of Thought Test)
* **The Cognitive Law:** Human working memory is limited. We write in "bursts." We use highly diverse vocabulary when introducing a concept, then fall into repetitive, low-diversity patterns while explaining it. This causes the Type-Token Ratio (TTR) to vary wildly over a document.
* **The Deepfake Detection:** An LLM does not get "tired." It has a constant context window and a constant temperature. Its TTR remains mathematically flat and metronomic throughout a 5,000-word document. `verify_lexical_burstiness()` flags documents with inhumanly low variance in vocabulary richness over time.

## 4. Omega Audit Mitigations
* **The Academic / Legal Text Exploit:** Previous metrics punished flat Type-Token Ratio (TTR) variance, falsely flagging constrained professional writing (e.g., contracts, scientific papers) where humans deliberately suppress vocabulary bursts. DACS mitigates this by analyzing the **Hapax Legomenon Rate** (the percentage of words used exactly once). Even highly disciplined human writing maintains a Hapax rate of 40-60% due to the natural Zipfian tail. LLMs actively suppress this tail (<35%). A document with a flat TTR but a rich Hapax rate is cleared as a human professional.