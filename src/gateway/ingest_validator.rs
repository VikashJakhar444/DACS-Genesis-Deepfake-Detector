// =================================================================
//  DACS GENESIS: GATEWAY MODULE 6 - INGEST VALIDATOR
// =================================================================
//  Version: 1.0.0 (Immortal Codex Compliant - Zero Dependency)
//  Purpose: Defends against Zip-Bombs, OOM Panics, and Integer Overflows.
//  Forensics: Physical plausibility bounds and checked mathematical arithmetic.
//  Target: Pure Rust bounds checking before ANY heap memory allocation.
// =================================================================

pub struct IngestValidator;

impl IngestValidator {
    // -------------------------------------------------------------
    // PHYSICAL ABSOLUTE MAXIMUMS (IMMORTAL CONSTANTS)
    // -------------------------------------------------------------
    
    // Acoustics: No physical medium transmits information above ~1 MHz (Air limits).
    const MAX_AUDIO_SAMPLE_RATE: f64 = 1_000_000.0; 
    const MIN_AUDIO_SAMPLE_RATE: f64 = 1.0;
    // Physical storage/plausibility limits a single continuous forensic file to 24 hours.
    const MAX_AUDIO_DURATION_SEC: f64 = 86400.0; 

    // Optics: No single physical sensor captures > 1 Gigapixel natively.
    const MAX_IMAGE_DIMENSION: usize = 100_000;
    const MAX_IMAGE_PIXELS: usize = 1_000_000_000; // 1 Gigapixel limit

    // =================================================================
    //  1. ACOUSTIC BOUNDS VERIFICATION
    // =================================================================

    /// Validates raw audio headers against physical acoustic limits.
    /// Must be called BEFORE allocating the f64 vector in `raw_ingest.rs`.
    pub fn validate_audio_bounds(sample_rate: f64, num_samples: usize) -> Result<(), &'static str> {
        if sample_rate < Self::MIN_AUDIO_SAMPLE_RATE || sample_rate > Self::MAX_AUDIO_SAMPLE_RATE {
            return Err("FATAL INGEST REJECTION: Sample rate violates physical acoustic propagation bounds.");
        }

        let max_samples = (sample_rate * Self::MAX_AUDIO_DURATION_SEC) as usize;
        if num_samples > max_samples {
            return Err("FATAL INGEST REJECTION: Audio duration exceeds physical recording limit (24h) or implies a memory-exhaustion Zip-Bomb.");
        }

        Ok(())
    }

    // =================================================================
    //  2. OPTICAL BOUNDS VERIFICATION
    // =================================================================

    /// Validates raw image headers against physical sensor limits.
    /// Defeats integer overflow wrapping attacks and OOM panics.
    /// Must be called BEFORE allocating the f64 vector in `raw_ingest.rs`.
    pub fn validate_image_bounds(width: usize, height: usize) -> Result<(), &'static str> {
        if width == 0 || height == 0 {
            return Err("FATAL INGEST REJECTION: Image dimensions cannot be zero.");
        }

        if width > Self::MAX_IMAGE_DIMENSION || height > Self::MAX_IMAGE_DIMENSION {
            return Err("FATAL INGEST REJECTION: Image dimension exceeds absolute physical sensor manufacturing limits.");
        }

        // THE TRAP: Integer Overflow Check
        // If an attacker sets Width = 65536 and Height = 65536, multiplying them on a 32-bit 
        // system wraps around to 0. We enforce strict checked_mul.
        let total_pixels = match width.checked_mul(height) {
            Some(p) => p,
            None => return Err("FATAL INGEST REJECTION: Integer overflow detected in dimension headers. Malicious file crafted to bypass memory bounds."),
        };

        if total_pixels > Self::MAX_IMAGE_PIXELS {
            return Err("FATAL INGEST REJECTION: Total pixel count exceeds 1 Gigapixel physical optics limit. Malicious Zip-Bomb suspected.");
        }

        Ok(())
    }
}