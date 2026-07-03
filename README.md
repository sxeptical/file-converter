# file-converter

A local CLI file converter for images, audio, documents, and video. All conversions (except video) run entirely locally with no network calls.

## Installation

```bash
cargo build --release
# Binary at: target/release/file-convert
```

## Usage

### Convert a file

```bash
file-convert convert -i input.png -o output.jpg
file-convert convert -i input.md -o output.html
file-convert convert -i input.mp4 -o output.mkv --crf 18
```

### Options

| Flag | Description |
|------|-------------|
| `-i, --input <PATH>` | Input file path |
| `-o, --output <PATH>` | Output file path |
| `-f, --from <FMT>` | Override input format (auto-detected from extension) |
| `-t, --to <FMT>` | Override output format (auto-detected from extension) |
| `-q, --quality <0-100>` | Image quality (JPEG) |
| `--crf <VALUE>` | Video CRF value (lower = better quality, default 23) |
| `-v, --verbose` | Verbose output |

### List supported conversions

```bash
file-convert list
```

## Supported Conversions

### Images (all pairs)
PNG, JPEG, WEBP, BMP, GIF, TIFF — any format to any other format.

Quality control is supported for JPEG output via `--quality`.

### Audio (decode to WAV only)
- MP3 → WAV
- FLAC → WAV
- OGG → WAV
- AIFF → WAV
- WAV → WAV

> **Note:** Pure-Rust encoding to MP3/FLAC/OGG is not yet available.
> Use `ffmpeg` for cross-codec audio encoding.

### Documents
- Markdown → HTML
- Markdown → PDF
- HTML → PDF
- HTML → Text
- Text → HTML
- Text → PDF
- CSV → JSON
- CSV → TSV
- JSON → CSV

### Video (requires ffmpeg)
All pairs between: MP4, MKV, WebM, MOV, AVI.

Video conversion shells out to the system `ffmpeg` binary.
Install it with `brew install ffmpeg` (macOS) or `sudo apt install ffmpeg` (Ubuntu).

## Examples

```bash
# Convert PNG to JPEG with quality 85
file-convert convert -i photo.png -o photo.jpg -q 85

# Convert Markdown to HTML
file-convert convert -i readme.md -o readme.html

# Convert CSV to JSON
file-convert convert -i data.csv -o data.json

# Convert MP4 to WebM with high quality
file-convert convert -i video.mp4 -o video.webm --crf 18 -v

# Force format detection
file-convert convert -i mystery.bin -o output.wav -f mp3 -t wav
```

## Building

```bash
cargo build          # debug build
cargo build --release  # optimized build
cargo test           # run unit tests
cargo fmt            # format code
```

## Architecture

```
src/
├── main.rs          Entry point, CLI dispatch
├── cli.rs           Clap CLI definitions
├── format.rs        Format enum, registry, conversion pairs
├── detect.rs        Format detection (extension + magic bytes)
├── convert.rs       Central conversion dispatcher
├── image_conv.rs    Image conversion (via `image` crate)
├── audio_conv.rs    Audio decoding (via `symphonia`), WAV encoding (via `hound`)
├── doc_conv.rs      Document conversion (Markdown, HTML, PDF, CSV, JSON)
└── video_conv.rs    Video conversion (via system ffmpeg)
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| `clap` | CLI argument parsing |
| `anyhow` | Error handling |
| `image` | Image format reading/writing |
| `symphonia` | Audio format decoding (pure Rust) |
| `hound` | WAV audio encoding/decoding |
| `pulldown-cmark` | Markdown parsing |
| `printpdf` | PDF generation |
| `csv` | CSV reading/writing |
| `serde_json` | JSON reading/writing |
| `serde` | Serialization framework |

## Limitations

- **Audio encoding**: Only WAV output is supported. MP3, FLAC, and OGG encoding require external tools.
- **PDF output**: Text-only rendering. No images, complex layouts, or styled content.
- **Video**: Requires ffmpeg installed on the system.
- **Document conversions**: HTML and Markdown rendering is simplified; complex CSS/JS is not supported.

## License

MIT
