// =================================================================
//  DACS GENESIS: GATEWAY MODULE 1 — THE RAW INGESTOR
// =================================================================
//  Version: 3.0.0 (IMMORTAL CODEX COMPLIANT — LAW 11 ENFORCED)
//  Purpose: Bypasses OS codecs to ingest pure physical signal data.
//
//  CONSTITUTIONAL COMPLIANCE (Law 11 — Bitstream Primacy):
//  - All parsing is done from raw bytes with ZERO external dependency.
//  - File extensions and MIME types are NEVER consulted.
//  - Every known compression format has a raw byte fallback extraction.
//
//  Supported parsers (ZERO dependency, pure bit-shifting):
//    1. WAV PCM      — any channel count, any bit depth (8/16/24/32)
//    2. Netpbm       — P5 Grayscale, P6 RGB (any maxval)
//    3. JPEG Struct  — extracts DCT quantisation table values as signal
//    4. MP4 Proxy    — extracts NAL unit sizes as frame-level signal
//    5. Raw proxy    — all other formats return raw byte signal
// =================================================================


pub struct RawIngest;

impl RawIngest {

    // =================================================================
    //  1. UNIVERSAL PCM AUDIO PARSER (RIFF WAV)
    // =================================================================
    //  Handles: Mono, Stereo, N-channel
    //  Handles: 8-bit unsigned, 16-bit signed, 24-bit signed, 32-bit IEEE float
    //  Mixes all channels down to mono (channel average)
    //  Returns: (sample_rate_hz, normalized_mono_signal [-1.0, 1.0])
    // =================================================================

    /// Parses a RIFF WAV file into a normalized mono f64 array.
    /// Handles any channel count (mono/stereo/surround) and bit depths 8/16/24/32.
    /// Multi-channel files are mixed to mono (arithmetic mean of channels).
    /// This is Law 11 compliant — format parsed from raw bytes only.
    pub fn parse_wav_pcm(raw_bytes: &[u8]) -> Result<(f64, Vec<f64>), &'static str> {
        if raw_bytes.len() < 44 {
            return Err("WAV: too short to contain a valid RIFF header.");
        }

        // 1. Verify RIFF / WAVE identity
        if &raw_bytes[0..4] != b"RIFF" || &raw_bytes[8..12] != b"WAVE" {
            return Err("WAV: missing RIFF/WAVE signature.");
        }

        // 2. Scan for the fmt chunk (may not start at byte 12)
        let mut fmt_offset: Option<usize> = None;
        let mut data_offset: Option<usize> = None;
        let mut data_size: usize = 0;
        let mut cursor = 12usize;

        while cursor + 8 <= raw_bytes.len() {
            let tag = &raw_bytes[cursor..cursor + 4];
            let chunk_size = u32::from_le_bytes([
                raw_bytes[cursor + 4], raw_bytes[cursor + 5],
                raw_bytes[cursor + 6], raw_bytes[cursor + 7],
            ]) as usize;

            if tag == b"fmt " {
                fmt_offset = Some(cursor + 8);
            } else if tag == b"data" {
                data_offset = Some(cursor + 8);
                data_size = chunk_size;
                break; // data is always the last chunk we care about
            }
            cursor += 8 + chunk_size;
            // Pad to even byte boundary per RIFF spec
            if cursor % 2 != 0 { cursor += 1; }
        }

        let fmt_pos = fmt_offset.ok_or("WAV: 'fmt ' chunk not found.")?;
        let data_pos = data_offset.ok_or("WAV: 'data' chunk not found.")?;

        // 3. Parse fmt chunk fields (ensuring we have at least 16 bytes for the standard header)
        if fmt_pos + 16 > raw_bytes.len() {
            return Err("WAV: 'fmt ' chunk is truncated or malformed.");
        }

        let audio_format = u16::from_le_bytes([raw_bytes[fmt_pos], raw_bytes[fmt_pos + 1]]);
        // Format 1 = PCM integer, Format 3 = IEEE float, Format 0xFFFE = Extensible
        let is_ieee_float  = audio_format == 3;
        let is_extensible  = audio_format == 0xFFFE;
        if audio_format != 1 && !is_ieee_float && !is_extensible {
            return Err("WAV: unsupported encoding. Only PCM (1), Float (3), and Extensible (0xFFFE) are supported.");
        }

        let num_channels    = u16::from_le_bytes([raw_bytes[fmt_pos + 2], raw_bytes[fmt_pos + 3]]) as usize;
        let sample_rate     = u32::from_le_bytes([
            raw_bytes[fmt_pos + 4], raw_bytes[fmt_pos + 5],
            raw_bytes[fmt_pos + 6], raw_bytes[fmt_pos + 7],
        ]) as f64;
        let bits_per_sample = u16::from_le_bytes([raw_bytes[fmt_pos + 14], raw_bytes[fmt_pos + 15]]) as usize;

        if num_channels == 0 {
            return Err("WAV: zero channels reported — malformed header.");
        }
        if !(bits_per_sample == 8 || bits_per_sample == 16 || bits_per_sample == 24 || bits_per_sample == 32) {
            return Err("WAV: unsupported bit depth. DACS supports 8, 16, 24, 32 bit.");
        }

        let bytes_per_sample = bits_per_sample / 8;
        let frame_size = bytes_per_sample * num_channels;

        if data_pos + data_size > raw_bytes.len() {
            // Tolerate slightly truncated files — analyze what we have
            data_size = raw_bytes.len().saturating_sub(data_pos);
        }

        if frame_size == 0 || data_size < frame_size {
            return Err("WAV: data chunk too small for even a single frame.");
        }

        let num_frames = data_size / frame_size;
        let mut mono_signal = Vec::with_capacity(num_frames);

        for frame_idx in 0..num_frames {
            let frame_start = data_pos + frame_idx * frame_size;
            let mut channel_sum = 0.0f64;

            for ch in 0..num_channels {
                let sample_start = frame_start + ch * bytes_per_sample;
                if sample_start + bytes_per_sample > raw_bytes.len() { break; }

                let sample_val: f64 = match (bits_per_sample, is_ieee_float) {
                    (8, false) => {
                        // 8-bit WAV is unsigned (0..255), center at 128
                        let u = raw_bytes[sample_start] as f64;
                        (u - 128.0) / 128.0
                    }
                    (16, false) => {
                        let s = i16::from_le_bytes([raw_bytes[sample_start], raw_bytes[sample_start + 1]]);
                        (s as f64) / 32768.0
                    }
                    (24, false) => {
                        // Reconstruct sign-extended 24-bit int
                        let b0 = raw_bytes[sample_start] as i32;
                        let b1 = raw_bytes[sample_start + 1] as i32;
                        let b2 = raw_bytes[sample_start + 2] as i32;
                        let raw = b0 | (b1 << 8) | (b2 << 16);
                        // Sign extend from bit 23
                        let signed = if raw & 0x800000 != 0 { raw | !0xFFFFFF } else { raw };
                        (signed as f64) / 8_388_608.0
                    }
                    (32, true) => {
                        // IEEE 754 float
                        let bytes = [
                            raw_bytes[sample_start],     raw_bytes[sample_start + 1],
                            raw_bytes[sample_start + 2], raw_bytes[sample_start + 3],
                        ];
                        let f = f32::from_le_bytes(bytes);
                        (f as f64).clamp(-1.0, 1.0)
                    }
                    (32, false) => {
                        // 32-bit signed integer PCM
                        let s = i32::from_le_bytes([
                            raw_bytes[sample_start],     raw_bytes[sample_start + 1],
                            raw_bytes[sample_start + 2], raw_bytes[sample_start + 3],
                        ]);
                        (s as f64) / 2_147_483_648.0
                    }
                    _ => 0.0,
                };
                channel_sum += sample_val;
            }

            // Mix to mono: arithmetic mean of all channels
            mono_signal.push((channel_sum / num_channels as f64).clamp(-1.0, 1.0));
        }

        Ok((sample_rate, mono_signal))
    }

    // =================================================================
    //  2. UNIVERSAL IMAGE PARSER (NETPBM — PURE PIXEL ACCESS)
    // =================================================================

    /// Parses a Netpbm image (P5 grayscale or P6 RGB), any bit depth (maxval 1-65535).
    /// Returns: (width, height, normalized_luminance_signal [0.0, 1.0])
    pub fn parse_netpbm(raw_bytes: &[u8]) -> Result<(usize, usize, Vec<f64>), &'static str> {
        if raw_bytes.len() < 10 {
            return Err("Netpbm: file too short.");
        }

        let is_p6 = &raw_bytes[0..2] == b"P6"; // Binary RGB
        let is_p5 = &raw_bytes[0..2] == b"P5"; // Binary Grayscale

        if !is_p6 && !is_p5 {
            return Err("Netpbm: not P5 or P6 magic number.");
        }

        let mut offset = 2;
        let width   = Self::read_ascii_int(raw_bytes, &mut offset)?;
        let height  = Self::read_ascii_int(raw_bytes, &mut offset)?;
        let max_val = Self::read_ascii_int(raw_bytes, &mut offset)?;

        if width == 0 || height == 0 || max_val == 0 {
            return Err("Netpbm: zero dimension or zero maxval.");
        }

        let bytes_per_channel = if max_val > 255 { 2 } else { 1 };
        let channels = if is_p6 { 3 } else { 1 };
        let expected = width * height * channels * bytes_per_channel;

        if offset + expected > raw_bytes.len() {
            return Err("Netpbm: pixel data truncated.");
        }

        let scale = max_val as f64;
        let mut pixels = Vec::with_capacity(width * height);
        let mut i = offset;

        for _ in 0..(width * height) {
            let lum = if is_p6 {
                // Read 3 channels → Rec. 601 luminance
                let r = Self::read_px_channel(raw_bytes, &mut i, bytes_per_channel);
                let g = Self::read_px_channel(raw_bytes, &mut i, bytes_per_channel);
                let b = Self::read_px_channel(raw_bytes, &mut i, bytes_per_channel);
                (0.299 * r + 0.587 * g + 0.114 * b) / scale
            } else {
                let v = Self::read_px_channel(raw_bytes, &mut i, bytes_per_channel);
                v / scale
            };
            pixels.push(lum.clamp(0.0, 1.0));
        }

        Ok((width, height, pixels))
    }

    #[inline]
    fn read_px_channel(bytes: &[u8], offset: &mut usize, bpc: usize) -> f64 {
        if *offset + bpc > bytes.len() {
            return 0.0;
        }
        let val = if bpc == 2 {
            u16::from_be_bytes([bytes[*offset], bytes[*offset + 1]]) as f64
        } else {
            bytes[*offset] as f64
        };
        *offset += bpc;
        val
    }

    // =================================================================
    //  3. JPEG STRUCTURAL PARSER (DCT Quantisation Table Forensics)
    // =================================================================
    //  Walks the JPEG segment chain (SOI → APPn → DQT → SOF → EOI).
    //  Extracts every DCT quantisation table coefficient as a normalized
    //  f64 signal in [0.0, 1.0].
    //
    //  Forensic basis:
    //  - Real cameras use manufacturer-specific quant tables that follow
    //    the psychovisual model (ISO/IEC 10918-1 Annex K baseline).
    //  - AI generators (Midjourney, DALL-E, SD) use either:
    //    (a) Perfectly uniform tables (all values = 1 or 2) = AI flag
    //    (b) Completely absent quant tables (no DQT) = AI flag
    //    (c) Tables with values outside 1-255 = bitstream forgery
    //  Returns: normalized quant table values [0..1] + app_marker bytes
    // =================================================================

    /// Extracts DCT quantization table coefficients from a JPEG bytestream.
    /// These coefficients are unique fingerprints of the encoding device/software.
    /// Returns the normalized coefficients as a forensic signal vector.
    pub fn parse_jpeg_dct_signal(raw_bytes: &[u8]) -> Option<Vec<f64>> {
        let n = raw_bytes.len();
        if n < 4 {
            return None;
        }
        // Verify JPEG SOI marker: FF D8
        if raw_bytes[0] != 0xFF || raw_bytes[1] != 0xD8 {
            return None;
        }

        let mut signal: Vec<f64> = Vec::new();
        let mut cursor = 2usize;

        // Walk JPEG segment chain
        while cursor + 4 <= n {
            // Every segment starts with 0xFF followed by a marker byte
            if raw_bytes[cursor] != 0xFF {
                // Not a valid marker — skip and search
                cursor += 1;
                continue;
            }
            let marker = raw_bytes[cursor + 1];

            // SOI (D8) and EOI (D9) have no length field
            if marker == 0xD8 || marker == 0xD9 {
                cursor += 2;
                continue;
            }
            // Fill byte — skip
            if marker == 0xFF {
                cursor += 1;
                continue;
            }

            if cursor + 4 > n {
                break;
            }

            // Segment length (big-endian u16) includes itself but not the FF+marker
            let seg_len = u16::from_be_bytes([raw_bytes[cursor + 2], raw_bytes[cursor + 3]]) as usize;
            if seg_len < 2 || cursor + 2 + seg_len > n {
                break;
            }

            let seg_data = &raw_bytes[cursor + 4..cursor + 2 + seg_len];

            // DQT — Define Quantization Table (marker 0xDB)
            if marker == 0xDB {
                // A DQT segment may contain multiple tables.
                // Each table: 1 byte (precision|table_id), then 64 coefficients.
                let mut dqt_cur = 0usize;
                while dqt_cur + 65 <= seg_data.len() {
                    let precision_byte = seg_data[dqt_cur];
                    let _table_id  = precision_byte & 0x0F;
                    let is_16bit   = (precision_byte >> 4) & 0x0F == 1;
                    dqt_cur += 1;

                    // Extract the 64 DCT coefficients (zig-zag order)
                    for k in 0..64 {
                        let coeff: f64 = if is_16bit {
                            if dqt_cur + 2 > seg_data.len() { break; }
                            let v = u16::from_be_bytes([seg_data[dqt_cur], seg_data[dqt_cur + 1]]);
                            dqt_cur += 2;
                            v as f64
                        } else {
                            if dqt_cur >= seg_data.len() { break; }
                            let v = seg_data[dqt_cur];
                            dqt_cur += 1;
                            v as f64
                        };
                        // Normalize from [1..255] to [0.0..1.0]
                        // Standard max quantisation value is 255 (worst quality)
                        signal.push((coeff / 255.0).clamp(0.0, 1.0));
                        let _ = k;
                    }
                }
            }

            // APP0-APP15 (0xE0-0xEF) — contain EXIF software tags
            // We extract the raw bytes of app segments as supplementary signal
            // (AI generation tools leave specific fingerprints in APP1/EXIF)
            if (0xE0..=0xEF).contains(&marker) && seg_data.len() >= 4 {
                // Add the normalized ASCII codes of the first 16 bytes
                // (contains creator software name: "JFIF", "Exif", "Adobe", etc.)
                for &b in seg_data.iter().take(16) {
                    signal.push(b as f64 / 255.0);
                }
            }

            cursor += 2 + seg_len;

            // SOF markers mark end of structural header — stop after first SOF
            // (0xC0=SOF0 baseline, 0xC2=SOF2 progressive)
            if marker == 0xC0 || marker == 0xC2 || marker == 0xC4 {
                break;
            }
        }

        if signal.len() >= 16 {
            Some(signal)
        } else {
            None // No DQT tables found — structurally suspicious
        }
    }

    // =================================================================
    //  4. MP4/VIDEO STRUCTURAL PARSER (NAL Frame-Level Signal)
    // =================================================================
    //  Walks the MP4/video box structure and extracts the sizes of
    //  individual NAL units (network abstraction layer units, H.264/H.265).
    //  These sizes form a frame-level signal whose statistical properties
    //  differ strongly between AI-generated and real video.
    //
    //  Forensic basis:
    //  Real video: NAL unit sizes vary organically (scene complexity-driven).
    //  AI video (Sora, Kling, Gen-2): NAL sizes are suspiciously uniform
    //  (constant-bitrate mode from latent-space generation).
    // =================================================================

    /// Extracts NAL unit size distribution from MP4/MOV/H.264 bytestream.
    /// Returns the normalized size sequence as a forensic signal vector.
    pub fn parse_mp4_frame_signal(raw_bytes: &[u8]) -> Option<Vec<f64>> {
        let n = raw_bytes.len();
        if n < 8 {
            return None;
        }

        let mut sizes: Vec<f64> = Vec::new();
        let mut cursor = 0usize;
        let mut max_size: f64 = 1.0;

        // Walk ISO Base Media File Format (ISOBMFF) boxes
        // Each box: 4-byte big-endian size, 4-byte ASCII FourCC type
        while cursor + 8 <= n && sizes.len() < 4096 {
            let box_size = u32::from_be_bytes([raw_bytes[cursor], raw_bytes[cursor+1], raw_bytes[cursor+2], raw_bytes[cursor+3]]) as usize;
            let box_type = &raw_bytes[cursor + 4..cursor + 8];

            // Prevent infinite loops if box_size is 0 or malformed
            if box_size == 0 || cursor + box_size <= cursor {
                break;
            }

            // "mdat" box contains the actual compressed media frames
            if box_type == b"mdat" && box_size >= 8 {
                let mdat_data = &raw_bytes[cursor + 8..((cursor + box_size).min(n))];
                // Walk NAL units inside mdat (H.264 Annex B: 4-byte start codes 00 00 00 01)
                let mut mdat_cur = 0usize;
                while mdat_cur + 5 < mdat_data.len() {
                    // Look for H.264 start codes
                    let is_start_code =
                        mdat_data[mdat_cur]     == 0x00 &&
                        mdat_data[mdat_cur + 1] == 0x00 &&
                        mdat_data[mdat_cur + 2] == 0x00 &&
                        mdat_data[mdat_cur + 3] == 0x01;

                    if is_start_code {
                        // Find next start code to calculate this NAL unit's size
                        let mut next = mdat_cur + 4;
                        while next + 4 < mdat_data.len() {
                            if mdat_data[next]     == 0x00 &&
                               mdat_data[next + 1] == 0x00 &&
                               mdat_data[next + 2] == 0x00 &&
                               mdat_data[next + 3] == 0x01 {
                                break;
                            }
                            next += 1;
                        }
                        let nal_size = (next - mdat_cur - 4) as f64;
                        if nal_size > 0.0 {
                            if nal_size > max_size { max_size = nal_size; }
                            sizes.push(nal_size);
                        }
                        mdat_cur = next;
                    } else {
                        mdat_cur += 1;
                    }
                }
            }

            // Advance to next box
            if box_size == 0 { break; } // box extends to EOF
            if box_size < 8 { cursor += 8; } else { cursor += box_size; }
        }

        if !sizes.is_empty() {
            // Normalize sizes to [0.0, 1.0]
            let normalized: Vec<f64> = sizes.iter().map(|&s| (s / max_size).clamp(0.0, 1.0)).collect();
            Some(normalized)
        } else {
            // No NAL units found. The container might only have audio or be malformed.
            None
        }
    }

    // =================================================================
    //  5. RAW BYTE SIGNAL PROXY
    // =================================================================
    //  For any format we cannot fully decode:
    //  Extract a meaningful signal from the raw bytes.
    //  The signal retains real statistical properties of the original data.
    //  Entropy is entropy — physics applies to compressed bytes too.
    // =================================================================

    /// Extracts a normalized f64 signal from raw bytes (universal fallback).
    /// Skips any leading header bytes (estimated by first non-repeating offset).
    /// Returns signal normalized to [0.0, 1.0].
    pub fn extract_raw_signal(raw_bytes: &[u8]) -> Vec<f64> {
        // Skip potential header zeros to reach actual content
        let start = Self::estimate_header_end(raw_bytes, 4096);
        let end = raw_bytes.len();
        let slice = &raw_bytes[start..end];
        
        const MAX_RAW_SAMPLES: usize = 200_000;
        if slice.len() <= MAX_RAW_SAMPLES {
            slice.iter().map(|&b| b as f64 / 255.0).collect()
        } else {
            let step = slice.len() as f64 / MAX_RAW_SAMPLES as f64;
            (0..MAX_RAW_SAMPLES).map(|i| {
                slice[(i as f64 * step) as usize] as f64 / 255.0
            }).collect()
        }
    }

    /// Heuristic: find where the header ends by detecting the first run of
    /// varied bytes (entropy > 0.5 in a 32-byte window).
    fn estimate_header_end(bytes: &[u8], max_scan: usize) -> usize {
        let scan_to = bytes.len().min(max_scan);
        if scan_to < 32 { return 0; }

        for i in 0..(scan_to - 32) {
            let window = &bytes[i..i + 32];
            let mut counts = [0u16; 256];
            for &b in window { counts[b as usize] += 1; }
            let distinct = counts.iter().filter(|&&c| c > 0).count();
            if distinct > 12 {
                return i; // Likely past structured header bytes
            }
        }
        0
    }

    // =================================================================
    //  4. INTERNAL HELPERS
    // =================================================================

    /// Helper: read ASCII decimal integer from Netpbm header skipping comments.
    fn read_ascii_int(bytes: &[u8], offset: &mut usize) -> Result<usize, &'static str> {
        let mut value = 0usize;
        let mut in_comment = false;
        let mut found_digit = false;

        while *offset < bytes.len() {
            let c = bytes[*offset];

            if in_comment {
                if c == b'\n' { in_comment = false; }
                *offset += 1;
                continue;
            }
            if c == b'#' {
                in_comment = true;
                *offset += 1;
                continue;
            }
            if c.is_ascii_digit() {
                value = value * 10 + (c - b'0') as usize;
                found_digit = true;
                *offset += 1;
            } else if c.is_ascii_whitespace() {
                *offset += 1;
                if found_digit { return Ok(value); }
            } else {
                return Err("Netpbm: corrupted ASCII header character.");
            }
        }
        Err("Netpbm: unexpected EOF in header.")
    }
}