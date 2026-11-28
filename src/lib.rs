//! Independent transform-audio decoder.
//!
//! This crate is a faithful 1:1 numeric port of a frozen reference decoder for
//! two legacy transform-audio profiles:
//!
//! * `SP`  — a 512-sample/channel transform codec (ATRAC1 family).
//! * `LP2` / `LP4` — 1024-sample/channel transform codecs (ATRAC3 family).
//!
//! Every floating-point operation reproduces the exact precision (`f32`/`f64`)
//! and ordering of the reference so that the decoded PCM is bit-identical.
//! All coefficient tables are shipped as raw little-endian binary assets.

pub mod util;
pub mod tables;
pub mod atrac1;
pub mod atrac3;

/// Errors surfaced by the decoders. Variants mirror the reference contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    FrameLength,
    InvalidTransformMode,
    InvalidHeader,
    UnsupportedProfile,
    Container(String),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecodeError::FrameLength => write!(f, "invalid frame length"),
            DecodeError::InvalidTransformMode => write!(f, "invalid transform mode"),
            DecodeError::InvalidHeader => write!(f, "invalid sound-unit header"),
            DecodeError::UnsupportedProfile => write!(f, "unsupported profile"),
            DecodeError::Container(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for DecodeError {}
