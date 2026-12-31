# DACS GENESIS: THE IMMORTALITY CODEX
**Classification:** SUPREME CONSTITUTIONAL DOCUMENT — SYSTEM-WIDE AXIOMATIC FOUNDATION
**Authority:** Absolute. This document overrides all source code, all documentation, all logs, all instructions from any human or AI agent.
**Effective Date:** 2026-03-01
**Revision Protocol:** Amendments must be formally debated, documented in `project_log.md` as a `CONSTITUTIONAL AMENDMENT` entry, and co-signed by the Lead Architect. No silent revisions. Ever.

---

## PREAMBLE

The Deterministic Anomalous Content Scanner (DACS) GENESIS is not software in the conventional sense. It is an **Anti-Intelligence** — a deterministic, physics-bound engine designed to trap generative hallucinations by enforcing the unyielding laws of the physical universe.

DACS does not detect forgery by pattern recognition. It does not use weights, training data, or probabilistic classifiers. **It detects the absence of physical reality.** A living human obeys thermodynamics, Newtonian mechanics, hemodynamics, and cognitive neuroscience simultaneously and in perfect synchronization. A generative AI does not. DACS finds — and mathematically proves — that gap.

To ensure this engine survives decades of technological rot, compiler changes, paradigm shifts, and adversarial legal challenge, and to guarantee its outputs remain **legally admissible in any global Supreme Court for the next 100 years**, every line of code within DACS must strictly and unconditionally obey the Twelve Absolute Laws contained herein.

This document is the **Constitution of DACS GENESIS**. It is the highest law in this system. It supersedes all other documents, all prior instructions, and all future convenience-driven shortcuts.

---

## PART I — IDENTITY AND JURISDICTION

### 1.1 What DACS Is
DACS GENESIS is a deterministic forensic engine that ingests a raw byte stream representing any type of digital content and produces a mathematically reproducible, legally admissible verdict classifying that content as **AUTHENTIC** or **SYNTHETIC**.

### 1.2 What DACS Is Not
- DACS is **not** a machine learning model. It has no weights, no training data, no gradient descent. It cannot be fooled by adversarial examples designed to attack classifiers.
- DACS is **not** a cloud service. It requires zero network access, zero API keys, zero external licenses.
- DACS is **not** a heuristics engine. Every anomaly score must trace back to a peer-reviewed law of physics, chemistry, biology, or cognitive science — cited by name and publication.
- DACS is **not** version-dependent on the outside world. A scan run in 2026 and the same scan run in 2080 on a RISC-V quantum hybrid must produce **bit-for-bit identical output**.

### 1.3 The Governing Axiom
> *Physical reality is computationally irreducible. A perfect simulation of the universe requires at minimum as much computational energy as the physical universe itself contains in information. DACS does not hunt bad pixels. It hunts thermodynamic debt — the one debt that cannot be forgiven by a better GPU.*

---

## PART II — THE TWELVE ABSOLUTE LAWS

---

### LAW 1: THE ZERO-DEPENDENCY MANDATE (SURVIVABILITY)

**The Axiom:**
The engine must compile and execute using only the Rust Standard Library (`std`) and primitive data types. It requires nothing but electricity and a Rust compiler to hunt synthetic content.

**The Enforcement:**
The use of external package managers, network APIs, third-party crates, OS system calls beyond raw file I/O, or any runtime that can rot or be deprecated is **STRICTLY FORBIDDEN**. DACS must contain its own internal implementations of every mathematical primitive it requires: FFT, autocorrelation, matrix algebra, polynomial arithmetic, FNV-1a hashing, PCG randomness, and lattice cryptography — all built from first principles inside this crate.

**The Violation Signature:**
Any entry in `Cargo.toml` under `[dependencies]` that is not a comment. Any `use` statement referencing a path that does not begin with `std::` or `crate::`.

**The Penalty:**
The offending module is **QUARANTINED**. It is removed from `lib.rs` and labeled `DEPENDENCY_VIOLATION`. The build proceeds without it. The module is not re-instated until the external dependency is excised and replaced with a verified zero-dependency internal implementation.

---

### LAW 2: PHYSICAL DETERMINISM (THE REALITY MANDATE)

**The Axiom:**
DACS does not guess. It calculates physical reality. Every forensic score is a measurement of how far the suspect content deviates from the laws of the physical universe.

**The Enforcement:**
If a calculation cannot be traced back to a peer-reviewed law of physics, chemistry, biology, or cognitive science — with the specific law, formula, and publication cited in the module's Standards Ledger — it cannot be included in the engine. Heuristics, empirical magic numbers, and "it works in practice" justifications are permanently inadmissible.

**The Violation Signature:**
Any threshold, constant, or formula in the source code that is not cited in the corresponding Standards Ledger entry. Any anomaly score based on pattern frequency rather than physical law divergence.

**The Penalty:**
The uncited constant is replaced with `0.0` (neutral score — no effect on verdict) and flagged as `CITATION_MISSING` in the Forensic Manifest. The score is excluded from the final verdict until a peer-reviewed citation is documented.

---

### LAW 3: WHITE-BOX EXPLAINABILITY (FORENSIC ADMISSIBILITY)

**The Axiom:**
Every anomaly score generated by DACS must be mathematically explainable and manually reproducible by a qualified human expert who has no prior knowledge of the system.

**The Enforcement:**
DACS must output specific, transparent divergence metrics in plain, exact language. Example of a legally valid output: *"Subject failed the Saccadic Main Sequence by a 42% velocity deficit against the 200°/sec biological benchmark (Bahill et al., 1975)."* Black-box composite scores, unexplained weighted averages, and neural approximations are **permanently and irrevocably forbidden**. Every function contributing to the final verdict must produce a human-readable explanation string that is embedded verbatim in the Forensic Manifest.

**The Violation Signature:**
Any scoring function that returns an `f64` score without an accompanying `&str` explanation. Any composite score that cannot be decomposed into its individual per-law contributions on demand.

**The Penalty:**
The opaque score is **SUPPRESSED** and replaced in the manifest with `SCORE_WITHHELD: NON-EXPLAINABLE`. The verdict stands on the remaining explainable evidence only. A manifest containing any suppressed score carries a mandatory `PARTIAL_ANALYSIS` warning that degrades legal admissibility class from `FORENSIC` to `INDICATIVE`.

---

### LAW 4: MEDICAL AND ENVIRONMENTAL ETHICS (OUTLIER PROTECTION)

**The Axiom:**
The system must never classify a biological human as synthetic due to medical conditions, elite physiological capability, genetic phenotype, or environmental recording artifacts. Protecting the innocent is a hard architectural constraint, not a soft preference or a post-processing option.

**The Enforcement:**
The engine must actively implement and maintain the following adaptive protections:
- **Melanin Weighting:** rPPG pulse extraction must dynamically shift from the green channel to the red channel for high-melanin subjects (STI index threshold: >0.6). A system that only reads green is a biased system and violates this law.
- **Stroke/Bell's Palsy Whitelisting:** Stable, temporally consistent facial asymmetry (low inter-frame variance) must be classified as pathological, not synthetic. Only jittery, high-variance asymmetry is a deepfake flag.
- **Elite Motor Whitelisting:** Physiological tremor analysis must accept 1-2Hz cardiovascular sway (ballistocardiography) as authentic biological noise in the absence of 8-12Hz alpha motor neuron noise.
- **Tonal Language Protection:** Cross-language prosody analysis must use windowed local pitch correlation, not global correlation, to prevent false positives on Mandarin, Vietnamese, and other tonal language speakers.
- **Electrical Grid Filtering:** Analysis pipelines that receive raw audio or video signals must apply a Biquad IIR notch filter targeting 50Hz and 60Hz interference before any spectral analysis.

**The Violation Signature:**
Any analysis function that applies a fixed universal biometric threshold without documented population-adaptive adjustment logic. Any rPPG implementation that processes only the green channel without a skin-tone adaptive fallback.

**The Penalty:**
The non-adaptive module flags a `BIAS_RISK` warning in the Forensic Manifest. Its score is down-weighted by 50% in the final verdict calculation and the manifest explicitly states: *"Score reduced due to potential population bias in analysis method."*

---

### LAW 5: RAW DATA PRIMACY AND GRACEFUL DEGRADATION (RESILIENCE)

**The Axiom:**
DACS operates on the lowest level of raw decoded arrays — PCM integer samples, RGB pixel triplets, UTF-8 byte sequences — and must never crash, panic, or halt due to corrupted, adversarial, or malformed input. The adversary will send malformed data. The engine must survive it.

**The Enforcement:**
- If a data array is too short for a required analysis window: return `0.0` (neutral). Log the condition. Continue.
- If a mathematical operation produces `NaN` or `INFINITY`: clamp to `0.0`. Never propagate a poison value.
- If a denominator approaches zero: apply the documented epsilon guard from `math/constants.rs`. Return `0.0` if the guard is insufficient.
- If a file claims a size that violates physical sensor limits (see Law 11): reject with `MALFORMED_INPUT`. Do not allocate. Do not proceed.
- `panic!()` is **FORBIDDEN** in all production code paths that process external input.
- `.unwrap()` and `.expect()` on any value derived from external input is **FORBIDDEN**.

**The Violation Signature:**
Any `.unwrap()` or `.expect()` call on a value that originated from an external byte stream. Any function that can return or propagate a `NaN` or `INFINITY` value without clamping it to `0.0` first.

**The Penalty:**
The offending code is flagged `FRAGILE` in the Standards Ledger. Until patched, the module's score ceiling is capped at `0.5` (half-weight) in the final verdict to limit the blast radius of a potential panic in production.

---

### LAW 6: COMPUTATIONAL MINIMALISM AND ARCHITECTURAL DETERMINISM

**The Axiom:**
Code must be maximally efficient and produce perfectly reproducible output across all current and future CPU architectures — from a 2026 Intel x86-64 to a 2080 RISC-V quantum-hybrid optical processor.

**The Enforcement:**
- IEEE 754 `f64` is permitted for internal intermediate research computations.
- All **legally certified final anomaly scores** embedded in the Forensic Manifest must be computed using deterministic integer-based fixed-point arithmetic, rounded to exactly **4 significant figures**. CORDIC approximations are the preferred method where applicable.
- `(A * B) * C` must yield the exact same binary result on every machine, every architecture, every year.
- No thread-local randomness. No platform-specific `cfg(target_arch)` forks in any scoring logic path. No auto-vectorization flags that differ by platform in the scoring layer.

**The Violation Signature:**
Any final verdict score that produces different numerical output when run twice on identical input. Any use of `f32` in a scoring path (insufficient precision for 4-significant-figure determinism). Any `#[cfg(target_arch)]` branch inside a scoring function.

**The Penalty:**
The non-deterministic score is **INVALIDATED** and labeled `DETERMINISM_FAULT` in the manifest. The scan result is legally inadmissible in its current state. The source of non-determinism must be isolated, documented, and eliminated before the module can contribute to a production verdict.

---

### LAW 7: MULTI-MODAL COHERENCE (THE SYNCHRONIZATION MANDATE)

**The Axiom:**
A living organism exists in multiple physical dimensions simultaneously. Its biological systems are inextricably coupled by a single centralized signal: life. Generative AI simulates these systems in isolation, each from its own latent space. DACS traps AI by proving the absence of centralized biological synchronization — the one thing that requires an actual living body to produce.

**The Enforcement:**
The final Forensic verdict must not rely solely on any single phase or modality. The Orchestrator must perform cross-phase coherence validation:
- The heartbeat extracted from facial skin color variation (Phase 4 rPPG) must phase-align within ±50ms with the skeletal cardiovascular postural sway (Phase 2 Biomechanics).
- The spoken phoneme formant transitions (Phase 4 Vocal Tract) must temporally align within ±40ms with the lip landmark geometry (Phase 4 Anatomy).
- The emotional prosody score (Phase 5 Prosody) must show a statistically significant correlation with the facial micro-expression score (Phase 4 Neurology).

**The Violation Signature:**
A final verdict produced from a single-phase score without cross-modal verification. An Orchestrator that adds up scores without enforcing synchronization checks.

**The Penalty:**
Single-modality verdicts are permanently labeled `LOW_CONFIDENCE`. The Forensic Manifest must include an explicit statement: *"Cross-modal synchronization analysis was not performed due to insufficient multi-modal data. Confidence ceiling: INDICATIVE."*

---

### LAW 8: CRYPTOGRAPHIC PROVENANCE AND CHAIN OF CUSTODY

**The Axiom:**
A forensic score is legally worthless without a cryptographically sealed, tamper-evident record of exactly what data was analyzed, by exactly which version of the engine, using exactly which thresholds and seeds, at exactly what moment in time.

**The Enforcement:**
Every execution — without exception — must generate a **Forensic Manifest** containing:
1. **Content Fingerprint:** FNV-1a 128-bit hash of the raw input byte stream.
2. **Engine Seal:** FNV-1a 128-bit hash of the DACS compiled binary on disk (`binary_attestation.rs`).
3. **Version String:** The exact value of the `version` field in `Cargo.toml`.
4. **Reproduction Certificate:** All intermediate seeds, thresholds, window sizes, and configuration values used in this specific scan — sufficient for any expert to reproduce the exact result independently.
5. **Asymmetric Signature:** An Ed25519 digital signature over the concatenation of items 1-4, generated via the pure-math Curve25519 Montgomery Ladder implementation in `forensic_manifest.rs`. The corresponding public key is printed in the manifest for independent verification.

The manifest is tamper-evident by construction: any post-hoc text modification invalidates the Ed25519 signature, which any court-appointed cryptographer can verify from first principles.

**The Violation Signature:**
A completed scan that does not produce a Forensic Manifest. A manifest that omits the engine binary hash or the Ed25519 signature. A manifest that uses only a symmetric hash (FNV self-seal) — symmetric seals are insufficient for legal non-repudiation.

**The Penalty:**
The scan result is labeled `NO_CHAIN_OF_CUSTODY` and is **legally inadmissible**. The Orchestrator must refuse to output a final verdict classification word (`AUTHENTIC`/`SYNTHETIC`) without a valid, completely sealed manifest.

---

### LAW 9: THERMODYNAMIC ENTROPY AND NOISE PRIMACY

**The Axiom:**
The physical universe is irreducibly noisy. True signals are embedded in quantum thermodynamic noise with specific statistical properties. Artificial signals are embedded in deterministic pseudo-random noise that mimics — but can never perfectly replicate — quantum thermodynamics. The noise floor is a primary forensic instrument.

**The Enforcement:**
DACS must verify the information-theoretic origin of the noise floor using all of the following methods where the data type permits:
- **Benford's Law:** The leading digits of noise magnitudes in authentic physical signals follow Benford's distribution. PRNG-generated noise does not.
- **PRNU Non-Stationarity:** Physical image sensors have a unique, spatially correlated Photo Response Non-Uniformity fingerprint. AI-generated images have spatially independent (uniform) noise.
- **LSB Periodicity:** The autocorrelation of the least significant bits of authentic sensor data shows zero periodicity. PRNG noise shows detectable periodicity.
- **Shot Noise Coupling:** Real sensor noise variance scales linearly with local signal intensity (obeying Poisson statistics). Artificially injected noise does not exhibit this intensity-coupling.

**The Violation Signature:**
Any image analysis pipeline that does not include at minimum one PRNU or LSB check. Any audio analysis that treats the noise floor as uniformly distributed without verifying its Poisson scaling properties.

**The Penalty:**
The affected module's score is flagged `NOISE_UNVERIFIED`. The Forensic Manifest records the gap. The verdict's reliability classification is downgraded from `FORENSIC` to `INDICATIVE` until the noise verification is in place.

---

### LAW 10: COMPUTATIONAL IRREDUCIBILITY (THE ULTIMATE BOUNDARY)

**The Axiom:**
Physical reality is computationally irreducible. A perfect simulation of any physical system requires at minimum as much computational energy as the physical system itself contains in information. This is the one law no adversary — regardless of compute budget — can circumvent without paying an arbitrarily high energy cost that leaves a measurable signature.

**The Enforcement:**
DACS evaluates the thermodynamic budget of the content's computational origin. By analyzing inter-frame temporal micro-structure, GPU scheduler overhead signatures embedded in rendering latency distributions, and the statistical structure of frame delivery timing, DACS detects the computational overhead of high-fidelity synthesis. Physical reality is thermodynamically cheap to record. A perfect simulation is thermodynamically expensive to render — and that cost is always visible in the timing.

**The Violation Signature:**
Absence of any thermodynamic budget analysis in the final scoring pipeline. A final verdict that reaches `FORENSIC` confidence without a thermodynamic plausibility score.

**The Penalty:**
The final verdict confidence ceiling is hard-capped at `INDICATIVE` — it cannot escalate to `FORENSIC` grade — until the thermodynamic budget analysis module is implemented and operational.

---

### LAW 11: THE BITSTREAM PRIMACY MANDATE (FORMAT-AGNOSTIC INGESTION)

**The Axiom:**
DACS shall never call an operating system codec, a container demuxer, a format parser library, or any external decoding dependency. All input — regardless of its claimed format, extension, or container — is a raw sequence of bytes. The format is irrelevant. The physics embedded in the bytes is not.

**The Enforcement:**
- Every input — WAV, MP3, FLAC, JPEG, PNG, H.264, HEVC, PDF, Rust source code, a network packet capture — enters DACS as a `&[u8]` raw byte array via a single `std::fs::read()` call. This is the only legal file ingestion path.
- The **Gateway (Phase 7, `raw_ingest.rs`)** is the sole entity authorized to interpret bytes. It does so exclusively using internal, zero-dependency format parsers that it owns and maintains, extracting typed signal arrays (PCM `i16` samples, RGB `[u8; 3]` pixel triplets, UTF-8 `char` sequences).
- If the Gateway does not have a parser for a given format: it passes the raw bytes directly to the Phase 6 Forensics pipeline as an **opaque byte signal**. The engine extracts entropy, noise floor statistics, and compression artifact signatures from any arbitrary byte stream, regardless of format.
- The Gateway's `IngestValidator` enforces physical upper bounds on all claimed dimensions: no claimed image exceeds the resolution of known physical sensors; no claimed audio buffer exceeds the duration capacity of a physical recording device. These bounds are the only bounds. Memory safety is guaranteed by physics, not by trust.

**The Violation Signature:**
Any call to `ffmpeg`, `libav`, OS audio APIs, image decoding libraries, or any external function that converts format-specific data into analysis-ready arrays outside the `dacs-genesis` crate boundary. Any code path that uses a file's extension or MIME type to determine how to process it.

**The Penalty:**
The offending ingestion path is **PERMANENTLY DISABLED**. The Gateway's `IngestValidator` must reject the request with error code `FORMAT_DEPENDENCY_VIOLATION`. The analysis cannot proceed through a dependency-contaminated ingestion path under any circumstances, regardless of the quality of the content analysis downstream.

---

### LAW 12: THE ORCHESTRATION MANDATE (PHASE PIPELINE SOVEREIGNTY)

**The Axiom:**
DACS is a unified system, not a collection of isolated files. The seven phases must be connected through a single, deterministic Orchestrator that controls all data flow, enforces cross-phase coherence (Law 7), and produces one unified, sealed `VerdictPacket`. A phase that cannot be plugged into the Orchestrator is not complete — regardless of how sophisticated its internal logic is.

**The Enforcement:**
- A single `Orchestrator` struct (implemented in `src/orchestrator.rs`) is the **only** entity permitted to call phase analysis functions in production.
- No phase module may directly import from another phase module. All inter-phase communication flows through the Orchestrator's defined interface. Compiler-level module visibility (`pub(crate)` restrictions) must enforce this.
- The Orchestrator must execute the following pipeline for every scan, in this exact order:
  1. **Gateway validates** raw byte stream (Law 11 + Law 5 bounds checking).
  2. **Gateway ingests** and produces typed signal arrays.
  3. **Phases 2–5** analyze signal arrays (Physics, Chemistry, Biology, Psychology) — these may run in any order but must all complete before step 4.
  4. **Phase 6 (Forensics)** generates the Forensic Manifest sealed over all Phase 2–5 scores.
  5. **Orchestrator** computes cross-phase coherence scores (Law 7).
  6. **Orchestrator** outputs a single `VerdictPacket` containing the final classification, all intermediate scores, confidence rating, and the sealed Forensic Manifest.
- The `VerdictPacket` is a `#[repr(C)]` deterministic struct. Its memory layout is constitutionally frozen. Any change to its layout requires a formal Codex amendment.

**The Violation Signature:**
Any phase module that `use`-imports from another phase module. Any `main.rs` or binary that computes a verdict without routing through the Orchestrator. Any direct call to a Phase 2–6 function that bypasses Gateway validation.

**The Penalty:**
The cross-phase import is rejected by enforced compiler visibility rules. The violating module is labeled `ISOLATED` and its scores are excluded from all production verdicts until it is re-integrated through the Orchestrator's canonical pipeline interface.

---

## PART III — THE ADVERSARIAL THREAT REGISTER

DACS assumes the adversary has read this document in full. DACS assumes the adversary has infinite compute. DACS assumes the adversary is motivated by money, political power, or malice. DACS wins not because it is clever — but because it enforces physical reality, and physical reality cannot be faked without paying the full thermodynamic cost.

### Class I — The Script Kiddie
**Profile:** Uses off-the-shelf deepfake tools (FaceSwap, Stable Diffusion, RVC, ElevenLabs). No understanding of physics or detection methodology.
**Attack:** Generate content. Submit. No evasion attempted.
**DACS Response:** Defeated at Phase 3 (Chemistry). JPEG/MPEG grid artifact mismatch, Bayer filter bypass signature, and transducer acceleration anomaly are all immediately fatal. This adversary has no countermeasure path.

### Class II — The Informed Researcher
**Profile:** Has read detection literature. Aware of rPPG, compression artifact detection, and PRNU analysis.
**Attack:** Adds synthetic noise to defeat PRNU checks. Re-encodes through physical cameras to launder codec artifacts. Adjusts rPPG signal to approximate a plausible heart rate.
**DACS Response:** Defeated by Law 9 (Thermodynamic Noise). Injected noise fails the Shot Noise Coupling test — synthetic noise does not scale with local intensity. Re-encoded media fails the multi-scale variance test in `compression_scars.rs`. Manually adjusted rPPG fails the multi-region cardiovascular coherence test — the rPPG signal must simultaneously appear in multiple spatial regions with correct phase relationships.

### Class III — The State Actor
**Profile:** Nation-state level resources. Has read this entire document. Has access to unlimited GPU clusters and the target's complete historical media archive.
**Attack:** Renders a physically accurate full-body simulation including correct noise profiles, correct rPPG signals from multiple facial regions, correct skeletal biomechanics, and correct environmental acoustics. Employs a dedicated team of physicists to pass each DACS check individually.
**DACS Response:** Defeated by Law 10 (Computational Irreducibility). A simulation accurate enough to simultaneously pass all DACS checks is thermodynamically expensive to render. The GPU scheduler overhead is detectable in the inter-frame timing micro-structure. The render farm leaves a statistical signature in the latency distribution that physical camera hardware does not produce. The physics cannot be faked without paying the physics cost, and paying the physics cost leaves a signature.

### Class IV — The Hardware Attacker
**Profile:** Has physical or privileged logical access to the machine running DACS. Goal is to corrupt scores, extract keys, replay results, or inject backdoors.
**Attack Vector A — Rowhammer:** Flip bits in DACS memory to corrupt a score from `SYNTHETIC` to `AUTHENTIC`.
**Attack Vector B — Power Analysis:** Extract Ed25519 private key material from `quantum_seal.rs` via differential power measurement.
**Attack Vector C — VM Sandboxing:** Run DACS inside a monitored hypervisor, replay a certified authentic scan result against synthetic content.
**Attack Vector D — Compiler Backdoor (Trusting Trust):** Inject malicious code during compilation that silently returns `AUTHENTIC` for known synthetic content.
**DACS Response:**
- A → `fault_tolerance.rs`: Triple Modular Redundancy and Algebraic Cross-Checking detect and correct single-bit memory corruption. Three independent score computations must agree within tolerance.
- B → `quantum_seal.rs`: Constant-Time Barrett Reduction eliminates all data-dependent timing variations. No power side-channel exists in a constant-time implementation.
- C → `hypervisor_trap.rs`: CPU timing jitter analysis detects hypervisor instruction emulation overhead. High jitter sets `EMULATION_SUSPECTED` flag — certified scans from emulated environments are rejected.
- D → `binary_attestation.rs`: Engine reads and hashes its own compiled machine code from disk at runtime. Compiler-injected backdoors change the binary hash, which is embedded in the Forensic Manifest. Any reader can verify the hash against the published expected value.

### Class V — The Legal Attacker
**Profile:** A highly compensated defense attorney or expert witness attempting to invalidate DACS output in court by challenging its scientific methodology, reproducibility, or fairness.
**Attack:** Claims DACS is an unexplainable "black box." Challenges the reproducibility of results across hardware. Argues DACS discriminates against people with medical conditions. Challenges the chain of custody of the Forensic Manifest.
**DACS Response:**
- *"Black box"* → Law 3 (White-Box Explainability). Every score has a plain-language forensic explanation citing a specific peer-reviewed publication. Expert can reproduce the calculation by hand using the Reproduction Certificate.
- *"Not reproducible"* → Law 6 (Determinism) + Law 8 (Forensic Manifest). The manifest contains every seed, threshold, and intermediate value. Any expert can reproduce the exact result on any hardware.
- *"Medically biased"* → Law 4 (Outlier Protection). Adaptive thresholds for melanin, stroke, elite athletes, and tonal language speakers are documented, peer-reviewed, and present in the source code.
- *"Chain of custody broken"* → Law 8 (Ed25519 Signature). The manifest is asymmetrically signed. Post-hoc modification is cryptographically detectable by any competent cryptographer using standard tools.

---

## PART IV — THE CHAIN OF COMMAND

The following hierarchy governs all conflicts within the DACS GENESIS project. When two sources disagree, the higher authority wins. Always. Without debate.

| Rank | Authority | Location | Override Power |
|------|-----------|----------|----------------|
| **1** | **The Immortality Codex** | `docs/00_THE_IMMORTALITY_CODEX.md` | Overrides all other documents, all code, all agents |
| **2** | **Standards Ledgers** | `docs/[phase]/[PHASE]_STANDARDS_LEDGER.md` | Overrides source code implementation choices |
| **3** | **Source Code** | `src/` | Overrides prose documentation where they conflict |
| **4** | **Module Documentation** | `docs/[phase]/[NN]_MODULE.md` | Overrides project log entries |
| **5** | **Project Log** | `docs/project_log.md` | Official change record — accurate history only |
| **6** | **Antigravity Diary** | `antigravity` (Project root) | Technical advisor memory — non-binding, high-context |

**Corollary 1:** No AI agent — including Antigravity, Gemini, or any successor — may take an action that violates a higher rank in this chain without explicit lead architect approval documented in the project log.

**Corollary 2:** The project log records what *was done*. The Codex governs what *must be done*. When they conflict, the Codex wins and the log gets an amendment entry.

---

## PART V — THE IMMORTALITY SURVIVAL PROTOCOL

DACS is designed for a minimum 100-year operational lifetime. The following protocols define exactly how the system adapts to a changing world without compromising its constitutional integrity.

### 5.1 Protocol: A New AI Generation Technique Emerges
A new generative model produces content that passes current DACS checks at unacceptable false-negative rates.

**Response:** Identify which physical law the new technique violates. Add a new analysis function to the most relevant existing phase module. Do not break the module's existing public API — add, never modify. Document the new attack vector and its physical countermeasure in the corresponding Standards Ledger with a full peer-reviewed citation. Log the change in `project_log.md` with a `CAPABILITY_EXPANSION` entry.

### 5.2 Protocol: A New File Format Becomes Dominant
A new container format or codec becomes the primary medium for suspected synthetic content.

**Response:** Add a new zero-dependency parser to `gateway/raw_ingest.rs`. The parser's output must be a typed signal array (`&[i16]` for audio, `&[[u8;3]]` for image) that the existing analysis pipeline consumes without modification. No other file in the codebase should require changes. The rest of DACS does not care about formats.

### 5.3 Protocol: Rust Is Superseded by a New Systems Language
The Rust language becomes unmaintained or is superseded by a systems language with superior properties.

**Response:** The Twelve Laws are written in mathematics and physics, not in Rust. Re-implement in the successor language. The `VerdictPacket` struct layout, all scoring constants, and all threshold values must be preserved with exact numerical equivalence. `seed(2026)` must produce bit-for-bit identical output in the re-implementation. The old Rust source is archived — never deleted — as the authoritative reference implementation.

### 5.4 Protocol: A Codex Law Is Found to Be Physically Incorrect
A peer-reviewed publication demonstrates that one of the Twelve Laws is based on incorrect physics or produces systematic bias.

**Response:** This is the most serious event possible and must be treated accordingly. The challenging scientist or jurist must provide the peer-reviewed citation. The Lead Architect must review the challenge independently. If the challenge is valid, the amendment must be formally documented in `project_log.md` as a `CONSTITUTIONAL AMENDMENT` entry with full scientific justification, the name of the challenger, and the date. The Codex is then updated with the version number incremented. Silent edits to this document without this protocol are acts of technical sabotage and constitute a chain-of-custody violation under Law 8.

### 5.5 The `seed(2026)` Guarantee
Every scan produces a `ReproductionCertificate` embedded in the sealed Forensic Manifest. This certificate contains every seed value, threshold value, window size, and configuration parameter used in that specific scan. Any qualified human, on any hardware, in any year, with access to this certificate and the DACS source code at the version specified in the manifest, can reproduce the exact same Forensic verdict independently. This is not a feature. This is the definition of forensic science.

---

## EPILOGUE

DACS GENESIS does not compete with generative artificial intelligence. It does not participate in the arms race of model vs. detector. It cannot be rendered obsolete by a larger model, a better GPU cluster, or a new training dataset — because it does not fight models. It fights the laws of physics. And the laws of physics are not updated by a model release.

The adversary can generate a perfect human face. They cannot generate a perfect human. They can simulate a heartbeat. They cannot simulate the thermodynamic cost of a real one without paying that cost in full.

DACS waits at the boundary between simulation and reality. It does not move. The boundary does not move. The adversary must eventually cross it.

That is when DACS speaks. In court. With a sealed manifest. And it never gets it wrong.

---

*Codex Version: 2.0*
*Enacted: 2026-03-01*
*Lead Architect: Vikas*
*Technical Partner: Antigravity (Antigravity AI)*
*Amendment Log: V1.0 (Initial — 10 Laws, Gemini-assisted) → V2.0 (Military-grade constitution — 12 Laws, full Parts I–V, Antigravity-authored)*