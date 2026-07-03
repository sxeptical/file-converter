use std::path::Path;

use anyhow::Result;

use crate::audio_conv;
use crate::detect;
use crate::doc_conv;
use crate::format::{Category, Format};
use crate::image_conv;
use crate::video_conv;

/// Options for conversion.
pub struct ConvertOptions {
    pub quality: Option<u8>,
    pub crf: Option<u32>,
    pub verbose: bool,
}

/// Detect format from a file path (extension + magic bytes).
pub fn detect_format(path: &Path) -> Result<Format> {
    detect::detect_format(path)
}

/// Parse a format string into a Format enum.
#[allow(dead_code)]
pub fn parse_format(s: &str) -> Result<Format> {
    match s.to_lowercase().as_str() {
        "png" => Ok(Format::Png),
        "jpg" | "jpeg" => Ok(Format::Jpeg),
        "webp" => Ok(Format::WebP),
        "bmp" => Ok(Format::Bmp),
        "gif" => Ok(Format::Gif),
        "tiff" | "tif" => Ok(Format::Tiff),
        "wav" => Ok(Format::Wav),
        "mp3" => Ok(Format::Mp3),
        "flac" => Ok(Format::Flac),
        "ogg" => Ok(Format::Ogg),
        "aiff" | "aif" => Ok(Format::Aiff),
        "md" | "markdown" => Ok(Format::Markdown),
        "html" | "htm" => Ok(Format::Html),
        "txt" | "text" => Ok(Format::Text),
        "pdf" => Ok(Format::Pdf),
        "csv" => Ok(Format::Csv),
        "json" => Ok(Format::Json),
        "tsv" => Ok(Format::Tsv),
        "mp4" => Ok(Format::Mp4),
        "mkv" => Ok(Format::Mkv),
        "webm" => Ok(Format::Webm),
        "mov" => Ok(Format::Mov),
        "avi" => Ok(Format::Avi),
        _ => Err(anyhow::anyhow!("Unknown format: '{}'", s)),
    }
}

/// Convert a file from one format to another.
pub fn convert(
    input: &Path,
    output: &Path,
    from: Format,
    to: Format,
    options: &ConvertOptions,
) -> Result<()> {
    // Validate same-format conversion
    if from == to {
        anyhow::bail!(
            "Input and output formats are the same ({}). \
             Nothing to convert.",
            from
        );
    }

    // Validate categories match
    let from_cat = from.category();
    let to_cat = to.category();

    if from_cat != to_cat {
        anyhow::bail!(
            "Cannot convert between different categories: {} ({}) → {} ({})",
            from,
            from_cat,
            to,
            to_cat
        );
    }

    match from_cat {
        Category::Image => {
            image_conv::convert_image(input, output, from, to, options.quality, options.verbose)
        }
        Category::Audio => audio_conv::convert_audio(input, output, from, to, options.verbose),
        Category::Document => doc_conv::convert_document(input, output, from, to, options.verbose),
        Category::Video => {
            video_conv::convert_video(input, output, from, to, options.crf, options.verbose)
        }
    }
}
