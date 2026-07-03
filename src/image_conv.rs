use std::path::Path;

use anyhow::{Context, Result};
use image::codecs::jpeg::JpegEncoder;

use crate::format::Format;

/// Convert an image from one format to another.
pub fn convert_image(
    input: &Path,
    output: &Path,
    _from: Format,
    to: Format,
    quality: Option<u8>,
    verbose: bool,
) -> Result<()> {
    if verbose {
        eprintln!("Reading image: {}", input.display());
    }

    let img =
        image::open(input).with_context(|| format!("Failed to open image: {}", input.display()))?;

    if verbose {
        eprintln!(
            "Loaded {}x{} image ({} channels)",
            img.width(),
            img.height(),
            img.color().channel_count()
        );
    }

    match to {
        Format::Jpeg => {
            let q = quality.unwrap_or(90).min(100);
            if verbose {
                eprintln!("Encoding JPEG with quality {}", q);
            }
            let file = std::fs::File::create(output)
                .with_context(|| format!("Failed to create output file: {}", output.display()))?;
            let encoder = JpegEncoder::new_with_quality(file, q);
            img.write_with_encoder(encoder)
                .with_context(|| "Failed to encode JPEG")?;
        }
        _ => {
            if verbose {
                eprintln!("Saving as {}", to);
            }
            // img.save() infers format from the file extension
            img.save(output)
                .with_context(|| format!("Failed to save image as {}", to))?;
        }
    }

    if verbose {
        eprintln!("Successfully wrote: {}", output.display());
    }

    Ok(())
}
