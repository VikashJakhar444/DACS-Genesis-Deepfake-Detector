// =================================================================
//  DACS GENESIS: SAMPLE VALIDATION TOOL
// =================================================================
//  Version: 1.1.0
//  Purpose: Batch-scans every file in `samples/` and writes a
//           calibration report to `samples/VALIDATION_REPORT.md`.
//  Usage:   cargo run --bin validate_samples
// =================================================================

#![allow(warnings)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use dacs_genesis::orchestrator::{Orchestrator, ConfidenceTier};

fn main() {
    println!("================================================================");
    println!("  DACS GENESIS — BATCH VALIDATION ENGINE v1.1.0");
    println!("================================================================\n");

    let orchestrator = Orchestrator::new_development();
    let samples_root = Path::new("samples");

    let categories = [
        ("images",   "images/real",     "images/synthetic"),
        ("videos",   "videos/real",     "videos/synthetic"),
        ("audio",    "audio/real",      "audio/synthetic"),
        ("code",     "code/real",       "code/synthetic"),
        ("docs",     "docs/real",       "docs/synthetic"),
    ];

    let mut report_lines: Vec<String> = Vec::new();
    report_lines.push("# DACS GENESIS — VALIDATION REPORT".to_string());
    report_lines.push(format!("**Generated:** 2026-03-14 | Engine v1.2.0 | All 7 Phases Active"));
    report_lines.push(String::new());
    report_lines.push("> **Scoring:** 0.0 = Physical Reality | 1.0 = Artificial Generative".to_string());
    report_lines.push("> Threshold: ~0.45 (Media Dependent) | Law 11 Adaptive Scoring Active".to_string());
    report_lines.push(String::new());
    report_lines.push("---".to_string());
    report_lines.push(String::new());

    let mut total_real_scores: Vec<f64> = Vec::new();
    let mut total_synthetic_scores: Vec<f64> = Vec::new();
    let mut total_files = 0usize;
    let mut correct_real = 0usize;
    let mut correct_synthetic = 0usize;

    for (category, real_dir, synth_dir) in &categories {
        println!("=== Category: {} ===", category.to_uppercase());

        report_lines.push(format!("## 📂 {}", category.to_uppercase()));
        report_lines.push(String::new());
        report_lines.push(format!("| File | Size (Bytes) | Label | Score | Verdict | Confidence | Correct? |"));
        report_lines.push(format!("|------|--------------|-------|-------|---------|------------|----------|"));

        // Scan REAL files
        let real_path = samples_root.join(real_dir);
        let real_files = collect_files(&real_path);
        for file_path in &real_files {
            let result = scan_file(&orchestrator, file_path);
            let is_correct = result.verdict == "AUTHENTIC";
            let row = format!(
                "| {} | {} | 🟢 REAL | {:.4} | {} | {} | {} |",
                file_path.file_name().unwrap_or_default().to_string_lossy(),
                result.size,
                result.score,
                result.verdict,
                result.confidence,
                if is_correct { "✅" } else { "❌" }
            );
            println!("  [REAL]      {:<40} score={:.4}  {}",
                file_path.file_name().unwrap_or_default().to_string_lossy(),
                result.score,
                if is_correct { "✅ CORRECT" } else { "❌ MISSED" }
            );
            report_lines.push(row);
            total_real_scores.push(result.score);
            total_files += 1;
            if is_correct { correct_real += 1; }
        }

        // Scan SYNTHETIC files
        let synth_path = samples_root.join(synth_dir);
        let synth_files = collect_files(&synth_path);
        for file_path in &synth_files {
            let result = scan_file(&orchestrator, file_path);
            let is_correct = result.verdict == "SYNTHETIC";
            let row = format!(
                "| {} | {} | 🔴 SYNTHETIC | {:.4} | {} | {} | {} |",
                file_path.file_name().unwrap_or_default().to_string_lossy(),
                result.size,
                result.score,
                result.verdict,
                result.confidence,
                if is_correct { "✅" } else { "❌" }
            );
            println!("  [SYNTHETIC] {:<40} score={:.4}  {}",
                file_path.file_name().unwrap_or_default().to_string_lossy(),
                result.score,
                if is_correct { "✅ CORRECT" } else { "❌ MISSED" }
            );
            report_lines.push(row);
            total_synthetic_scores.push(result.score);
            total_files += 1;
            if is_correct { correct_synthetic += 1; }
        }

        report_lines.push(String::new());
        println!();
    }

    // --- Summary Statistics ---
    let real_mean = mean(&total_real_scores);
    let synth_mean = mean(&total_synthetic_scores);
    let accuracy = if total_files > 0 {
        (correct_real + correct_synthetic) as f64 / total_files as f64 * 100.0
    } else {
        0.0
    };

    let separation = if synth_mean > real_mean { synth_mean - real_mean } else { 0.0 };

    println!("================================================================");
    println!("  VALIDATION RESULTS");
    println!("================================================================");
    println!("  Total files scanned:     {}", total_files);
    println!("  Real files avg score:    {:.4}  (target: < 0.40)", real_mean);
    println!("  Synthetic files avg:     {:.4}  (target: > 0.60)", synth_mean);
    println!("  Score separation:        {:.4}  (larger = better calibration)", separation);
    println!("  Overall accuracy:        {:.1}%", accuracy);
    println!("================================================================");

    report_lines.push("---".to_string());
    report_lines.push(String::new());
    report_lines.push("## 📊 Summary Statistics".to_string());
    report_lines.push(String::new());
    report_lines.push(format!("| Metric | Value |"));
    report_lines.push(format!("|--------|-------|"));
    report_lines.push(format!("| Total files scanned | {} |", total_files));
    report_lines.push(format!("| Real files — avg score | **{:.4}** (target: < 0.40) |", real_mean));
    report_lines.push(format!("| Synthetic files — avg score | **{:.4}** (target: > 0.60) |", synth_mean));
    report_lines.push(format!("| Score separation | **{:.4}** (the wider the better) |", separation));
    report_lines.push(format!("| Overall detection accuracy | **{:.1}%** |", accuracy));
    report_lines.push(String::new());

    // Calibration verdict
    let calibration = if separation > 0.25 {
        "✅ EXCELLENT — Engine is well-calibrated. Thresholds are valid."
    } else if separation > 0.10 {
        "⚠️ PARTIAL — Score separation present but thresholds may need tuning."
    } else if total_files == 0 {
        "ℹ️ NO SAMPLES — Add files to the samples/ folders and re-run."
    } else {
        "❌ WEAK — Low separation. Individual module thresholds need calibration review."
    };

    report_lines.push(format!("### Calibration Verdict\n{}", calibration));
    report_lines.push(String::new());
    report_lines.push("---".to_string());
    report_lines.push("*Generated by DACS GENESIS v1.1.0 | Zero Dependency | Deterministic*".to_string());

    // Write report
    let report_path = samples_root.join("VALIDATION_REPORT.md");
    match fs::File::create(&report_path) {
        Ok(mut f) => {
            if let Err(e) = writeln!(f, "{}", report_lines.join("\n")) {
                eprintln!("Failed to write report: {}", e);
            } else {
                println!("\n  Report saved: {}", report_path.display());
            }
        }
        Err(e) => eprintln!("Failed to create report file: {}", e),
    }
}

struct ScanResult {
    score: f64,
    verdict: &'static str,
    confidence: String,
    size: usize,
}

fn scan_file(orchestrator: &Orchestrator, path: &Path) -> ScanResult {
    let start = Instant::now();
    let raw_bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("    [!] Cannot read {:?}: {}", path, e);
            return ScanResult { score: 0.0, verdict: "REJECTED", confidence: "N/A".to_string(), size: 0 };
        }
    };
    let sample = &raw_bytes[..];

    let verdict = orchestrator.scan(sample);
    let elapsed = start.elapsed();

    let confidence = match verdict.confidence {
        ConfidenceTier::Forensic => "FORENSIC",
        ConfidenceTier::Indicative => "INDICATIVE",
        ConfidenceTier::LowConfidence => "LOW",
    };

    eprintln!("    [timing] {:?} → {:.2}ms (size: {} bytes)", path.file_name().unwrap_or_default(), elapsed.as_millis(), raw_bytes.len());

    ScanResult {
        score: verdict.composite_score,
        verdict: verdict.verdict,
        confidence: confidence.to_string(),
        size: raw_bytes.len(),
    }
}

fn collect_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if !dir.exists() { return files; }

    match fs::read_dir(dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    // Skip hidden files and the README
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    if !name.starts_with('.') && name != "README.md" {
                        files.push(path);
                    }
                }
            }
        }
        Err(e) => eprintln!("[!] Can't read {:?}: {}", dir, e),
    }
    files.sort();
    files
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() { return 0.0; }
    v.iter().sum::<f64>() / v.len() as f64
}
