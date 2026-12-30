# Bloodtype — convert images, audio, documents and video

All conversions run locally on this Mac, written in
[Blood](https://github.com/anomalyco/blood). Bloodtype was called File Converter up to 0.3.0.
This is the Blood rewrite of the earlier Rust version, which remains in this repository's
history at commit `8a2be17`.

All conversions except video run in-process with no network calls. Video uses the system `ffmpeg`.

Blood is early pre-alpha, so treat this program the same way.

## Install (Apple Silicon, macOS 15 or later)

Earlier releases ran on macOS 11 and later; this one needs macOS 15. On macOS 11 to 14, stay on
v0.2.1.

**App.** Download `Bloodtype-0.4.0-macOS.zip`, unzip it and drag `Bloodtype.app` to
Applications. Bloodtype is a new app alongside File Converter: it does not replace or remove
the old one — delete the old app yourself when you no longer need it.

**Command line.** Download `bloodtype-v0.4.0-macos-arm64.tar.gz` and unpack it with
`tar -xzf`. The archive also contains `file-convert`, a symlink to `bloodtype`, so existing
scripts keep working.

To check a download, put `SHA256SUMS.txt` beside it and run
`shasum -a 256 --ignore-missing -c SHA256SUMS.txt`.

**Opening an unsigned app.** The downloads are not signed with a Developer ID or notarized, so
macOS blocks them the first time. On macOS 15 and later, Control-click then Open no longer gets
past this. Instead:

1. Open the app once and dismiss the warning.
2. Go to System Settings → Privacy & Security, scroll to Security and click **Open Anyway**.
3. Confirm with **Open Anyway** and your password or Touch ID.

Or, if you trust the download, remove the quarantine mark in Terminal:

```sh
xattr -dr com.apple.quarantine "/Applications/Bloodtype.app"        # the app
xattr -d com.apple.quarantine bloodtype                              # the command-line tool
```

**Video** also needs `ffmpeg` (`brew install ffmpeg`). It is looked for on `PATH`, then in
`/opt/homebrew/bin` and `/usr/local/bin`.

## Build

Needs Blood 0.0.19, macOS on Apple Silicon and the Xcode Command Line Tools. Only this platform
has been tested. The file dialogs use Blood's `ui.desktop`.

The project is pinned to Blood 0.0.19. If your default Blood is newer, the commands below fail on
the `package.lock` pin. Select 0.0.19 for this shell first, installing it if needed, and leave the
lock file as it is:

```sh
blood toolchain install 0.0.19   # only if `blood toolchain list` does not show it
export BLOOD_TOOLCHAIN=0.0.19
blood --version                  # should report 0.0.19
```

Then build:

```sh
blood pkg fetch
blood test
blood build file_converter.main -o bloodtype
```

To make the release downloads (the app and the command-line archive) from that build:

```sh
sh packaging/package.sh /path/to/new/folder
```

## Use

```sh
./bloodtype                                  # open the window
./bloodtype list                             # list supported conversions
./bloodtype convert -i photo.png -o photo.jpg -q 85
./bloodtype convert -i data.csv -o data.json
./bloodtype convert -i video.mp4 -o video.webm --crf 18 -v
./bloodtype convert -i mystery.bin -o out.wav -f flac -t wav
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

Ctrl+C (SIGINT), SIGTERM, SIGHUP (the terminal closing) or SIGQUIT (Ctrl+\) during a conversion
stops it, leaves any existing output file as it was and exits with status 128 plus the signal's
number: 130, 143, 129 or 131.

A second stop signal at least one second after the first forces the command to end at once, with
status 137. It first kills `ffmpeg` and removes this command's own temporary file. Stop signals
within one second of the first are part of the same request, so one event that delivers two of them
(a terminal closing sends SIGHUP twice, for example) does not force the exit.

Output to a pipe, device or other special file has no signal handling: Ctrl+C just kills the command,
as in earlier versions, and may leave a partly written output.

The window itself is dark: Blood's UI package does not follow the macOS appearance setting, so it stays dark in Light Mode.

In the window, **Cancel** (beside the progress) stops the running conversion, and closing the window or pressing Cmd+Q
cancels it too. A progress bar appears where progress can be measured (most video, and audio other
than Ogg); otherwise a spinner. After a successful conversion, **Show in Finder** selects the new
file and **Convert another** starts again. The chosen file is shown by name on its card, and a long
output path is repeated in shortened form under its field so its file name stays visible. If the
output file already exists, Bloodtype asks first: **Keep both** saves under the next free name
(shown on the button, such as `photo 2.jpg`), **Replace existing file** overwrites it, and a
suggested name that is taken is renumbered automatically. A file created while a conversion is
running is never overwritten either — the result is saved beside it under a free name.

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
- Audio is limited to 268,435,456 samples (all channels together). Input files are read into
  memory whole. Decoded samples are written as they are produced, except to a pipe or device.
- A damaged or truncated FLAC file is converted as far as possible and reported with a warning;
  the output is then incomplete or wrong in places. Truncation between frames cannot be detected in a
  FLAC file that declares neither its length nor a checksum. Damage in other audio formats is not reported.
- Cancelling takes effect within about a second, except while the Markdown parser or the image
  decoder or encoder is running, which finish their step first (about 2 seconds for an 8192×8192
  image or a 229 MB Markdown file in testing).
- Files cannot be dragged onto the window: Blood's UI package does not deliver file drops.
- MP3: free-format streams are refused. MPEG-2.5 is an unofficial extension of the MPEG standard.
- OGG: Opus, Speex and chained Ogg FLAC are refused.
- TIFF input: no BigTIFF, no planar layout, no JPEG or fax compression.
- PDF output is text only, on A4. Text within the WinAnsi character set uses Times-Roman. Lines with
  other characters use a subset of an installed macOS font (Arial Unicode, Apple SD Gothic Neo,
  STHeiti or Apple Symbols), so results depend on the fonts present. Characters no font covers print
  as `?` with a warning. Arabic, Hebrew, Indic, Thai, Khmer and
  other scripts are not shaped or reordered. A warning covers the range U+0590 to U+109F, Khmer
  and Arabic presentation forms, but not other scripts or combining accents.
  Han characters are not chosen by language.
- Markdown: a few contrived mixes of `~`, brackets and `<` render differently from the Rust version.
- Output goes to a temporary `.fc-tmp.*` file beside the destination and replaces it only on
  success. A process that is killed can leave that temporary file behind. Replacing a file keeps
  its permission bits and follows a symbolic link, but does not keep hard links, ownership or
  extended attributes. Devices and pipes are written directly.

## Layout

| Files | Contents |
|-------|----------|
| `main.blood`, `cli.blood` | Entry point and command line |
| `format.blood`, `detect.blood`, `convert.blood`, `common.blood` | Formats, detection, dispatch, limits |
| `image_conv.blood`, `tiff*.blood`, `quantize.blood`, `gif_write.blood` | Images |
| `audio_conv.blood`, `wav*.blood`, `aiff_decode.blood`, `flac_input*.blood` | Audio |
| `mp3*.blood` | MP3 (MPEG audio Layers I to III) decoder |
| `ogg_demux.blood`, `vorbis*.blood` | Ogg and Vorbis decoder |
| `doc_*.blood`, `pdf_font.blood` | Documents, the PDF writer and font embedding |
| `video_conv.blood` | Video through `ffmpeg` |
| `gui.blood`, `gui_path.blood` | Window |
| `job.blood` | Cancellation and progress shared by a conversion and its caller |
| `packaging/` | App bundle description and release script |

## Credits and license

The design and behavior come from the Rust version of this project (commit `8a2be17`). Its README
said MIT, but there is no `LICENSE` file, so none has been added.

`flac_input_pkg_*.blood` and the entity table in `doc_entities.blood` come from Blood's
`pkg/flac` and `pkg/md` under the MIT license; see `THIRD-PARTY-NOTICES.md`.

The MP3, Vorbis, WAV and AIFF code was written from format specifications, with the original
program and `ffmpeg` used only to compare output. The 8 kHz MP3 band tables, which the ISO
standards do not define, come from the format document "MPEG Layer3 Bitstream Syntax and
Decoding" (mp3guessenc project). The people and tools writing those files were
instructed not to read third-party decoder source and reported that they did not. Earlier
versions that drew on such source were discarded before this rewrite was committed.

The FLAC decoder is Blood's, extended here to recover damaged files.
