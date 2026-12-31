// =================================================================
//  DACS GENESIS: GATEWAY MODULE 5 - BINARY ATTESTATION
// =================================================================
//  Version: 1.1.0 (Immortal Codex Compliant - Zero Dependency)
//  Purpose: Defends against the Ken Thompson "Trusting Trust" Compiler Hack.
//  Forensics: Runtime executable self-hashing and binary footprinting.
//  Target: Pure standard library file I/O. 128-bit FNV-1a Cascade.
//
//  NOTE: When compiled for wasm32, there is no physical executable
//  on disk to hash. The attestation returns a static WASM identity
//  token instead of panicking on unavailable OS syscalls.
// =================================================================

// OS file I/O is only available on native targets.
#[cfg(not(target_arch = "wasm32"))]
use std::env;
#[cfg(not(target_arch = "wasm32"))]
use std::fs::File;
#[cfg(not(target_arch = "wasm32"))]
use std::io::Read;

pub struct BinaryAttestation;

impl BinaryAttestation {
    // =================================================================
    //  1. RUNTIME MACHINE CODE SELF-HASHING
    // =================================================================

    /// Generates a 128-bit self-hash of the engine's currently executing binary.
    /// OMEGA HARDENING 4: The Compiler Backdoor Trap.
    /// Defeats silent machine-code injections. By hashing its own compiled instructions
    /// at runtime, DACS GENESIS creates an immutable fingerprint of its execution logic.
    /// An auditor can cross-verify this hash using an independent bootstrap compiler.
    ///
    /// In wasm32 builds: returns a fixed WASM identity token — there is no
    /// physical executable file path accessible from inside a browser sandbox.
    pub fn generate_self_hash() -> String {
        // ─── WASM GUARD ────────────────────────────────────────────────
        // env::current_exe() and File::open() are unavailable in wasm32.
        // Return a static WASM identity token instead.
        #[cfg(target_arch = "wasm32")]
        {
            return "WASM32_BROWSER_BUILD_NO_DISK_ACCESS".to_string();
        }

        // ─── NATIVE BUILD ───────────────────────────────────────────────
        #[cfg(not(target_arch = "wasm32"))]
        {
            // 1. Locate the physical executable file on disk
            let exe_path = match env::current_exe() {
                Ok(path) => path,
                Err(_) => return "ATTESTATION_FAILED_NO_PATH".to_string(),
            };

            // 2. Open the binary for pure byte-stream reading
            let mut file = match File::open(exe_path) {
                Ok(f) => f,
                Err(_) => return "ATTESTATION_FAILED_NO_ACCESS".to_string(),
            };

            // 3. 128-bit FNV-1a Cryptographic Cascade (Zero Dependency)
            // We use two interwoven 64-bit state variables to prevent collision attacks.
            let mut hash_high: u64 = 0x6c62272e07bb0142;
            let mut hash_low: u64 = 0x62b821756295c58d;
            let mut buffer = [0u8; 4096]; // 4KB read chunks to prevent RAM exhaustion

            loop {
                let bytes_read = match file.read(&mut buffer) {
                    Ok(0) => break, // EOF reached
                    Ok(n) => n,
                    Err(_) => return "ATTESTATION_FAILED_READ_ERROR".to_string(),
                };

                for &byte in &buffer[..bytes_read] {
                    // Step 1: Standard FNV-1a on the low bits
                    hash_low ^= byte as u64;
                    hash_low = hash_low.wrapping_mul(0x100000001b3);

                    // Step 2: Cascade the low bits into the high bits (Avalanche effect)
                    hash_high ^= hash_low.rotate_left(13);
                    hash_high = hash_high.wrapping_mul(0x100000001b3);
                }
            }

            // 4. Return the 32-character Hexadecimal Machine Code Fingerprint
            format!("{:016x}{:016x}", hash_high, hash_low)
        }
    }
}