# Building Bloodtype

Needs Blood 0.0.19, macOS on Apple Silicon and the Xcode Command Line
Tools. Only this platform has been tested. The file dialogs use Blood's
`ui.desktop`.

## Select Blood 0.0.19

The project is pinned to Blood 0.0.19. If your default Blood is newer, the
commands below fail on the `package.lock` pin. Select 0.0.19 for this shell
first, installing it if needed, and leave the lock file as it is:

```sh
blood toolchain install 0.0.19   # only if `blood toolchain list` does not show it
export BLOOD_TOOLCHAIN=0.0.19
blood --version                  # should report 0.0.19
```

## Build and test

```sh
blood pkg fetch
blood test
blood build file_converter.main -o bloodtype
```

Run `blood check` and `blood test` after edits (both auto-sync disk).

## Release downloads

To make the release downloads (the app and the command-line archive) from
that build:

```sh
sh packaging/package.sh /path/to/new/folder
```

This writes `Bloodtype-<version>-macOS.zip`,
`bloodtype-v<version>-macos-arm64.tar.gz` and `SHA256SUMS.txt` in the
folder. The command-line archive contains the `bloodtype` binary, a
`file-convert` symlink to it (so existing scripts keep working),
`docs/command-line.md` (the command-line documentation, self-contained)
and `THIRD-PARTY-NOTICES.md`.

The version string lives in `cli.blood` (`VERSION`), `package.blood`,
`packaging/package.sh`, `packaging/Info.plist` and the About text in
`gui.blood`; bump them together for a release.

## Source layout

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
| `docs/` | Command-line, limits and building documentation, and the README images |

`zz_tests.blood`, if present locally, is not part of the released source.

## Provenance notes

The design and behavior come from the Rust version of this project
(commit `8a2be17`, in this repository's history). Bloodtype was called
File Converter up to 0.3.0.

`flac_input_pkg_*.blood` and the entity table in `doc_entities.blood` come
from Blood's `pkg/flac` and `pkg/md` under the MIT license; see
`THIRD-PARTY-NOTICES.md` in the repository root. The FLAC decoder is
Blood's, extended here to recover damaged files.

The MP3, Vorbis, WAV and AIFF code was written from format
specifications, with the original program and `ffmpeg` used only to
compare output. The 8 kHz MP3 band tables, which the ISO standards do
not define, come from the format document "MPEG Layer3 Bitstream Syntax
and Decoding" (mp3guessenc project). The people and tools writing those
files were instructed not to read third-party decoder source and
reported that they did not. Earlier versions that drew on such source
were discarded before this rewrite was committed.
