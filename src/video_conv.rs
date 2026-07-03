use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

use crate::format::Format;

/// Check if ffmpeg is available on the system.
pub fn ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Convert a video file from one format to another using ffmpeg.
///
/// This shells out to the system `ffmpeg` binary. If ffmpeg is not installed,
/// an error is returned with installation instructions.
pub fn convert_video(
    input: &Path,
    output: &Path,
    from: Format,
    to: Format,
    crf: Option<u32>,
    verbose: bool,
) -> Result<()> {
    if !ffmpeg_available() {
        anyhow::bail!(
            "ffmpeg is not installed or not found on PATH.\n\
             Video conversion requires ffmpeg.\n\
             Install it with:\n  \
               macOS:   brew install ffmpeg\n  \
               Ubuntu:  sudo apt install ffmpeg\n  \
               Windows: https://ffmpeg.org/download.html"
        );
    }

    let from_ext = crate::format::format_to_extension(from);
    let to_ext = crate::format::format_to_extension(to);

    if verbose {
        eprintln!(
            "Converting video: {} ({} → {})",
            input.display(),
            from_ext,
            to_ext
        );
    }

    let mut cmd = Command::new("ffmpeg");

    // Overwrite output without asking
    cmd.arg("-y");

    // Input file
    cmd.arg("-i").arg(input);

    // Video codec settings
    let crf_value = crf.unwrap_or(23);

    match to {
        Format::Webm => {
            // WebM uses VP9 + Opus
            cmd.arg("-c:v").arg("libvpx-vp9");
            cmd.arg("-crf").arg(crf_value.to_string());
            cmd.arg("-b:v").arg("0");
            cmd.arg("-c:a").arg("libopus");
        }
        Format::Mp4 => {
            // MP4 uses H.264 + AAC
            cmd.arg("-c:v").arg("libx264");
            cmd.arg("-crf").arg(crf_value.to_string());
            cmd.arg("-preset").arg("medium");
            cmd.arg("-c:a").arg("aac");
            cmd.arg("-b:a").arg("128k");
        }
        Format::Mkv => {
            // MKV: copy streams if possible, else re-encode
            cmd.arg("-c:v").arg("libx264");
            cmd.arg("-crf").arg(crf_value.to_string());
            cmd.arg("-preset").arg("medium");
            cmd.arg("-c:a").arg("aac");
            cmd.arg("-b:a").arg("128k");
        }
        Format::Mov => {
            // MOV uses ProRes or H.264
            cmd.arg("-c:v").arg("libx264");
            cmd.arg("-crf").arg(crf_value.to_string());
            cmd.arg("-preset").arg("medium");
            cmd.arg("-c:a").arg("aac");
            cmd.arg("-b:a").arg("128k");
        }
        Format::Avi => {
            // AVI: use MPEG4 codec
            cmd.arg("-c:v").arg("mpeg4");
            cmd.arg("-q:v").arg("5");
            cmd.arg("-c:a").arg("mp3");
            cmd.arg("-b:a").arg("128k");
        }
        _ => {
            // Default: let ffmpeg decide
        }
    }

    // Output file
    cmd.arg(output);

    if verbose {
        eprintln!("Running: ffmpeg {}", format_ffmpeg_args(&cmd));
    }

    let output_result = cmd
        .output()
        .with_context(|| "Failed to execute ffmpeg. Is it installed?")?;

    if !output_result.status.success() {
        let stderr = String::from_utf8_lossy(&output_result.stderr);
        // Extract the last few lines of error output for clarity
        let error_lines: Vec<&str> = stderr.lines().rev().take(5).collect();
        let error_msg = error_lines.join("\n");
        anyhow::bail!(
            "ffmpeg failed with exit code {}:\n{}",
            output_result.status.code().unwrap_or(-1),
            error_msg
        );
    }

    if verbose {
        eprintln!("Successfully converted: {}", output.display());
    }

    Ok(())
}

/// Format ffmpeg command arguments for display.
fn format_ffmpeg_args(cmd: &Command) -> String {
    let args: Vec<&str> = cmd.get_args().filter_map(|a| a.to_str()).collect();
    args.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ffmpeg_availability_check() {
        // This test just checks that the function doesn't panic
        let _available = ffmpeg_available();
    }
}
