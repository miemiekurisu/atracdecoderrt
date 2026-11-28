# atrac_decoder (Rust)

**English** | [中文](README.zh-CN.md)

A self-contained Rust decoder for three legacy transform-audio profiles:

| Profile | Family  | Frame bytes | Notes |
|---------|---------|-------------|-------|
| `SP`    | ATRAC1  | 212 / ch    | 512 samples/ch, two-stage synthesis QMF |
| `LP2`   | ATRAC3  | 384         | 1024 samples/ch, ~132 kbps |
| `LP4`   | ATRAC3  | 192         | 1024 samples/ch, ~66 kbps, joint stereo |

This is a **1:1 numeric port** of a frozen reference decoder. Every
floating-point operation reproduces the exact precision (`f32`/`f64`) and
ordering of the reference. Coefficient tables are produced three ways, each
verified bit-identical to the reference: closed-form generators where a simple
formula exists (`src/gen.rs` — e.g. `scale[i] = 2^((i-15)/3)`, gain ramps, and
the VLC lookup tables rebuilt from a compact codebook), exact IEEE-754
bit-pattern constants for the DSP kernels (`src/atrac3/consts.rs`), and compact
in-source numeric arrays for the genuinely-extracted twiddle/permutation data
(`src/atrac1/data.rs`, `src/atrac3/data.rs`). No binary assets, no third-party
dependencies. The decoded PCM is **bit-identical** to the reference on valid
streams.

## Build

```
cargo build --release
```

## Usage

```
atrac <sp|lp2|lp4|auto> <input> <output> \
      [--format raw|oma] [--wav] [--sp-tail-zero] \
      [--input-channels 1|2] [--output-channels 1|2]
```

* `SP` reads raw interleaved frames (strip any `.aea` container header first).
  `--sp-tail-zero` flushes the final frame with one trailing zero sound unit.
* `LP2`/`LP4` read raw frames, or a 96-byte EA3/OMA container with `--format oma`.
* `auto` detects the container from the file itself — `.aea` (AEA → SP),
  `EA3`/`.oma` (→ LP2/LP4), or a RIFF/WAVE ATRAC3 stream (`wFormatTag` 0x0270,
  e.g. MiniDisc LP2/LP4 dumps saved as `.wav`) — stripping the header
  automatically, and **always emits WAV**. One command for every file.
* Output is raw little-endian PCM16, or a 44.1 kHz WAV with `--wav`.
* `<output>` may be `-` to stream the decoded bytes to **stdout** (stdout carries
  only audio; errors go to stderr). On Windows, pipe/redirect with **cmd**
  (`>` / `|` are binary-safe) — PowerShell's `>`/`Out-File` corrupt binary data.

```
atrac sp   stream.raw  out.wav  --wav --sp-tail-zero
atrac lp2  clip.oma    out.wav  --wav --format oma
atrac lp4  clip.oma    out.wav  --wav --format oma
atrac auto song.aea    out.wav            REM container auto-detected, WAV out
atrac auto song.oma    -                  REM WAV streamed to stdout (cmd)
```

### foobar2000 (Command-Line Decoder component)

Decode command: `<path>\atrac.exe auto %s -`  (output format `wav`). `auto`
detects the container and writes WAV to stdout, exactly what the component
expects. Set the file-type mask to the extensions you want routed, e.g.
`*.aea;*.oma`.

MiniDisc ATRAC3 dumps arrive as `.wav` (they are ATRAC3 inside a RIFF/WAVE
container, not PCM). Do **not** add `*.wav` to the mask — that would route every
normal PCM WAV through this decoder too. Instead rename those files to a
dedicated extension such as `.at3` and mask `*.at3`; `auto` identifies ATRAC3 by
content, so the extension is only a routing hint.

## Verification

`cargo test` decodes the bundled native ground-truth vectors
(`tests/vectors/*.oma`) and asserts the output equals the reference decoder's
own PCM (`*.ref.pcm`) byte-for-byte. The decoder has additionally been checked
byte-identical against the reference across a corpus of real-music SP/LP2/LP4
streams, and the `SP` path matches an independent reference decoder bit-exactly.

## Layout

```
src/
  gen.rs    closed-form table generators (verified bit-exact)
  atrac1/   SP: spectrum dequant, inverse transform, synthesis QMF, PCM, data
  atrac3/   LP2/LP4: container, entropy, FFT, post-rotate, gain,
            joint stereo, synthesis QMF, PCM, DSP controller, data
```

## License

Copyright (c) 2026 Kurisu Chan.

Licensed under the GNU General Public License v3.0 or later
([GPL-3.0-or-later](LICENSE)).
