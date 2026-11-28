//! Embedded coefficient tables and their parsers.
//!
//! The `*.bin` assets are raw little-endian dumps of the reference runtime's
//! read-only coefficient regions. They contain only numeric constants.

use crate::util::{rd_u32, slice_f32, slice_u32};

// ---- SP (ATRAC1) raw assets -------------------------------------------------
static AT1_SPECTRUM: &[u8] = include_bytes!("../tables/at1_spectrum.bin");
static AT1_IMDCT: &[u8] = include_bytes!("../tables/at1_imdct.bin");
static AT1_QMF: &[u8] = include_bytes!("../tables/at1_qmf.bin");

/// Per-size inverse-transform coefficients (A/B rotation, bit-reversal, window).
pub struct ImdctTab {
    pub a: Vec<f64>,
    pub b: Vec<f64>,
    pub r: Vec<u32>,
    pub w: Vec<f64>,
}

/// All constant tables consumed by the SP decode chain.
pub struct At1Tables {
    pub sizes: [u32; 52],
    pub width: [u32; 16],
    pub counts: [u32; 8],
    pub scale: [f64; 64],
    pub bounds: [u32; 4],
    pub reorder: Vec<u32>, // 512 * 4, row-major
    pub band_n: [usize; 3],
    pub band_flag: [u32; 3],
    pub imdct32: ImdctTab,
    pub imdct128: ImdctTab,
    pub imdct256: ImdctTab,
    pub qmf0: [f32; 24],
    pub qmf1: [f32; 24],
}

// The spectrum table addresses are relative to this base in the source runtime.
const SPEC_BASE: usize = 0x9bb0;
fn spec_off(addr: usize) -> usize {
    addr - SPEC_BASE
}

// The inverse-transform table uses two disjoint regions in the source runtime.
fn imdct_off(addr: usize) -> usize {
    if addr < 0xbfb8 {
        addr - 0x9c80
    } else {
        addr - 0xbfb8 + 0x30
    }
}
fn imdct_f(addr: usize, n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| crate::util::rd_f32(AT1_IMDCT, imdct_off(addr) + 4 * i) as f64)
        .collect()
}
fn imdct_u(addr: usize, n: usize) -> Vec<u32> {
    slice_u32(AT1_IMDCT, imdct_off(addr), n)
}

fn imdct_tab(r: usize, b: usize, a: usize, w: usize, n: usize) -> ImdctTab {
    ImdctTab {
        a: imdct_f(a, n),
        b: imdct_f(b, n),
        r: imdct_u(r, n),
        w: imdct_f(w, 2 * n),
    }
}

impl At1Tables {
    pub fn load() -> At1Tables {
        let sizes: [u32; 52] = slice_u32(AT1_SPECTRUM, spec_off(0x9bb0), 52)
            .try_into()
            .unwrap();
        let width: [u32; 16] = slice_u32(AT1_SPECTRUM, spec_off(0x9c98), 16)
            .try_into()
            .unwrap();
        let counts: [u32; 8] = slice_u32(AT1_SPECTRUM, spec_off(0x9cd8), 8)
            .try_into()
            .unwrap();
        let scale_f: Vec<f64> = slice_f32(AT1_SPECTRUM, spec_off(0x9d28), 64)
            .iter()
            .map(|&x| x as f64)
            .collect();
        let scale: [f64; 64] = scale_f.try_into().unwrap();
        let bounds: [u32; 4] = slice_u32(AT1_SPECTRUM, spec_off(0x9e28), 4)
            .try_into()
            .unwrap();
        let reorder = slice_u32(AT1_SPECTRUM, spec_off(0x9e38), 512 * 4);

        let band_n: [usize; 3] = {
            let v = imdct_u(0x9c80, 3);
            [v[0] as usize, v[1] as usize, v[2] as usize]
        };
        let band_flag: [u32; 3] = imdct_u(0xccb8, 3).try_into().unwrap();

        let imdct32 = imdct_tab(0xdec8, 0xdf48, 0xdfc8, 0xbfb8, 32);
        let imdct128 = imdct_tab(0xd8c8, 0xdac8, 0xdcc8, 0xc0b8, 128);
        let imdct256 = imdct_tab(0xccc8, 0xd0c8, 0xd4c8, 0xc4b8, 256);

        // 49 f32: first 24 and next 24 are the two QMF coefficient banks; the
        // 49th word must be zero (a trailing sentinel in the source asset).
        assert_eq!(AT1_QMF.len(), 49 * 4, "unexpected QMF table size");
        assert_eq!(rd_u32(AT1_QMF, 48 * 4), 0, "unexpected QMF table sentinel");
        let qmf0: [f32; 24] = slice_f32(AT1_QMF, 0, 24).try_into().unwrap();
        let qmf1: [f32; 24] = slice_f32(AT1_QMF, 24 * 4, 24).try_into().unwrap();

        At1Tables {
            sizes,
            width,
            counts,
            scale,
            bounds,
            reorder,
            band_n,
            band_flag,
            imdct32,
            imdct128,
            imdct256,
            qmf0,
            qmf1,
        }
    }

    pub fn imdct(&self, n: usize) -> &ImdctTab {
        match n {
            32 => &self.imdct32,
            128 => &self.imdct128,
            256 => &self.imdct256,
            _ => panic!("unsupported transform size {n}"),
        }
    }
}
