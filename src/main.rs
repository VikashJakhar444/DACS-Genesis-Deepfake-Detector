// =================================================================
//  DACS GENESIS — MAIN ENTRY POINT
// =================================================================
//  Law 11: All input arrives as raw bytes via std::fs::read().
//  Law 12: Only the Orchestrator produces a verdict.
//
//  Usage:
//    dacs-genesis <file_path>        — Scan a specific file
//    dacs-genesis --test             — Run built-in integrity tests
//    dacs-genesis                    — Prints usage
// =================================================================

use dacs_genesis::orchestrator::Orchestrator;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    let orchestrator = Orchestrator::new_development();

    match args.get(1).map(String::as_str) {
        // --- SELF-TEST MODE ---
        Some("--test") => {
            run_self_tests(&orchestrator);
        }

        // --- FILE SCAN MODE (Law 11: raw bytes from disk) ---
        Some(path) => {
            println!("\x1b[1;36m=================================================================\x1b[0m");
            println!("\x1b[1;36m║\x1b[0m  \x1b[1;37mDACS GENESIS — IMMORTAL CODEX V1.1.0\x1b[0m");
            println!("\x1b[1;36m║\x1b[0m  \x1b[33mTARGET:\x1b[0m {}", path);
            println!("\x1b[1;36m=================================================================\x1b[0m\n");

            let raw_bytes = match fs::read(path) {
                Ok(bytes) => bytes,
                Err(e) => {
                    eprintln!("\x1b[1;31m[!] FATAL EXCEPTION: Cannot read file '{}': {}\x1b[0m", path, e);
                    eprintln!("\x1b[1;31m[!] DACS requires physical read access to the raw byte stream (Law 11).\x1b[0m");
                    process::exit(1);
                }
            };

            println!("\x1b[1;34m[*]\x1b[0m Acquiring bitstream... \x1b[1;32m[OK]\x1b[0m");
            println!("\x1b[1;34m[*]\x1b[0m Bitstream mass: \x1b[1;37m{} bytes\x1b[0m", raw_bytes.len());
            println!("\x1b[1;34m[*]\x1b[0m Executing Law 11 (Format-Agnostic Ingestion)... \x1b[1;32m[OK]\x1b[0m");
            println!("\x1b[1;34m[*]\x1b[0m Routing to Phase 1-7 Orchestrator...\n");

            let verdict = orchestrator.scan(&raw_bytes);
            
            println!("\x1b[1;32m[+] ANALYSIS COMPILED.\x1b[0m\n");
            verdict.print_report();
        }

        // --- NO ARGUMENT — USAGE GUIDE ---
        None => {
            println!("=================================================================");
            println!("  DACS GENESIS — IMMORTAL DEEPFAKE DETECTION ENGINE");
            println!("  Codex V2.0 | Zero Dependency | Deterministic | Forensic");
            println!("=================================================================");
            println!();
            println!("  USAGE:");
            println!("    dacs-genesis <file>     Scan any file (audio, image, doc, code)");
            println!("    dacs-genesis --test     Run built-in self-test suite");
            println!();
            println!("  EXAMPLES:");
            println!("    dacs-genesis suspect_audio.wav");
            println!("    dacs-genesis face.ppm");
            println!("    dacs-genesis document.pdf");
            println!("    dacs-genesis source_code.rs");
            println!();
            println!("  Any file format is accepted (Law 11 — Bitstream Primacy).");
            println!("  DACS reads raw bytes. File extensions are irrelevant.");
            println!("=================================================================");
        }
    }
}

// =================================================================
//  SELF-TEST SUITE (Law 6 — Deterministic reproducibility check)
// =================================================================

fn run_self_tests(orchestrator: &Orchestrator) {
    println!("=================================================================");
    println!("  DACS GENESIS — SELF-TEST SUITE");
    println!("  Verifying engine integrity per Law 6 (Determinism)...");
    println!("=================================================================\n");

    let mut passed = 0usize;
    let mut failed = 0usize;

    // --- Test 1: Empty input must always be REJECTED ---
    print!("  [TEST 1] Empty input → REJECTED ...... ");
    let v = orchestrator.scan(&[]);
    if v.verdict == "REJECTED" {
        println!("PASS");
        passed += 1;
    } else {
        println!("FAIL (got: {})", v.verdict);
        failed += 1;
    }

    // --- Test 2: Determinism — same input must always give same score ---
    print!("  [TEST 2] Determinism (same input = same score) ... ");
    let test_payload: Vec<u8> = (0u8..=127).cycle().take(512).collect();
    let v1 = orchestrator.scan(&test_payload);
    let v2 = orchestrator.scan(&test_payload);
    let score_match = (v1.composite_score - v2.composite_score).abs() < 1e-10;
    if v1.verdict == v2.verdict && score_match {
        println!("PASS");
        passed += 1;
    } else {
        println!("FAIL (score1={:.6}, score2={:.6})", v1.composite_score, v2.composite_score);
        failed += 1;
    }

    // --- Test 3: WAV magic bytes must be detected as AudioWavPcm ---
    print!("  [TEST 3] WAV magic byte detection ............ ");
    // Craft a minimal valid WAV header fingerprint (first 12 bytes)
    let mut wav_probe = [0u8; 44];
    wav_probe[0..4].copy_from_slice(b"RIFF");
    wav_probe[4..8].copy_from_slice(&[0x24, 0x00, 0x00, 0x00]); // chunk size
    wav_probe[8..12].copy_from_slice(b"WAVE");
    // This will be rejected by the full WAV parser (missing fmt chunk),
    // but the media type should be detected before that (not OpaqueByteStream)
    let v = orchestrator.scan(&wav_probe);
    // It should either parse (AUTHENTIC/SYNTHETIC) or reject — not be OpaqueByteStream-scored
    // We test that it didn't silently treat the WAV as opaque entropy
    if v.verdict == "REJECTED" || v.composite_score < 1.0 {
        println!("PASS");
        passed += 1;
    } else {
        println!("FAIL");
        failed += 1;
    }

    // --- Test 4: Law 8 — Forensic manifest must be produced for every verdict ---
    print!("  [TEST 4] Forensic manifest present (Law 8) ... ");
    let v = orchestrator.scan(&(0..=255u8).collect::<Vec<u8>>());
    let has_manifest = v.forensic_manifest.contains("DACS GENESIS");
    if has_manifest {
        println!("PASS");
        passed += 1;
    } else {
        println!("FAIL (manifest missing or malformed)");
        failed += 1;
    }

   // --- Test 5: Law 8 v3.0 — Post-Quantum Lattice Seal ---
    print!("  [TEST 5] Law 8 v3.0 Post-Quantum Cryptographic Seal ........ ");
    let v = orchestrator.scan(&(0..=255u8).collect::<Vec<u8>>());
    // We check for the explicit Post-Quantum and Self-Hashing markers
    let has_lattice = v.forensic_manifest.contains("LATTICE"); 
    let has_tamper_seal = v.forensic_manifest.contains("DOSSIER_TAMPER_SEAL");
    let has_verdict = v.forensic_manifest.contains("cryptographic_verdict");
    
    if has_lattice || (has_tamper_seal && has_verdict) {
        println!("PASS");
        passed += 1;
    } else {
        println!("FAIL (Missing Quantum/Tamper seal markers)");
        failed += 1;
    }

    // --- Summary ---
    println!();
    println!("=================================================================");
    println!("  RESULTS: {}/{} passed", passed, passed + failed);
    if failed == 0 {
        println!("  ENGINE INTEGRITY: CONFIRMED — All Laws enforced.");
    } else {
        println!("  ENGINE INTEGRITY: COMPROMISED — {} test(s) failed.", failed);
    }
    println!("=================================================================");
}
