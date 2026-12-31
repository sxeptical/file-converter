# Bloodtype

Convert images, audio, documents and video on your Mac — in a window or from the command line.

<img src="docs/images/window-empty.png" alt="The Bloodtype window, asking to choose a file to convert" width="560">

Written in [Blood](https://github.com/anomalyco/blood) and fully local: every
conversion except video runs in-process with no network calls, and video uses
the system `ffmpeg`. Blood is early pre-alpha, so treat this program the same
way. The window images in this README are rendered by the app's own UI code,
not screen captures.

## What it converts

| Kind | Conversions |
|------|-------------|
| Image | PNG, JPEG, WEBP, BMP, GIF, TIFF — every format to every other |
| Audio | MP3, FLAC, OGG, AIFF → **WAV only** (WAV is an output format; WAV → WAV is refused) |
| Document | Markdown → HTML, PDF · HTML → PDF, text · Text → HTML, PDF · CSV → JSON, TSV · JSON → CSV (**PDF is output only**) |
| Video | MP4, MKV, WebM, MOV, AVI — every format to every other (needs `ffmpeg`) |

Converting a format to itself is refused.

## Install

Needs macOS 15 or later on Apple Silicon. On macOS 11–14, use v0.2.1 instead.
Download from the [latest release](https://github.com/sxeptical/file-converter/releases/latest).

**App:**

1. Download `Bloodtype-0.4.0-macOS.zip`, unpack it, and drag `Bloodtype.app`
   to Applications. It sits alongside the old File Converter app and does
   not remove it.
2. Open the app once and dismiss the warning.
3. In System Settings → Privacy & Security, click **Open Anyway** (confirm
   with your password or Touch ID) — the downloads are unsigned, so macOS
   blocks the app the first time.

Or, if you trust the download, remove the quarantine mark in Terminal:
`xattr -dr com.apple.quarantine "/Applications/Bloodtype.app"`.

Command line: download `bloodtype-v0.4.0-macos-arm64.tar.gz` and unpack it
with `tar -xzf`.

`ffmpeg` is only needed for video: `brew install ffmpeg`.

To verify a download, put `SHA256SUMS.txt` beside it and run
`shasum -a 256 --ignore-missing -c SHA256SUMS.txt`.

Building from source is covered in [docs/building.md](docs/building.md).

## Using it

Choose a file (or paste a path and press Return), pick a format the window
offers, adjust quality where shown, and press **Convert**. While converting,
images show a spinner (progress isn't measured); most video and audio show a
bar, and **Cancel** stops it. If the output already exists, choose
**Keep both** or **Replace existing file**.

| **1. File chosen** | **2. Converting** | **3. Done** |
|---|---|---|
| <img src="docs/images/window-chosen.png" alt="holiday.png chosen, converting to JPEG at quality 90, saving as holiday.jpg" width="240"> | <img src="docs/images/window-converting.png" alt="Conversion running, with a spinner and a Cancel button" width="240"> | <img src="docs/images/window-done.png" alt="Conversion complete, with Show in Finder and Convert again buttons" width="240"> |
| `holiday.png` → `holiday.jpg` | Spinner / progress bar | **Show in Finder**, **Convert again** |

From the command line:

```sh
bloodtype convert -i photo.png -o photo.jpg -q 85
bloodtype list            # every supported conversion
```

See [docs/command-line.md](docs/command-line.md#usage) for the full flag list.

## Limits

The ones people hit:

- Input files are limited to 256 MiB (video is read by `ffmpeg` itself);
  images to 67,108,864 pixels, with 16-bit samples reduced to 8 bits.
- A damaged or truncated FLAC file converts as far as possible, with a
  warning; the output may be incomplete.
- Cancelling can take about 2 seconds on very large images or Markdown files,
  while the current step finishes.
- Files cannot be dragged onto the window, and the window is always dark.
- PDF output is text only, on A4 and uncompressed; text outside WinAnsi
  depends on installed macOS fonts, and some scripts are not shaped.

Full list: [docs/limits.md](docs/limits.md).

## Blood vs Rust

<img src="docs/images/blood-vs-rust-0.4.0.png" alt="Dot plot of median time ratios, Rust divided by Bloodtype, for 33 workloads in Bloodtype 0.4.0. Rust is faster in 21 workloads and Bloodtype in 12; the ringed PNG to JPEG and PDF points are not like-for-like" width="830">

On an Apple M4 (33 workloads — startup, image, audio and document; video
excluded, as every version just runs `ffmpeg` — median of 12 runs each),
Rust was faster in 21 and Bloodtype 0.4.0 in 12. Bloodtype leads on large
CSV→JSON (1.8×) and text→HTML (1.7×); Rust leads on MP3/OGG→WAV (about 3×),
JPEG→PNG and large Markdown→HTML. Ringed points are not like-for-like:
PNG→JPEG, because the Rust app writes its JPEG output unbuffered, and →PDF,
because Bloodtype 0.4.0 does not compress PDF streams.

## Credits and notices

Bloodtype is the Blood rewrite of the earlier Rust File Converter (in this
repository's history at commit `8a2be17`); it was called File Converter up
to 0.3.0. The FLAC decoder and HTML entity table are copied from Blood's
`pkg/flac` and `pkg/md` under the MIT license — see
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) for the full list. There
is no `LICENSE` file in this repository.
