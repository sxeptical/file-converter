# file-converter

A local file converter for images, audio, documents and video, written in
[Blood](https://github.com/anomalyco/blood). This is the Blood rewrite of the earlier Rust
version, which remains in this repository's history at commit `8a2be17`.

All conversions except video run in-process with no network calls. Video uses the system `ffmpeg`.

Blood is early pre-alpha, so treat this program the same way.

## Build

Needs Blood 0.0.19, macOS on Apple Silicon and the Xcode Command Line Tools. Only this platform
has been tested. The file dialogs use Blood's `ui.desktop`.

```sh
blood pkg fetch
blood test
blood build file_converter.main -o file-convert
```

## Use

```sh
./file-convert                                  # open the window
./file-convert list                             # list supported conversions
./file-convert convert -i photo.png -o photo.jpg -q 85
./file-convert convert -i data.csv -o data.json
./file-convert convert -i video.mp4 -o video.webm --crf 18 -v
./file-convert convert -i mystery.bin -o out.wav -f flac -t wav
```

| Flag | Description |
|------|-------------|
| `-i, --input <PATH>` | Input file |
| `-o, --output <PATH>` | Output file |
| `-f, --from <FMT>` | Input format (otherwise from the extension, then the file header) |
| `-t, --to <FMT>` | Output format (otherwise from the extension) |
| `-q, --quality <0-100>` | JPEG quality (default 90) |
| `--crf <VALUE>` | Video CRF (default 23) |
| `-v, --verbose` | Progress messages on stderr |

## Conversions

| Kind | Conversions |
|------|-------------|
| Image | PNG, JPEG, WEBP, BMP, GIF, TIFF: every format to every other |
| Audio | MP3, FLAC, OGG (Vorbis or FLAC), AIFF → WAV |
| Document | Markdown → HTML, PDF; HTML → PDF, text; text → HTML, PDF; CSV → JSON, TSV; JSON → CSV |
| Video | MP4, MKV, WebM, MOV, AVI: every format to every other (needs `ffmpeg`) |

Converting a format to itself is refused, including WAV → WAV, as in the original.

## Limits

- Input files are limited to 256 MiB (not checked for video, which `ffmpeg` reads itself).
- Images are limited to 67,108,864 pixels, and 16-bit samples are reduced to 8 bits.
- PDF output is text only: A4, Times-Roman, WinAnsi characters. Other characters (for example Chinese or Greek) print as `?`.
- TIFF input: no BigTIFF, no planar layout, no JPEG or fax compression.
- MP3: MPEG-2.5 at 8 kHz and free-format streams are refused.
- OGG: Opus, Speex and chained Ogg FLAC are refused.
- A damaged or truncated FLAC file is refused; the Rust version wrote what it could decode.
- Decoding long audio needs a lot of memory, up to a few GB at the sample limit.
- Regular output files are written atomically via a temporary file in the same directory so a failed write does not leave a partial file.

## Layout

| Files | Contents |
|-------|----------|
| `main.blood`, `cli.blood` | Entry point and command line |
| `format.blood`, `detect.blood`, `convert.blood`, `common.blood` | Formats, detection, dispatch, limits |
| `image_conv.blood`, `tiff*.blood`, `quantize.blood`, `gif_write.blood` | Images |
| `audio_conv.blood`, `wav*.blood`, `aiff_decode.blood`, `flac_input*.blood` | Audio |
| `mp3*.blood` | MP3 (MPEG audio Layers I to III) decoder |
| `ogg_demux.blood`, `vorbis*.blood` | Ogg and Vorbis decoder |
| `doc_*.blood` | Documents and the PDF writer |
| `video_conv.blood` | Video through `ffmpeg` |
| `gui.blood` | Window |

## Credits and license

The design and behavior come from the Rust version of this project (commit `8a2be17`). Its README
said MIT, but there is no `LICENSE` file, so none has been added.

`flac_input_pkg_*.blood` and the entity table in `doc_entities.blood` come from Blood's
`pkg/flac` and `pkg/md` under the MIT license; see `THIRD-PARTY-NOTICES.md`.

The MP3, Vorbis, WAV and AIFF code was written from format specifications, with the original
program and `ffmpeg` used only to compare output. The people and tools writing those files were
instructed not to read third-party decoder source and reported that they did not. Earlier
versions that drew on such source were discarded before this rewrite was committed.
