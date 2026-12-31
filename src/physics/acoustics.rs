// =================================================================
//  DACS GENESIS: PHYSICS MODULE 3 - ACOUSTICS
// =================================================================
//  Version: 1.0.1 (Omega Patched: Mach Guard Singularity Prevention)
//  Purpose: Simulates Sound Wave Propagation and Environment Echo.
//  Forensics: Detects AI studio-audio pasted over dynamic spatial video.
//  Target: Zero-Dependency. Survivable.
// =================================================================

use crate::math::geometry::Vec3;
use crate::math::constants::EPSILON;

/// The physical acoustic environment.
#[derive(Clone, Copy, Debug)]
pub struct AcousticEnvironment {
    pub temperature_celsius: f64,
    pub speed_of_sound: f64, // Calculated dynamically
}

impl AcousticEnvironment {
    /// Initializes the environment and calculates the true speed of sound in air.
    pub fn new(temperature_celsius: f64) -> Self {
        // Physical bounds: Temperature cannot fall below absolute zero (-273.15 C)
        let safe_temp = temperature_celsius.max(-273.15);
        
        // Approximation formula for speed of sound in dry air: c = 331.3 * sqrt(1 + T/273.15)
        let temp_ratio = 1.0 + (safe_temp / 273.15);
        
        let speed_of_sound = 331.3 * temp_ratio.sqrt();
        
        // Guarantee strictly positive speed of sound to prevent divide-by-zero later
        Self {
            temperature_celsius: safe_temp,
            speed_of_sound: speed_of_sound.max(EPSILON),
        }
    }
}

pub struct Acoustics;

impl Acoustics {
    // =================================================================
    //  1. WAVE PROPAGATION & KINETIC FORENSICS
    // =================================================================

    /// The Spatial Doppler Effect (Vector-Based).
    /// Calculates the perceived frequency shift when the audio source and the microphone
    /// (observer) are moving relative to each other in 3D space.
    /// Deepfake Usage: If a vehicle rushes toward the camera, the engine noise pitch MUST
    /// shift upward. A flat spectrogram exposes the AI forgery.
    ///
    /// OMEGA PATCH 2.1: Mach Guard Singularity Prevention.
    /// Returns `(observed_frequency: f64, is_supersonic: bool)`.
    /// - If `is_supersonic = true`, the source pixel velocity has physically broken the sound
    ///   barrier — an immediate forensic anomaly flag for subsonic deepfake subjects.
    pub fn doppler_shift(
        env: &AcousticEnvironment,
        base_frequency: f64,
        source_pos: Vec3,
        source_vel: Vec3,
        observer_pos: Vec3,
        observer_vel: Vec3,
    ) -> (f64, bool) {
        let dir_source_to_observer = (observer_pos - source_pos).normalize();

        // Project velocity vectors onto the line-of-sight axis
        // Positive v_source_proj: source moving TOWARDS observer (pitch rises)
        let v_source_proj = source_vel.dot(dir_source_to_observer);
        // Positive v_observer_proj: observer moving AWAY from source (pitch drops)
        let v_observer_proj = observer_vel.dot(dir_source_to_observer);

        let c = env.speed_of_sound;
        // OMEGA PATCH 2.1: Mach Guard at 0.98c to prevent NaN/INFINITY at the Mach cone
        let mach_guard = c * 0.98;

        // Flag if the source pixel velocity is at or beyond the speed of sound
        let is_supersonic = v_source_proj >= c;

        // Clamp both velocities to the safe sub-Mach boundary
        let safe_v_source = v_source_proj.min(mach_guard);
        let safe_v_observer = v_observer_proj.clamp(-mach_guard, mach_guard);

        // Safe denominator — `.max(EPSILON)` is the absolute last line of defense
        let safe_denom = (c - safe_v_source).max(EPSILON);
        let observed_frequency = base_frequency * ((c - safe_v_observer) / safe_denom);

        // Frequencies cannot be physically negative
        (observed_frequency.max(0.0), is_supersonic)
    }

    /// Inverse-Square Law for Acoustic Intensity.
    /// Sound intensity drops exponentially as the wave expands spherically.
    /// Deepfake Usage: If a person speaks from 10 meters away, their audio amplitude must mathematically match the distance. If their voice is full-volume, it's a studio dub.
    pub fn attenuation(source_power: f64, distance: f64) -> f64 {
        if distance < EPSILON { return source_power; }
        // I = P / (4 * pi * r^2)
        source_power / (4.0 * std::f64::consts::PI * distance * distance)
    }

    /// Audio-Visual Latency (The Speed of Sound Delay).
    /// Calculates exactly how many milliseconds it takes for sound to reach the camera lens.
    /// Deepfake Usage: Verifying exact impact synchronization. If a bat hits a ball 100 meters away, the sound MUST arrive ~0.29 seconds later. If it is instantly synced to the visual frame, it's a fake.
    pub fn time_of_flight(env: &AcousticEnvironment, distance: f64) -> f64 {
        distance / env.speed_of_sound
    }

    // =================================================================
    //  2. ENVIRONMENTAL FORENSICS (ROOM IMPULSE RESPONSE)
    // =================================================================

    /// Sabine's Equation for Reverberation Time (RT60).
    /// Calculates the time (in seconds) required for sound to decay by 60 decibels in an enclosed space.
    /// Deepfake Usage: We map the visible dimensions of a room in the video. We plug the volume and material absorption into this equation. We compare the result to the decay of the audio track. If they don't match, the audio was not recorded in that room.
    pub fn sabine_rt60(room_volume_m3: f64, total_absorption_sabins: f64) -> f64 {
        if total_absorption_sabins < EPSILON {
            return 0.0; // Infinite echo (anechoic boundary protection)
        }
        // RT60 = 0.161 * (V / A)
        0.161 * (room_volume_m3 / total_absorption_sabins)
    }

    /// Impulse Response Flatness (Time-Domain Convolution Reversal).
    /// Real acoustic environments have a long-tail diffuse exponential decay. If a signal
    /// contains artificial reverb generated in the frequency domain, the inverse impulse response
    /// exhibits unnaturally flat tails. By taking the autocorrelation (central peak vs lag-1),
    /// we measure the sharpness. AI generated acoustics often smear the energy.
    pub fn verify_impulse_response_flatness(signal: &[f64]) -> f64 {
        let n = signal.len();
        if n < 2 { return 0.0; } // Too short

        let mut center_energy = 0.0;
        let mut lag1_energy = 0.0;

        for i in 0..(n - 1) {
            center_energy += signal[i] * signal[i];
            lag1_energy += signal[i] * signal[i + 1];
        }
        center_energy += signal[n - 1] * signal[n - 1]; // add last element to lag0

        if center_energy < EPSILON {
            return 1.0; // Absolute silence is flat
        }

        // Ratio of adjacent sample correlation to self-energy. (0.0 to 1.0)
        // High correlation (near 1.0) means smeared/flat response (AI reverb). 
        // Real transients are un-correlated with immediate neighbors in noise tails.
        (lag1_energy / center_energy).abs().clamp(0.0, 1.0)
    }
}