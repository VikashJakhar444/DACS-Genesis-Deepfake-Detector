# GATEWAY MODULE 01: THE RAW INGESTOR (THE DECODER PARADOX)

**Version:** 1.0.0 (Codex Compliant - Zero Dependency)
**Dependencies:** None (Pure Rust Byte Parsing)

## 1. Philosophy: Owning the Front Door
If a forensic engine relies on an operating system or an external library (like FFmpeg) to decode `.mp4` or `.jpeg` files, the engine is not immortal. It is tethered to the lifecycle of those external dependencies. Codecs change, APIs deprecate, and vulnerabilities are exploited. DACS GENESIS solves the "Decoder Paradox" by forcing the physical world to speak its language. 

## 2. The Unbreakable Formats
DACS strictly accepts data in the two most mathematically transparent formats ever created:
* **RIFF WAV (Uncompressed PCM):** Created in 1991, this format contains a rigid 44-byte binary header followed by pure, raw voltage samples (Little-Endian).
* **Netpbm PPM/PGM:** Created in the 1980s, this format uses a tiny ASCII text header followed immediately by an uninterleaved array of raw optical bytes.

By writing pure-Rust, zero-dependency parsers for these fundamental physical mappings, DACS guarantees it can ingest light and sound centuries into the future, completely isolated from software rot.
