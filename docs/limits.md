# Limits

The limits you are most likely to hit are in the README. This is the full
list, as of 0.4.0.

- Input files are limited to 256 MiB (not checked for video, which `ffmpeg`
  reads itself). Document output is limited to 512 MiB.
- Images are limited to 67,108,864 pixels, and 16-bit samples are reduced
  to 8 bits.
- Audio is limited to 268,435,456 samples (all channels together). Input
  files are read into memory whole. Decoded samples are written as they
  are produced, except to a pipe or device.
- Audio output is WAV only. PDF is output only: nothing converts from PDF.
  Converting a format to itself is refused, including WAV → WAV.
- A damaged or truncated FLAC file is converted as far as possible and
  reported with a warning; the output is then incomplete or wrong in
  places. Truncation between frames cannot be detected in a FLAC file that
  declares neither its length nor a checksum. Damage in other audio
  formats is not reported.
- Cancelling takes effect within about a second, except while the Markdown
  parser or the image decoder or encoder is running, which finish their
  step first (about 2 seconds for an 8192×8192 image or a 229 MB Markdown
  file in testing). See [How output is written](command-line.md#how-output-is-written)
  and [Stopping a conversion](command-line.md#stopping-a-conversion) for
  the command-line stop behaviour and exit statuses.
- Files cannot be dragged onto the window: Blood's UI package does not
  deliver file drops. The window itself is dark: Blood's UI package does
  not follow the macOS appearance setting, so it stays dark in Light Mode.
- MP3: free-format streams are refused. MPEG-2.5 is an unofficial extension
  of the MPEG standard.
- OGG: Opus, Speex and chained Ogg FLAC are refused.
- TIFF input: no BigTIFF, no planar layout, no JPEG or fax compression.
- PDF output is text only, on A4, and its content streams are uncompressed
  (only embedded fonts are deflated), so PDFs are larger than a compressing
  writer's. Text within the WinAnsi character set uses Times-Roman. Lines
  with other characters use a subset of an installed macOS font (Arial
  Unicode, Apple SD Gothic Neo, STHeiti or Apple Symbols), so results
  depend on the fonts present. Characters no font covers print as `?` with
  a warning. Arabic, Hebrew, Indic, Thai, Khmer and other scripts are not
  shaped or reordered. A warning covers the range U+0590 to U+109F, Khmer
  and Arabic presentation forms, but not other scripts or combining
  accents. Han characters are not chosen by language.
- Markdown: a few contrived mixes of `~`, brackets and `<` render
  differently from the Rust version.
- In the window, a progress bar appears where progress can be measured
  (most video, and audio other than Ogg); otherwise a spinner. The chosen
  file is shown by name on its card, and a long output path is repeated in
  shortened form under its field so its file name stays visible.
