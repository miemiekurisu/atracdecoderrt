//! Command-line decoder mirroring the reference CLI's I/O contract.
//!
//! Usage:
//!   atrac <sp|lp2|lp4|auto> <input> <output>
//!        [--format raw|oma] [--wav] [--sp-tail-zero]
//!        [--input-channels 1|2] [--output-channels 1|2]
//!
//! `<output>` may be `-` to stream the decoded bytes to stdout (stdout carries
//! only audio; diagnostics go to stderr), which keeps the tool pipe-friendly.

#![allow(clippy::needless_range_loop, clippy::manual_is_multiple_of)]

use atrac_decoder::atrac1::Atrac1;
use atrac_decoder::atrac3::{ea3, Atrac3};
use std::fs;
use std::io::Write;
use std::process::exit;

struct Args {
    mode: String,
    input: String,
    output: String,
    format: String,
    wav: bool,
    sp_tail_zero: bool,
    in_ch: usize,
    out_ch: usize,
}

fn parse_args() -> Args {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut positional = Vec::new();
    let mut a = Args {
        mode: String::new(),
        input: String::new(),
        output: String::new(),
        format: "raw".into(),
        wav: false,
        sp_tail_zero: false,
        in_ch: 2,
        out_ch: 2,
    };
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--format" => {
                i += 1;
                a.format = argv.get(i).cloned().unwrap_or_default();
            }
            "--wav" => a.wav = true,
            "--sp-tail-zero" => a.sp_tail_zero = true,
            "--input-channels" => {
                i += 1;
                a.in_ch = argv.get(i).and_then(|s| s.parse().ok()).unwrap_or(2);
            }
            "--output-channels" => {
                i += 1;
                a.out_ch = argv.get(i).and_then(|s| s.parse().ok()).unwrap_or(2);
            }
            s => positional.push(s.to_string()),
        }
        i += 1;
    }
    if positional.len() != 3 {
        eprintln!("usage: atrac <sp|lp2|lp4|auto> <input> <output> [--format raw|oma] [--wav] [--sp-tail-zero] [--input-channels N] [--output-channels N]");
        exit(2);
    }
    a.mode = positional[0].clone();
    a.input = positional[1].clone();
    a.output = positional[2].clone();
    a
}

fn wav_header(data_len: usize, channels: u16, rate: u32) -> Vec<u8> {
    let byte_rate = rate * channels as u32 * 2;
    let block_align = channels * 2;
    let mut h = Vec::with_capacity(44);
    h.extend_from_slice(b"RIFF");
    h.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    h.extend_from_slice(b"WAVE");
    h.extend_from_slice(b"fmt ");
    h.extend_from_slice(&16u32.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes()); // PCM
    h.extend_from_slice(&channels.to_le_bytes());
    h.extend_from_slice(&rate.to_le_bytes());
    h.extend_from_slice(&byte_rate.to_le_bytes());
    h.extend_from_slice(&block_align.to_le_bytes());
    h.extend_from_slice(&16u16.to_le_bytes()); // bits/sample
    h.extend_from_slice(b"data");
    h.extend_from_slice(&(data_len as u32).to_le_bytes());
    h
}

/// Detect the container from the file bytes and decode it, returning
/// interleaved PCM16 plus the channel count. Used by the `auto` mode so a
/// single command handles AEA (SP), EA3/OMA (LP2/LP4), and RIFF/WAVE ATRAC3
/// dumps (LP2/LP4, e.g. from MiniDisc).
fn decode_auto(raw: &[u8]) -> Result<(Vec<u8>, usize), String> {
    if raw.starts_with(b"EA3\x01") {
        let info = ea3::parse_ea3_header(raw, raw.len()).map_err(|e| e.to_string())?;
        let mut dec = Atrac3::new(info.lp4);
        let pcm = dec
            .decode_payload(&raw[info.header_bytes..])
            .map_err(|e| e.to_string())?;
        Ok((pcm, 2))
    } else if raw.starts_with(b"RIFF") && raw.len() >= 12 && &raw[8..12] == b"WAVE" {
        let (off, whole, frame) = parse_riff_atrac3(raw)?;
        let mut dec = Atrac3::new(frame == 192);
        let pcm = dec
            .decode_payload(&raw[off..off + whole])
            .map_err(|e| e.to_string())?;
        Ok((pcm, 2))
    } else if raw.len() >= 2048 && raw.starts_with(&[0x00, 0x08, 0x00, 0x00]) {
        // AEA container: 2048-byte header, channel count at offset 264, then
        // fixed 212-byte sound units (interleaved per channel).
        let ch = match raw.get(264) {
            Some(&1) => 1,
            _ => 2,
        };
        let frame = 212 * ch;
        let payload = &raw[2048..];
        let whole = (payload.len() / frame) * frame;
        let mut dec = Atrac1::new(ch, ch);
        let pcm = dec
            .decode(&payload[..whole], true)
            .map_err(|e| e.to_string())?;
        Ok((pcm, ch))
    } else {
        Err("auto: unrecognized container (expected EA3/OMA, RIFF/WAVE ATRAC3, or AEA)".into())
    }
}

/// Locate the ATRAC3 payload inside a RIFF/WAVE (`wFormatTag` 0x0270) file.
/// Returns `(data_offset, usable_byte_len, frame_bytes)`; the length is clamped
/// to whole frames within the actual file (dumped headers often overstate it).
fn parse_riff_atrac3(raw: &[u8]) -> Result<(usize, usize, usize), String> {
    let mut pos = 12usize;
    let mut tag = 0u16;
    let mut frame = 0usize;
    let mut data: Option<(usize, usize)> = None;
    while pos + 8 <= raw.len() {
        let id = &raw[pos..pos + 4];
        let sz =
            u32::from_le_bytes([raw[pos + 4], raw[pos + 5], raw[pos + 6], raw[pos + 7]]) as usize;
        let body = pos + 8;
        if id == b"fmt " && body + 14 <= raw.len() {
            tag = u16::from_le_bytes([raw[body], raw[body + 1]]);
            frame = u16::from_le_bytes([raw[body + 12], raw[body + 13]]) as usize;
            // nBlockAlign
        }
        if id == b"data" {
            data = Some((body, sz));
            break;
        }
        pos = body + sz + (sz & 1);
    }
    if tag != 0x0270 {
        return Err(format!("unsupported WAVE format 0x{tag:04X} (not ATRAC3)"));
    }
    if frame != 192 && frame != 384 {
        return Err(format!("unsupported ATRAC3 block align {frame}"));
    }
    let (off, declared) = data.ok_or("RIFF/WAVE: missing data chunk")?;
    let avail = raw.len().saturating_sub(off);
    let whole = (declared.min(avail) / frame) * frame;
    Ok((off, whole, frame))
}

fn run() -> Result<(), String> {
    let args = parse_args();
    let raw = fs::read(&args.input).map_err(|e| e.to_string())?;

    let mut emit_wav = args.wav;
    let (pcm, out_ch) = match args.mode.as_str() {
        "sp" => {
            let mut dec = Atrac1::new(args.in_ch, args.out_ch);
            let pcm = dec
                .decode(&raw, args.sp_tail_zero)
                .map_err(|e| e.to_string())?;
            (pcm, args.out_ch)
        }
        "lp2" | "lp4" => {
            let (payload, lp4) = if args.format == "oma" {
                let info = ea3::parse_ea3_header(&raw, raw.len()).map_err(|e| e.to_string())?;
                if args.mode == "lp2" && info.lp4 || args.mode == "lp4" && !info.lp4 {
                    return Err("EA3 mode mismatch".into());
                }
                (raw[info.header_bytes..].to_vec(), info.lp4)
            } else {
                (raw, args.mode == "lp4")
            };
            let mut dec = Atrac3::new(lp4);
            let pcm = dec.decode_payload(&payload).map_err(|e| e.to_string())?;
            (pcm, 2)
        }
        // `auto` detects the container from the file itself (AEA -> SP,
        // EA3/OMA -> LP2/LP4) and always emits WAV, so a player can use one
        // command for every supported file.
        "auto" => {
            emit_wav = true;
            decode_auto(&raw)?
        }
        other => return Err(format!("unknown mode: {other}")),
    };

    let mut file_bytes = Vec::new();
    if emit_wav {
        file_bytes.extend_from_slice(&wav_header(pcm.len(), out_ch as u16, 44100));
    }
    file_bytes.extend_from_slice(&pcm);
    if args.output == "-" {
        // Stream raw audio bytes to stdout (binary-safe, no text translation).
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        lock.write_all(&file_bytes).map_err(|e| e.to_string())?;
        lock.flush().map_err(|e| e.to_string())?;
    } else {
        fs::write(&args.output, &file_bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        exit(1);
    }
}
