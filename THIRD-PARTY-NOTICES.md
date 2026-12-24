# Third-party notices

This file covers the third-party code, data and fonts in the `file-convert` macOS binary and in the
source files of this project. The program is written in Blood, which is MIT licensed. Blood's own
`THIRD-PARTY-NOTICES.md` lists all of its third-party works. Only the entries below apply to what
this program links or copies.

## Scope

- **Blood 0.0.19 runtime and standard library:** MIT, Copyright (c) 2026 Anomaly. Their own
  third-party entries are listed below where the code is linked.
- **Blood packages linked by `package.blood` and `package.lock`:** `image`, `md`, `ansi`, `ui`,
  `ui.authority`, `ui.doc`, `ui.handoff`, `ui.render_plan`, `ui.tokens`, `ui.app`, `ui.desktop`
  and `abi`. They are MIT, except where a header or Blood's notices name another author (see
  "Components").
- **Files copied from Blood into this project:** `flac_input_pkg_*.blood` and `doc_entities.blood`.
- **Blood's C and Objective-C sources** that `ui` and `ui.desktop` compile on macOS
  (`pkg/ui/mac/*.m`, `pkg/ui/desktop/mac/desktop_mac.m`, `pkg/ui/desktop/darwin/keychain_darwin.m`
  and their headers) carry no third-party notice.
- **Not covered, because not linked:** Blood packages outside the lock closure, such as
  `pkg/terminal`, `pkg/vt`, `pkg/diff`, `pkg/tls`, `pkg/brotli`, `pkg/tree_sitter`, `pkg/regex`
  and `pkg/syntax`, and the `bench/` and test-only files. Blood's notices list their licenses.
- **Not covered, because not redistributed:** Apple's SDK frameworks (AppKit, Metal, CoreText and
  others) and the system C library. The binary uses them from the operating system.

## Copied into this project

### `flac_input_pkg_*.blood`: FLAC decoder from Blood `pkg/flac`

A copy of the FLAC decoder in `pkg/flac` of Blood (https://github.com/anomalyco/blood, commit
`4997d32c`), used under the MIT License. Changes: the namespace is `file_converter.flac_native`,
one constant is copied from `pkg/flac/encode.blood`, and this project added frame-level
decoding (`FrameAt`, `decode_frame_at`, `from_native_stream`, `md5`) to recover damaged files. The format is specified by RFC 9639,
which is a specification and not code.

- Copyright (c) 2026 Anomaly
- MIT License (text below)

### `doc_entities.blood`: HTML named character references

A copy of the table in `pkg/md/entity.blood` of Blood, used under the MIT License for Blood's
code. The names and code points come from the named character references table of the WHATWG HTML
Living Standard, which is the data's real origin. The license of that table is **not established**
here (see "Open items").

## Components

### Unicode character data: Unicode License V3

Unicode character data and property tables used by `std/unicode.blood`,
`std/url/idna/data.blood` (Unicode 18.0.0), and the UAX #9 bidirectional classes in
`pkg/ui/tokens` where they follow the Unicode data files.

- Copyright © 1991-2026 Unicode, Inc.
- Unicode License V3 (text below)

### Zstandard: BSD License

`std/compress/deflate/encode/dp.blood` (`plan_longest`) and
`std/compress/deflate/encode/dispatch.blood` (`deflate_planned`) re-implement Meta's Zstandard
optimal parser in Blood.

- Copyright (c) Meta Platforms, Inc. and affiliates. All rights reserved.
- BSD License (text below), selected from upstream's dual license.

### libdeflate: MIT License

`std/compress/deflate/encode/mid.blood` (`lazy_probe` and its surrounding logic) re-implements
libdeflate's `deflate_compress.c` in Blood.

- Copyright 2016 Eric Biggers
- Copyright 2024 Google LLC
- MIT License (text below)

### Żmij: MIT License

The shortest round-trip decimal formatting and power-of-ten table layout in `std/text/f32.blood`
and `std/text/f64.blood` follow Victor Zverovich's Żmij.

- Copyright (c) 2025 Victor Zverovich
- MIT License (text below)

### Dragonbox: Apache License 2.0 with LLVM Exceptions

The shorter-interval check for exact powers of two and register conventions in
`std/text/f32.blood` and `std/text/f64.blood` follow Dragonbox. Blood uses it under the Apache
License 2.0 with LLVM Exceptions, not the Boost Software License alternative.

- Copyright 2020-2025 Junekey Jeon
- Apache License 2.0 with LLVM Exceptions (texts below)

### FDLIBM: LicenseRef-FDLIBM

The `erf` and `erfc` coefficients in `std/math/special.blood`, and the `expm1`, `log2` and `log10`
constants carried through musl in `std/math/exp.blood`, derive from Sun Microsystems' FDLIBM.

- Notice text below

### musl: MIT License

`compiler/llvm/runtime/wasm_math.blood` (binary32 and binary64 fma and remainder) is derived from
musl's `fmaf.c` and `fmod.c`. It is listed although the file targets WebAssembly, in case a native
build includes it.

- Copyright © 2005-2020 Rich Felker, et al.
- MIT License (text below)

### image-rs: MIT License

The VP8 loop filters, YUV-to-RGB coefficients and point upsampling in `pkg/image` follow image-rs
0.24.8, which is dual-licensed MIT or Apache-2.0. Blood uses the MIT option.

- Copyright (c) PistonDevelopers and image-rs contributors
- MIT License (text below)

### wayland-protocols: MIT License (Linux builds only)

The generated Wayland stubs in `pkg/ui/linux/third_party/` keep their upstream headers. They are
compiled only for Linux builds of `ui`.

- `xdg-shell`: Copyright © 2008-2013 Kristian Høgsberg; Copyright © 2013 Rafael Antognolli;
  Copyright © 2013 Jasper St. Pierre; Copyright © 2010-2013 Intel Corporation; Copyright © 2015-2017
  Samsung Electronics Co., Ltd; Copyright © 2015-2017 Red Hat Inc.
- `xdg-decoration-unstable-v1`: Copyright © 2018 Simon Ser
- `cursor-shape-v1`: Copyright 2018 The Chromium Authors; Copyright 2023 Simon Ser
- MIT License (text below)

## Open items

- **WHATWG named character references (`doc_entities.blood`):** the license was not confirmed.
  The fetched copy of the page did not include its copyright footer. Confirm before distributing.
- **Image codecs in `pkg/image`:** the package says it follows the behavior of libjpeg-turbo (IJG),
  libpng and Pillow. Its headers name no copied code. If any code was copied from those projects,
  their notices would apply. This was not established.
- **Linux builds:** `ui` links system libraries there (HarfBuzz, FreeType, Fontconfig, Wayland,
  X11, wgpu and Vulkan). They are not covered by this file, which is for the macOS build.
- **Linked set:** it comes from `package.blood`, `package.lock` and import lines, not from a link
  map. Confirm with a link map before a release.

## Fonts used at run time

The converter ships no font files. When a PDF needs characters outside WinAnsi, it embeds a subset
of an installed system font in that PDF. Each font keeps its own license. Only fonts whose OS/2
`fsType` allows embedding and subsetting are used. Fonts with restricted, bitmap-only or
no-subsetting flags are skipped.

## License texts

### MIT License

The MIT License applies to Blood and to each component above marked MIT, with the copyright line of
that component. Blood's copyright line is first; the other lines are in the component entries.

```text
MIT License

Copyright (c) 2026 Anomaly

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### Apache License 2.0

Applies to Dragonbox. The terms are as published at <https://www.apache.org/licenses/LICENSE-2.0>.

```text
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS
```

### LLVM Exceptions to the Apache License 2.0

Applies to Dragonbox, as Blood uses it.

```text
As an exception, if, as a result of your compiling your source code, portions
of this Software are embedded into an Object form of such source code, you
may redistribute such embedded portions in such Object form without complying
with the conditions of Sections 4(a), 4(b) and 4(d) of the License.

In addition, if you combine or link compiled forms of this Software with
software that is licensed under the GPLv2 ("Combined Software") and if a
court of competent jurisdiction determines that the patent provision (Section
3), the indemnity provision (Section 9) or other Section of the License
conflicts with the conditions of the GPLv2, you may retroactively and
prospectively choose to deem waived or otherwise exclude such Section(s) of
the License, but only in their entirety and only with respect to the Combined
Software.
```

### BSD License (Zstandard)

Applies to the Zstandard component.

```text
BSD License

For Zstandard software

Copyright (c) Meta Platforms, Inc. and affiliates. All rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

 * Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

 * Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

 * Neither the name Facebook, nor Meta, nor the names of its contributors may
   be used to endorse or promote products derived from this software without
   specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### FDLIBM notice

Applies to the FDLIBM-derived coefficients.

```text
Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.

Developed at SunPro, a Sun Microsystems, Inc. business.
Permission to use, copy, modify, and distribute this software
is freely granted, provided that this notice is preserved.
```

### Unicode License V3

Applies to the Unicode data described above.

```text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2026 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```
