# FORENSICS MODULE 07: ENF PROVENANCE (TEMPORAL ANCHORING)

**Version:** 1.0.0 (Codex Compliant - Omega Build)
**Dependencies:** None (Pure Rust Goertzel Algorithm)

## 1. Philosophy: The Forgery of Time and Place
A forensic engine is incomplete if it cannot establish *when* and *where* a recording took place. Because metadata timestamps can be easily altered in a hex editor, DACS GENESIS relies on **Electrical Network Frequency (ENF)**. Every power grid on Earth hums at nominally 50Hz or 60Hz. This hum invisibly permeates indoor audio recordings and lighting.

## 2. The Omega Mitigations
* **The Synthetic Void Trap:** Generative models synthesize audio and video without environmental physics. DACS uses an $O(N)$ zero-dependency Goertzel algorithm to scan the 50Hz and 60Hz bands. If the bands are completely dead, the engine mathematically proves the content was rendered in a digital vacuum, bypassing physical reality.
* **The Perfect Sine Wave Trap:** A sophisticated attacker might inject a 50Hz tone into their deepfake to bypass ENF detectors. However, physical power grids constantly fluctuate to balance continental supply and demand. By measuring the Coefficient of Variation ($CV$) of the ENF energy over time, DACS traps mathematically perfect, non-fluctuating sine waves as artificial injections.
* **Supreme Court Temporal Anchoring:** By outputting the extracted fluctuating ENF trajectory, the Forensic Manifest provides an immutable physical timestamp that can be cross-referenced against historical power grid databases by forensic analysts, satisfying Law 8 (Temporal Entropy Anchor).
