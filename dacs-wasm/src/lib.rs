#![allow(unused_imports)]
use wasm_bindgen::prelude::*;
use serde::Serialize;

// We define serializable structures for the web response
#[derive(Serialize)]
pub struct WasmPhaseScore {
    pub module_name: String,
    pub score: f64,
    pub explanation: String,
    pub contributes_to_coherence: bool,
}

#[derive(Serialize)]
pub struct WasmVerdict {
    pub verdict: String,
    pub composite_score: f64,
    pub confidence: String,
    pub emulation_suspected: bool,
    pub bias_risk_detected: bool,
    pub forensic_manifest: String,
    pub phase_scores: Vec<WasmPhaseScore>,
}

#[wasm_bindgen]
pub struct DacsEngine {
    // We store the raw private key bytes so we can construct an Orchestrator on each scan.
    // Orchestrator doesn't implement Clone so we reconstruct it each call.
    _marker: u8,
}

#[wasm_bindgen]
impl DacsEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        DacsEngine { _marker: 0 }
    }

    /// Scans a raw byte slice (from JavaScript Uint8Array)
    /// Returns a JSON string containing the full analysis dossier.
    #[wasm_bindgen]
    pub fn scan_media(&self, raw_bytes: &[u8]) -> Result<String, JsValue> {
        use dacs_genesis::orchestrator::{Orchestrator, ConfidenceTier};

        let orchestrator = Orchestrator::new_development();
        let verdict = orchestrator.scan(raw_bytes);

        let confidence_str = match verdict.confidence {
            ConfidenceTier::Forensic      => "FORENSIC",
            ConfidenceTier::Indicative    => "INDICATIVE",
            ConfidenceTier::LowConfidence => "LOW_CONFIDENCE",
        };

        let phase_scores: Vec<WasmPhaseScore> = verdict.phase_scores.into_iter().map(|p| WasmPhaseScore {
            module_name: p.module_name.to_string(),
            score: p.score,
            explanation: p.explanation,
            contributes_to_coherence: p.contributes_to_coherence,
        }).collect();

        let wasm_verdict = WasmVerdict {
            verdict: verdict.verdict.to_string(),
            composite_score: verdict.composite_score,
            confidence: confidence_str.to_string(),
            emulation_suspected: verdict.emulation_suspected,
            bias_risk_detected: verdict.bias_risk_detected,
            forensic_manifest: verdict.forensic_manifest,
            phase_scores,
        };

        match serde_json::to_string(&wasm_verdict) {
            Ok(json) => Ok(json),
            Err(e) => Err(JsValue::from_str(&format!("Serialization error: {}", e))),
        }
    }
}
