use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result};

use crate::format::{format_from_extension, Format};

/// Detect format from file extension, then fall back to magic bytes.
pub fn detect_format(path: &Path) -> Result<Format> {
    // Try extension first
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        if let Some(fmt) = format_from_extension(ext) {
            return Ok(fmt);
        }
    }

    // Fall back to magic bytes
    let mut file = std::fs::File::open(path)
        .with_context(|| format!("Failed to open file: {}", path.display()))?;
    let mut header = [0u8; 16];
    file.read_exact(&mut header)
        .with_context(|| format!("Failed to read file header: {}", path.display()))?;

    format_from_magic_bytes(&header)
        .with_context(|| format!("Could not detect format for: {}", path.display()))
}

/// Detect format from magic bytes (file header).
pub fn format_from_magic_bytes(bytes: &[u8]) -> Option<Format> {
    if bytes.len() < 12 {
        return None;
    }

    // PNG: 89 50 4E 47 0D 0A 1A 0A
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some(Format::Png);
    }
    // JPEG: FF D8 FF
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(Format::Jpeg);
    }
    // GIF: "GIF8"
    if bytes.starts_with(b"GIF8") {
        return Some(Format::Gif);
    }
    // BMP: "BM"
    if bytes.starts_with(b"BM") {
        return Some(Format::Bmp);
    }
    // TIFF: "II*\0" (little-endian) or "MM\0*" (big-endian)
    if bytes.starts_with(&[0x49, 0x49, 0x2A, 0x00]) || bytes.starts_with(&[0x4D, 0x4D, 0x00, 0x2A])
    {
        return Some(Format::Tiff);
    }
    // WEBP: "RIFF" + "WEBP" at offset 8
    if bytes[0..4] == *b"RIFF" && bytes[8..12] == *b"WEBP" {
        return Some(Format::WebP);
    }
    // WAV: "RIFF" + "WAVE" at offset 8
    if bytes[0..4] == *b"RIFF" && bytes[8..12] == *b"WAVE" {
        return Some(Format::Wav);
    }
    // MP3: ID3 tag or MPEG frame sync
    if bytes.starts_with(b"ID3")
        || bytes.starts_with(&[0xFF, 0xFB])
        || bytes.starts_with(&[0xFF, 0xF3])
        || bytes.starts_with(&[0xFF, 0xF2])
    {
        return Some(Format::Mp3);
    }
    // FLAC: "fLaC"
    if bytes.starts_with(b"fLaC") {
        return Some(Format::Flac);
    }
    // OGG: "OggS"
    if bytes.starts_with(b"OggS") {
        return Some(Format::Ogg);
    }
    // PDF: "%PDF"
    if bytes.starts_with(b"%PDF") {
        return Some(Format::Pdf);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magic_bytes_png() {
        let header: [u8; 16] = [
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::Png));
    }

    #[test]
    fn test_magic_bytes_jpeg() {
        let header: [u8; 16] = [
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01, 0x00,
            0x00, 0x01,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::Jpeg));
    }

    #[test]
    fn test_magic_bytes_gif() {
        let header: [u8; 16] = [
            0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::Gif));
    }

    #[test]
    fn test_magic_bytes_bmp() {
        let header: [u8; 16] = [
            0x42, 0x4D, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::Bmp));
    }

    #[test]
    fn test_magic_bytes_mp3_id3() {
        let header: [u8; 16] = [
            0x49, 0x44, 0x33, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::Mp3));
    }

    #[test]
    fn test_magic_bytes_flac() {
        let header: [u8; 16] = [
            0x66, 0x4C, 0x61, 0x43, 0x00, 0x00, 0x00, 0x22, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::Flac));
    }

    #[test]
    fn test_magic_bytes_ogg() {
        let header: [u8; 16] = [
            0x4F, 0x67, 0x67, 0x53, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::Ogg));
    }

    #[test]
    fn test_magic_bytes_pdf() {
        let header: [u8; 16] = [
            0x25, 0x50, 0x44, 0x46, 0x2D, 0x31, 0x2E, 0x34, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::Pdf));
    }

    #[test]
    fn test_magic_bytes_wav() {
        let header: [u8; 16] = [
            0x52, 0x49, 0x46, 0x46, 0x00, 0x00, 0x00, 0x00, 0x57, 0x41, 0x56, 0x45, 0x66, 0x6D,
            0x74, 0x20,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::Wav));
    }

    #[test]
    fn test_magic_bytes_webp() {
        let header: [u8; 16] = [
            0x52, 0x49, 0x46, 0x46, 0x00, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(format_from_magic_bytes(&header), Some(Format::WebP));
    }

    #[test]
    fn test_magic_bytes_unknown() {
        let header: [u8; 16] = [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        assert_eq!(format_from_magic_bytes(&header), None);
    }

    #[test]
    fn test_magic_bytes_too_short() {
        let header: [u8; 4] = [0x89, 0x50, 0x4E, 0x47];
        assert_eq!(format_from_magic_bytes(&header), None);
    }
}
