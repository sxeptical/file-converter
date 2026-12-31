# Bloodtype command line

Bloodtype converts images, audio, documents and video locally on your Mac.
Everything except video runs in-process; video conversion uses the system
`ffmpeg` on `PATH`, then `/opt/homebrew/bin/ffmpeg`, then
`/usr/local/bin/ffmpeg` (`brew install ffmpeg`).

Run without arguments it opens the window. The window is always dark (it does
not follow the macOS appearance setting) and files cannot be dragged onto it.

To check a download, put `SHA256SUMS.txt` beside it and run:

```sh
shasum -a 256 --ignore-missing -c SHA256SUMS.txt
```

If macOS blocks the command-line binary, remove its quarantine mark:

```sh
xattr -d com.apple.quarantine bloodtype
```

The command-line download (`bloodtype-v0.4.0-macos-arm64.tar.gz`) includes a
`file-convert` symlink alongside `bloodtype`, so existing scripts that call
`file-convert` keep working.

## Usage

```sh
bloodtype                      # open the window
bloodtype convert -i photo.png -o photo.jpg -q 85
bloodtype convert -i data.csv -o data.json
bloodtype convert -i video.mp4 -o video.webm --crf 18 -v
bloodtype convert -i mystery.bin -o out.wav -f flac -t wav
bloodtype list                 # list supported conversions
bloodtype --help
```

| Flag | Description |
|------|-------------|
| `-i, --input <PATH>` | Input file (required) |
| `-o, --output <PATH>` | Output file (required) |
| `-f, --from <FMT>` | Input format (otherwise from the extension, then the file header) |
| `-t, --to <FMT>` | Output format (otherwise from the extension) |
| `-q, --quality <0-100>` | JPEG quality (default 90) |
| `--crf <VALUE>` | Video CRF (default 23) |
| `-v, --verbose` | Progress messages on stderr |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

Exit status is 0 on success, 2 for a usage mistake and 1 for a failed
conversion. Stopping a conversion with a signal is described below.

## Supported conversions

| Kind | Conversions |
|------|-------------|
| Image | PNG, JPEG, WEBP, BMP, GIF, TIFF: every format to every other |
| Audio | MP3, FLAC, OGG (Vorbis or FLAC), AIFF → WAV |
| Document | Markdown → HTML, PDF; HTML → PDF, text; text → HTML, PDF; CSV → JSON, TSV; JSON → CSV |
| Video | MP4, MKV, WebM, MOV, AVI: every format to every other (needs `ffmpeg`) |

Audio output is always WAV, and PDF is output only: there are no conversions
from PDF. Converting a format to itself is refused, including WAV → WAV.

## Stopping a conversion

Ctrl+C (SIGINT), SIGTERM, SIGHUP (the terminal closing) or SIGQUIT (Ctrl+\)
during a conversion stops it, leaves any existing output file as it was and
exits with status 128 plus the signal's number: 130, 143, 129 or 131.

A second stop signal at least one second after the first forces the command
to end at once, with status 137. It first kills `ffmpeg` and removes this
command's own temporary file. Stop signals within one second of the first
are part of the same request, so one event that delivers two of them (a
terminal closing sends SIGHUP twice, for example) does not force the exit.

Output to a pipe, device or other special file has no signal handling:
Ctrl+C just kills the command, as in earlier versions, and may leave a
partly written output.

In the window, **Cancel** (beside the progress) stops the running conversion,
and closing the window or pressing Cmd+Q cancels it too.

## How output is written

Output goes to a temporary `.fc-tmp.<pid>.<n>~<name>` file beside the
destination and replaces it only on success. A process that is killed can
leave that temporary file behind. Replacing a file keeps its permission bits
and follows a symbolic link, but does not keep hard links, ownership or
extended attributes. Devices and pipes are written directly, and a read-only
existing output is refused.

On the command line an existing output is replaced. In the window,
Bloodtype asks first when the output already exists: **Keep both** saves
under the next free name (shown on the button, such as `photo 2.jpg`) and
**Replace existing file** overwrites it. A file created while a conversion
is running is never overwritten either — the result is saved beside it
under a free name.

## Limits in brief

Input files are limited to 256 MiB (video is read by `ffmpeg` itself),
images to 67,108,864 pixels and decoded audio to 268,435,456 samples.
Cancelling can take about a second to take effect, and longer while the
Markdown parser or an image decoder/encoder finishes its step. PDF output
is text only, on A4, and uncompressed. Full details are in the project
documentation.

## Credits

Bloodtype is written in Blood (https://github.com/anomalyco/blood), the Blood
rewrite of the earlier Rust File Converter. The included third-party
components and their licences are listed in the `THIRD-PARTY-NOTICES.md`
file that comes with this archive. There is no `LICENSE` file for
Bloodtype itself in this distribution.
