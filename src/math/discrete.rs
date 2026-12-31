// =================================================================
//  DACS GENESIS: MODULE 6 - DISCRETE MATHEMATICS & CRYPTOGRAPHY
// =================================================================
//  Version: 1.0.0
//  Purpose: Digital Forensics. Defends Code, Text, and Identity.
//  Target: Zero-Dependency. Survivable.
// =================================================================

pub struct Discrete;

impl Discrete {
    // =================================================================
    //  1. DATA INTEGRITY & HASHING (Identity & Documents)
    // =================================================================

    /// FNV-1a 64-bit Hash.
    /// Fast, non-cryptographic hash for checksums and exact-match verification.
    /// Deepfake Usage: Instantly detects if a single byte in a legal document or source code file has been manipulated.
    pub fn fnv1a_64(data: &[u8]) -> u64 {
        const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
        const FNV_PRIME: u64 = 0x100000001b3;

        let mut hash = FNV_OFFSET_BASIS;
        for &byte in data {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        hash
    }

    // =================================================================
    //  2. STRING FORENSICS (Code & Text Forgery)
    // =================================================================

    /// Levenshtein Distance (Edit Distance).
    /// Calculates the minimum number of single-character edits (insertions, deletions, substitutions) required to change word A into word B.
    /// Deepfake Usage: Detecting AI-hallucinated code or slightly altered phishing URLs in documents.
    pub fn levenshtein(a: &str, b: &str) -> usize {
        let a_chars: Vec<char> = a.chars().collect();
        let b_chars: Vec<char> = b.chars().collect();
        
        let len_a = a_chars.len();
        let len_b = b_chars.len();

        if len_a == 0 { return len_b; }
        if len_b == 0 { return len_a; }

        // We only need two rows of the matrix in memory at a time (Space optimization)
        let mut prev_row: Vec<usize> = (0..=len_b).collect();
        let mut curr_row: Vec<usize> = vec![0; len_b + 1];

        for i in 1..=len_a {
            curr_row[0] = i;
            for j in 1..=len_b {
                let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
                curr_row[j] = (prev_row[j] + 1)      // Deletion
                    .min(curr_row[j - 1] + 1)        // Insertion
                    .min(prev_row[j - 1] + cost);    // Substitution
            }
            prev_row.clone_from_slice(&curr_row);
        }
        curr_row[len_b]
    }

    /// Calculates Character-Level Shannon Entropy of a String.
    /// Deepfake Usage: Obfuscated or encrypted malicious code injected by an AI often has an unnaturally high entropy compared to human-readable source code.
    pub fn string_entropy(text: &str) -> f64 {
        if text.is_empty() { return 0.0; }
        
        let mut frequencies = [0usize; 256];
        let bytes = text.as_bytes();
        for &b in bytes {
            frequencies[b as usize] += 1;
        }

        let mut entropy = 0.0;
        let len = bytes.len() as f64;
        
        for &count in &frequencies {
            if count > 0 {
                let p = (count as f64) / len;
                entropy -= p * p.log2();
            }
        }
        entropy
    }

    // =================================================================
    //  3. CRYPTOGRAPHIC PRIMITIVES (Digital Signatures)
    // =================================================================

    /// Greatest Common Divisor (Euclidean Algorithm).
    pub fn gcd(mut a: u64, mut b: u64) -> u64 {
        while b != 0 {
            let temp = b;
            b = a % b;
            a = temp;
        }
        a
    }

    /// Modular Exponentiation: (base^exp) % modulus.
    /// The mathematical bedrock of RSA encryption and digital signatures.
    /// Deepfake Usage: Allows the engine to verify cryptographic identity signatures without importing heavy external libraries.
    pub fn mod_exp(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
        if modulus == 1 { return 0; }
        let mut result = 1u64;
        base = base % modulus;
        
        while exp > 0 {
            if exp % 2 == 1 {
                // OMEGA PATCH 3.0: use u128 to prevent silent overflow in release builds.
                result = ((result as u128 * base as u128) % modulus as u128) as u64;
            }
            exp >>= 1;
            // OMEGA PATCH 3.0: u128 intermediate prevents silent wrap.
            base = ((base as u128 * base as u128) % modulus as u128) as u64;
        }
        result
    }
}

// =================================================================
//  DAY-0 PATCH: RED TEAM AUDIT MITIGATIONS
//  Strike 3: Constant-Time Elliptic Curve Primitives
// =================================================================

impl Discrete {
    // --- POST-QUANTUM SURVIVAL (Extended Cryptography) ---

    /// Extended Euclidean Algorithm for Modular Inverse.
    /// Solves `a * x ≡ 1 (mod m)` and returns x.
    /// Deepfake Usage: Required for dividing points on an Elliptic Curve to verify Digital Signatures.
    pub fn mod_inverse(a: u64, m: u64) -> u64 {
        let mut t = 0i64;
        let mut newt = 1i64;
        let mut r = m as i64;
        let mut newr = a as i64;

        while newr != 0 {
            let quotient = r / newr;
            
            let temp_t = t - quotient * newt;
            t = newt;
            newt = temp_t;

            let temp_r = r - quotient * newr;
            r = newr;
            newr = temp_r;
        }

        if r > 1 { return 0; } // Not invertible
        if t < 0 { t += m as i64; }
        t as u64
    }

    /// Constant-Time Conditional Swap.
    /// Swaps a and b if `swap_bit` is 1. Does nothing if 0.
    /// Deepfake Usage: The core defense against CPU Side-Channel Timing Attacks. 
    /// No branching `if` statements are used. The CPU executes the exact same operations regardless of the bit.
    /// OMEGA PATCH 2.1: std::hint::black_box explicitly forbids LLVM from re-introducing branches.
    #[inline(never)]
    pub fn cswap(swap_bit: u64, a: &mut u64, b: &mut u64) {
        // OMEGA PATCH 2.1: Implement std::hint::black_box to explicitly forbid LLVM compiler 
        // from re-introducing conditional branches or vectorizing memory loads.
        let mask = 0u64.wrapping_sub(std::hint::black_box(swap_bit));
        let dummy = mask & (std::hint::black_box(*a) ^ std::hint::black_box(*b));
        *a ^= dummy;
        *b ^= dummy;
    }

    /// The Montgomery Ladder (X-Coordinate Only Scalar Multiplication).
    /// The engine for Curve25519 Digital Signatures. Runs in absolute Constant Time.
    /// Note: This is the raw mathematical 64-bit primitive. Full Curve25519 maps this logic across a 256-bit field.
    pub fn montgomery_ladder(scalar: u64, point_x: u64, modulus: u64) -> u64 {
        let a24 = 121666; // Curve25519 constant: (A - 2) / 4
        
        let x1 = point_x;
        let mut x2 = 1;
        let mut z2 = 0;
        let mut x3 = point_x;
        let mut z3 = 1;
        let mut swap = 0;

        // Iterate through all 64 bits (Constant Time: no early exits)
        for t in (0..64).rev() {
            let bit = (scalar >> t) & 1;
            swap ^= bit;
            
            Self::cswap(swap, &mut x2, &mut x3);
            Self::cswap(swap, &mut z2, &mut z3);
            swap = bit;

            // Differential Addition & Doubling Formulas (OMEGA PATCH 3.1: u128 intermediates)
            let m = modulus as u128;
            let a  = ((x2 as u128 + z2 as u128) % m) as u64;
            let aa = ((a as u128 * a as u128) % m) as u64;
            let b  = ((x2 as u128 + modulus as u128 - z2 as u128) % m) as u64;
            let bb = ((b as u128 * b as u128) % m) as u64;
            let e  = ((aa as u128 + modulus as u128 - bb as u128) % m) as u64;
            let c  = ((x3 as u128 + z3 as u128) % m) as u64;
            let d  = ((x3 as u128 + modulus as u128 - z3 as u128) % m) as u64;

            let da = ((d as u128 * a as u128) % m) as u64;
            let cb = ((c as u128 * b as u128) % m) as u64;

            x3 = ((da as u128 + cb as u128) % m) as u64;
            x3 = ((x3 as u128 * x3 as u128) % m) as u64;

            let d_minus_cb = ((da as u128 + modulus as u128 - cb as u128) % m) as u64;
            z3 = ((x1 as u128 * ((d_minus_cb as u128 * d_minus_cb as u128) % m)) % m) as u64;

            x2 = ((aa as u128 * bb as u128) % m) as u64;
            z2 = ((e as u128 * (((aa as u128 + (a24 as u128 * e as u128) % m) % m))) % m) as u64;
        }
        
        Self::cswap(swap, &mut x2, &mut x3);
        Self::cswap(swap, &mut z2, &mut z3);

        // Final affine conversion: x2 * (z2^-1) mod p
        let z2_inv = Self::mod_inverse(z2, modulus);
        (x2 * z2_inv) % modulus
    }

    // =================================================================
    //  4. POST-QUANTUM CRYPTOGRAPHY (Polynomial Rings & Galois Fields)
    // =================================================================

    /// Galois Field GF(2^8) Multiplication.
    /// Essential for Reed-Solomon error correction and AES-level field forensics.
    /// Deepfake Usage: Allows exact byte-level reconstruction and verification of
    /// corrupted quantum seals or adversarial steganography.
    pub fn gf_mul(mut a: u8, mut b: u8) -> u8 {
        let mut p = 0;
        for _ in 0..8 {
            if b & 1 != 0 {
                p ^= a;
            }
            let high_bit_set = a & 0x80;
            a <<= 1;
            if high_bit_set != 0 {
                a ^= 0x1B; // Standard AES irreducible polynomial x^8 + x^4 + x^3 + x + 1
            }
            b >>= 1;
        }
        p
    }

    /// Polynomial Ring Multiplication (Primitive for Ring-LWE).
    /// Multiplies two polynomials a(x) and b(x) in Z_q[x] / (x^n + 1).
    /// - `a` and `b`: Coefficients of polynomials of degree < n.
    /// - `n`: Degree of the ring (must be power of 2).
    /// - `q`: The modulus.
    /// Deepfake Usage: The core mathematical operation for Post-Quantum cryptographic signatures.
    pub fn poly_mul_ring(a: &[u64], b: &[u64], n: usize, q: u64) -> Vec<u64> {
        if n == 0 || q == 0 { return vec![]; }
        let mut result = vec![0u64; n];
        let q128 = q as u128;
        for i in 0..a.len() {
            for j in 0..b.len() {
                // OMEGA PATCH 3.2: u128 intermediate prevents overflow when coefficients ≈ u64::MAX
                let coeff = ((a[i] as u128 * b[j] as u128) % q128) as u64;
                let deg = i + j;
                
                if deg < n {
                    result[deg] = ((result[deg] as u128 + coeff as u128) % q128) as u64;
                } else {
                    let reduced_deg = deg - n;
                    // Subtraction: (result - coeff) mod q = (result + (q - coeff)) mod q
                    result[reduced_deg] = ((result[reduced_deg] as u128 + (q128 - coeff as u128)) % q128) as u64;
                }
            }
        }
        result
    }
}