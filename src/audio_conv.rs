use std::path::Path;

use anyhow::{Context, Result};
use hound::{SampleFormat, WavSpec, WavWriter};
use symphonia::core::audio::{SampleBuffer, SignalSpec};
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::format::Format;

/// Convert an audio file from one format to another.
///
/// Currently supports: any symphonia-decodable format → WAV.
/// Cross-codec encoding (e.g., FLAC→MP3) is not supported in pure Rust.
pub fn convert_audio(
    input: &Path,
    output: &Path,
    _from: Format,
    to: Format,
    verbose: bool,
) -> Result<()> {
    // Only WAV output is supported (pure-Rust limitation)
    if to != Format::Wav {
        anyhow::bail!(
            "Audio encoding to {} is not supported in pure Rust. \
             Only WAV output is currently supported. \
             Use ffmpeg for other audio encoding.",
            to
        );
    }

    if verbose {
        eprintln!("Decoding audio: {}", input.display());
    }

    let (samples, spec) = decode_audio(input, verbose)?;

    if verbose {
        eprintln!(
            "Decoded {} samples, {} Hz, {} channels",
            samples.len(),
            spec.rate,
            spec.channels.count()
        );
    }

    write_wav(output, &samples, &spec, verbose)?;

    if verbose {
        eprintln!("Successfully wrote: {}", output.display());
    }

    Ok(())
}

/// Decode audio to f32 samples using symphonia.
fn decode_audio(input: &Path, verbose: bool) -> Result<(Vec<f32>, SignalSpec)> {
    let mut hint = Hint::new();
    // Try to hint the format from the file extension
    if let Some(ext) = input.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let file = std::fs::File::open(input)
        .with_context(|| format!("Failed to open audio file: {}", input.display()))?;
    let media_source = MediaSourceStream::new(Box::new(file), Default::default());

    let format_opts = FormatOptions::default();
    let metadata_opts = MetadataOptions::default();

    let probed = symphonia::default::get_probe()
        .format(&hint, media_source, &format_opts, &metadata_opts)
        .with_context(|| format!("Failed to probe audio format: {}", input.display()))?;

    let mut format_reader = probed.format;

    let track = format_reader
        .default_track()
        .ok_or_else(|| anyhow::anyhow!("No audio tracks found in: {}", input.display()))?;

    let codec_params = track.codec_params.clone();

    if verbose {
        if let Some(sr) = codec_params.sample_rate {
            eprintln!("Sample rate: {} Hz", sr);
        }
        if let Some(ref ch) = codec_params.channels {
            eprintln!("Channels: {}", ch.count());
        }
    }

    let decoder_opts = DecoderOptions::default();
    let mut decoder = symphonia::default::get_codecs()
        .make(&codec_params, &decoder_opts)
        .with_context(|| "Failed to create audio decoder")?;

    let sample_rate = codec_params.sample_rate.unwrap_or(44100);
    let channels = codec_params.channels.unwrap_or(
        symphonia::core::audio::Channels::FRONT_LEFT
            | symphonia::core::audio::Channels::FRONT_RIGHT,
    );

    let spec = SignalSpec::new(sample_rate, channels);

    let mut all_samples: Vec<f32> = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format_reader.next_packet() {
            Ok(packet) => packet,
            Err(symphonia::core::errors::Error::IoError(ref e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break
            }
            Err(e) => {
                if verbose {
                    eprintln!("Decode error (skipping): {}", e);
                }
                continue;
            }
        };

        match decoder.decode(&packet) {
            Ok(audio_buf) => {
                if sample_buf.is_none() {
                    let sb = SampleBuffer::<f32>::new(
                        audio_buf.capacity() as u64,
                        audio_buf.spec().clone(),
                    );
                    sample_buf = Some(sb);
                }

                if let Some(ref mut sb) = sample_buf {
                    sb.copy_interleaved_ref(audio_buf);
                    all_samples.extend_from_slice(sb.samples());
                }
            }
            Err(symphonia::core::errors::Error::DecodeError(e)) => {
                if verbose {
                    eprintln!("Decode error (skipping packet): {}", e);
                }
                continue;
            }
            Err(e) => {
                if verbose {
                    eprintln!("Decode error: {}", e);
                }
                continue;
            }
        }
    }

    if all_samples.is_empty() {
        anyhow::bail!("No audio samples decoded from: {}", input.display());
    }

    Ok((all_samples, spec))
}

/// Write f32 samples to a WAV file.
fn write_wav(output: &Path, samples: &[f32], spec: &SignalSpec, verbose: bool) -> Result<()> {
    let wav_spec = WavSpec {
        channels: spec.channels.count() as u16,
        sample_rate: spec.rate,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let mut writer = WavWriter::create(output, wav_spec)
        .with_context(|| format!("Failed to create WAV file: {}", output.display()))?;

    for &sample in samples {
        // Convert f32 [-1.0, 1.0] to i16
        let clamped = sample.max(-1.0).min(1.0);
        let i16_sample = (clamped * i16::MAX as f32) as i16;
        writer
            .write_sample(i16_sample)
            .with_context(|| "Failed to write audio sample")?;
    }

    writer
        .finalize()
        .with_context(|| "Failed to finalize WAV file")?;

    if verbose {
        eprintln!("WAV file written: {}", output.display());
    }

    Ok(())
}
