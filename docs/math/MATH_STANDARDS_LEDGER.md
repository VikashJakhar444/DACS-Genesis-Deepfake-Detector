# THE MASTER LEDGER: SCIENTIFIC STANDARDS & LAWS

**System Layer:** 1 (Mathematics)
**Scope:** Exhaustive mapping of all Phase 1 Code Primitives to their Scientific Origins.
**Purpose:** To provide unquestionable legal and scientific validity to the DACS Engine's forensic output.

---

## MODULE 1: UNIVERSAL CONSTANTS (`constants.rs`)
**Governing Standard:** CODATA 2018 (Committee on Data for Science and Technology). All physical measurements strictly bind to the International System of Units (SI).

| Code Primitive | Scientific Origin / Mathematical Law | Forensic Application |
| :--- | :--- | :--- |
| `PI`, `TAU`, `E` | Transcendental & Archimedean Constants | Waveform rotation and biological decay matrices. |
| `GOLDEN_RATIO` | Phidias Proportion ($\phi$) | Limiting parameter for synthetic aesthetic generation. |
| `SQRT_2`, `SQRT_3` | Pythagorean Constants | 2D/3D matrix bounding box exact diagonals. |
| `C` | Special Relativity Limit ($c$) | Ray-tracing bounds; optical latency checks. |
| `G` | Newton's Law of Universal Gravitation | Macro-physics bounding. |
| `H`, `H_BAR` | Quantum Mechanics (Planck) | Thermal sensor noise quantization. |
| `K_B`, `N_A`, `Q_E` | Thermodynamics / Electromagnetism | Baseline metrics for hardware sensor profiling. |
| `MASS_ELECTRON` (etc) | Atomic Physics | Used in material density cross-examination. |
| `THRESHOLD_SKIN_ENTROPY` | Information Theory | Minimum required micro-chaos for biological skin vs GANs. |
| `THRESHOLD_SURFACE_NOISE`| Statistical Variance Limit | Flag for artificially spliced pixel grain. |
| `THRESHOLD_LIGHT_DEV` | Geometric Optics | Cosine threshold (~11°) for contradictory scene shadows. |
| `STANDARD_GRAVITY` | Earth Gravity Baseline ($1g$) | Validation metric for simulated falling objects. |

---

## MODULE 2: EUCLIDEAN GEOMETRY (`geometry.rs`)
**Governing Standard:** Cartesian 3D Space and Hamilton's 4D Hypersphere geometry.

| Code Primitive | Scientific Origin / Mathematical Law | Forensic Application |
| :--- | :--- | :--- |
| `Vec2` (Struct) | 2D Space | Maps UV coordinates for precise pixel-space operations. |
| `barycentric` | Möbius Barycentric Bounds | Natively verifies 3D face mesh transformations mapping to 2D image pixels. |
| `Vec3` (Struct) | Euclidean Vector Space | Defines translation, physical force, and velocity. |
| `normalize`, `len` | Pythagorean Theorem | Enforces the "Rule of Light" (normals must equal exactly 1.0). |
| `dot` | Vector Projection | Proves if a light source is mathematically occluded. |
| `cross` | Right-Hand Rule (Linear Algebra) | Extracts 3D surface topology from raw pixels. |
| `reflect` | Law of Reflection ($\theta_i = \theta_r$) | Validates corneal reflections in a subject's eyes. |
| `barycentric` | Möbius Barycentric Coordinates | Maps 2D suspect pixels to 3D facial polygon masses. |
| `minkowski_support` | Minkowski Difference ($A-B$) | Engine for the GJK collision proof (detects clipping/ghosting). |
| `Quat` (Struct) | Hamilton's Quaternions | 4D hypersphere rotation; mathematically eliminates Gimbal Lock. |
| `rotate_vector` | Quaternion Conjugation | Safely rotates physical space without matrices. |
| `slerp` | Spherical Linear Interpolation | Proves organic articulation. Detects deepfake linear "jitter". |
| `Mat4` (Struct) | 4x4 Homogeneous Coordinates | Column-Major layout for FFI and GPU buffer compatibility. |
| `inverse` | Gaussian Elimination (Affine) | Reverses camera lens projections to trace physical light. |
| `perspective` | Pinhole Camera Model | Translates 3D physical models onto 2D video planes. |
| `determinant` | Linear Transformation Scaling | If $< 0$, detects impossible spatial mirroring in deepfakes. |
| `qr_decompose` | Modified Gram-Schmidt | Mathematically resets matrix stability to prevent floating-point rot. |
| `symmetric_eigenvalues` | Cardano's Formula (Cubic) | Extracts principal axes from Inertia Tensors for Rigid Body validation. |
| `back_substitute` (updated) | Gaussian Back-Substitution & Tikhonov Damping | Solves Inverse Kinematics (DLS). Implements a 1e-6 diagonal guard to safely stall at Gimbal Lock/Singularities without `NaN` poisoning. |

---

## MODULE 3: RANDOMNESS (`random.rs`)
**Governing Standard:** Deterministic Pseudorandom Number Generation (PRNG) and Probability Theory.

| Code Primitive | Scientific Origin / Mathematical Law | Forensic Application |
| :--- | :--- | :--- |
| `OmegaRng` (Engine) | PCG-XSH-RR Algorithm | Passes TestU01 BigCrush. Ensures 100% deterministic reproducibility. |
| `next_u32` | Linear Congruential + Xorshift | The raw engine for generating simulated universe noise. |
| `gaussian` | Box-Muller Transform | Accurately models real-world thermal camera sensor noise. |
| `poisson` | Knuth's Algorithm | Accurately models low-light photon shot noise. |
| `inside_unit_sphere` | Rejection Sampling | Used for Monte Carlo ambient occlusion lighting rays. |
| `shuffle` | Fisher-Yates Algorithm | $O(N)$ strict randomization of sequence arrays. |
| `exponential` | Poisson Point Process | Detects periodic deepfake artifacts (e.g., non-organic blink rates). |

---

## MODULE 4: STATISTICS (`statistics.rs`)
**Governing Standard:** Information Theory and Descriptive Statistics.

| Code Primitive | Scientific Origin / Mathematical Law | Forensic Application |
| :--- | :--- | :--- |
| `variance`, `std_dev` | Descriptive Statistics | Measures pixel spread to detect artificial "flatness". |
| `covariance` | Joint Variability | Tracks dual-signal mapping (e.g., Face + Audio). |
| `correlation` | Pearson Correlation Coefficient | Measures exact Lip Sync (-1.0 to 1.0). $0.0$ = Fake. |
| `shannon_entropy` | Shannon's Information Theory | Calculates exact data density. Low entropy = GAN generation. |
| `skewness` | 3rd Standardized Moment | Detects asymmetrical, synthetically injected visual noise. |
| `kurtosis` | 4th Standardized Moment (Fisher) | Detects incorrect "tailedness" in deepfake grain profiles. |
| `histogram` | Data Binning | Converts raw analog signals into discrete states for probability. |
| `median`, `mad` | Robust Statistics | Outlier-resistant metrics to expose hallucinated pixels hidden in the mean. |
| `markov_chain_predictability` | Markov Chain Transitions | Calculates negative log-likelihood of token series to catch LLM generations natively. |

---

## MODULE 5: CALCULUS (`calculus.rs`)
**Governing Standard:** Continuous Numerical Integration and Differential Calculus.

| Code Primitive | Scientific Origin / Mathematical Law | Forensic Application |
| :--- | :--- | :--- |
| `central_difference`| Limit Definition of Derivative | Extracts exact pixel velocity to check for inertia violations. |
| `rk4_step_vec3` | Runge-Kutta 4th Order | Numerically integrates $dy/dt$ without massive energy loss. |
| `integrate_simpson` | Simpson's 1/3 Rule | Integrates area to check if biological energy limits are exceeded. |
| `newton_raphson` | Newton's Root Finding | Finds exact $f(x) = 0$ for sub-frame Continuous Collision Detection. |
| `second_derivative` | High-Order Calculus | Extracts Acceleration to verify Newton's $F=ma$. |
| `gradient` | Vector Calculus ($\nabla f$) | Maps the 3D slope of a suspect facial mesh. |
| `rkf45_step_vec3` | Runge-Kutta-Fehlberg | Dual 4th/5th order comparative error approximation. Mathematically forces the simulation to slow down during impacts to prevent deepfakes from hiding broken physics between frames. |
| `gradient_descent` | Inverse Optimization | Reverses an AI's latent space representation back to its optimal noise origin. |

---

## MODULE 6: DISCRETE MATH & CRYPTO (`discrete.rs`)
**Governing Standard:** Cryptographic Integer Factorization and Elliptic Curve Cryptography (ECC).

| Code Primitive | Scientific Origin / Mathematical Law | Forensic Application |
| :--- | :--- | :--- |
| `fnv1a_64` | Fowler-Noll-Vo Hash | Instant, non-cryptographic checksums for exact file integrity. |
| `levenshtein` | Dynamic Programming Matrix | Detects AI hallucinated text or malicious phishing obfuscations. |
| `string_entropy` | Character-Level Shannon Entropy | Flags base64-injected malicious code inside document files. |
| `mod_exp` | Modular Exponentiation | The raw $base^{exp} \pmod m$ engine for RSA digital signature verification. |
| `mod_inverse` | Extended Euclidean Algorithm | Calculates mathematical division on an Elliptic Curve. |
| `cswap` | Bitwise Logic | Constant-time execution defense against Side-Channel CPU attacks. |
| `montgomery_ladder` | Curve25519 ECC | Executes $X$-coordinate scalar multiplication for unbreakable digital identity verification. |
| `gf_mul` | Galois Field $GF(2^8)$ | Byte-level reconstruction for AES and Reed-Solomon corruption survival. |
| `poly_mul_ring` | Polynomial Ring Arithmetic | The foundation for Ring-LWE Post-Quantum cryptographic signature survival. |

---

## MODULE 7: SIGNAL PROCESSING (`signal.rs`)
**Governing Standard:** Fourier Analysis and Biological Psychoacoustics.

| Code Primitive | Scientific Origin / Mathematical Law | Forensic Application |
| :--- | :--- | :--- |
| `Complex` (Struct) | Complex Plane Mathematics | Allows manipulation of amplitude and phase via $a + bi$. |
| `fft` | Cooley-Tukey Radix-2 FFT | Transforms Time to Frequency. Exposes missing AI harmonics. |
| `apply_hann_window` | Raised Cosine Windowing | Tapers audio to $0$ at edges to eliminate false mathematical "leakage". |
| `ifft` | Inverse Fourier Transform | Subtracts real voice, leaving only the AI "hiss", and reconstructs it. |
| `freq_to_mel` | Stevens/Volkmann Mel Scale | Translates machine Hz into logarithmic biological human hearing. |
| `power_spectrum` | DFT Zero-Padding Theorem | Applies pre-padding windowing and coherent gain scaling to prevent mathematical frequency spoofing. |
| `dct_ii` | Discrete Cosine Transform (Orthonormal) | Decorrelates audio banks to extract MFCCs with scaled DC/AC components for valid cross-frame magnitude analysis. |
| `fft_2d` | Spatial Frequency Mathematics | Converts 2D pixel grids into frequency domains to catch GAN checkerboard artifacts. |

---

## MODULE 8: TENSOR MATHEMATICS (`tensor.rs`)
**Governing Standard:** Multilinear Algebra.

| Code Primitive | Scientific Origin / Mathematical Law | Forensic Application |
| :--- | :--- | :--- |
| `Tensor` (Struct) | N-Dimensional Array | Enables spatial reasoning and native latent-space validations without external ML libraries. |
| `matmul` | Dot Product Matrices | The mathematical core for running custom localized convolution kernels. |
| `conv2d` | 2D Discrete Convolution | Applies spatial masks (like Sobel operators) natively to detect algorithmic pixel blending. |

---

## MODULE 9: CHAOS THEORY (`chaos.rs`)
**Governing Standard:** Non-Linear Dynamics and Deterministic Chaos.

| Code Primitive | Scientific Origin / Mathematical Law | Forensic Application |
| :--- | :--- | :--- |
| `phase_space_reconstruction`| Takens' Theorem (Delay Coordinate Embedding) | Reconstructs the hidden geometry of a biological signal. Differentiates complex human physical mechanisms from simple algorithmic randomness. |
| `largest_lyapunov_exponent` | Lyapunov Divergence | Positive exponent flags real biological micro-tremors (e.g. vocal cords, muscles). Zero/infinity flags rigid AI or simple injected Gaussian noise. |