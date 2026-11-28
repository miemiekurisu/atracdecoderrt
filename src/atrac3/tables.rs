//! ATRAC3 coefficient tables: binary VLC/quant assets plus embedded constants.

use crate::atrac3::consts;
use crate::util::{slice_f32, slice_u32};

static AT3_DESCRIPTORS: &[u8] = include_bytes!("../../tables/at3_descriptors.bin");
static AT3_VLC_VALUES: &[u8] = include_bytes!("../../tables/at3_vlc_values.bin");
static AT3_VLC_LENGTHS: &[u8] = include_bytes!("../../tables/at3_vlc_lengths.bin");
static AT3_QUANT: &[u8] = include_bytes!("../../tables/at3_quant.bin");
static AT3_SCALE: &[u8] = include_bytes!("../../tables/at3_scale.bin");
static AT3_GAIN_LEVELS: &[u8] = include_bytes!("../../tables/at3_gain_levels.bin");
static AT3_GAIN_INTERP: &[u8] = include_bytes!("../../tables/at3_gain_interp.bin");

fn f32_arr<const N: usize>(bits: &[u32; N]) -> [f32; N] {
    let mut out = [0f32; N];
    for i in 0..N {
        out[i] = f32::from_bits(bits[i]);
    }
    out
}

/// All constant tables consumed by the LP2/LP4 decode chain.
pub struct At3Tables {
    pub desc: Vec<[u32; 3]>, // 14 rows
    pub values: Vec<u32>,    // 14 * 1024
    pub lengths: Vec<u32>,   // 14 * 256
    pub quant: Vec<f32>,     // 7 * 257
    pub scale: Vec<f32>,     // 64
    pub gain_levels: [f32; 16],
    pub gain_interp: [f32; 8],
    pub qmf_coeff: [[f32; 4]; 72],
    pub qmf_shuffle: [[f32; 4]; 3],
    pub fft_coeff: [f32; 128],
    pub butterfly: f32,
    pub rot_order: [u32; 128],
    pub rot_coeff: [f32; 512],
    pub js_scale: [[f32; 2]; 16],
    pub js_matrix: [f32; 5],
    pub pcm_upper: f32,
    pub pcm_lower: f32,
    pub pcm_bias: f64,
}

impl At3Tables {
    pub fn load() -> At3Tables {
        let desc: Vec<[u32; 3]> = (0..14)
            .map(|i| {
                [
                    crate::util::rd_u32(AT3_DESCRIPTORS, (i * 5) * 4),
                    crate::util::rd_u32(AT3_DESCRIPTORS, (i * 5 + 1) * 4),
                    crate::util::rd_u32(AT3_DESCRIPTORS, (i * 5 + 2) * 4),
                ]
            })
            .collect();

        let qmf_flat = f32_arr(&consts::QMF_COEFF_BITS);
        let mut qmf_coeff = [[0f32; 4]; 72];
        for r in 0..72 {
            qmf_coeff[r].copy_from_slice(&qmf_flat[r * 4..r * 4 + 4]);
        }
        let shuffle_flat = f32_arr(&consts::QMF_SHUFFLE_BITS);
        let mut qmf_shuffle = [[0f32; 4]; 3];
        for r in 0..3 {
            qmf_shuffle[r].copy_from_slice(&shuffle_flat[r * 4..r * 4 + 4]);
        }
        let js_scale_flat = f32_arr(&consts::JS_SCALE_BITS);
        let mut js_scale = [[0f32; 2]; 16];
        for r in 0..16 {
            js_scale[r].copy_from_slice(&js_scale_flat[r * 2..r * 2 + 2]);
        }

        At3Tables {
            desc,
            values: slice_u32(AT3_VLC_VALUES, 0, 14 * 1024),
            lengths: slice_u32(AT3_VLC_LENGTHS, 0, 14 * 256),
            quant: slice_f32(AT3_QUANT, 0, 7 * 257),
            scale: slice_f32(AT3_SCALE, 0, 64),
            gain_levels: slice_f32(AT3_GAIN_LEVELS, 0, 16).try_into().unwrap(),
            gain_interp: slice_f32(AT3_GAIN_INTERP, 0, 8).try_into().unwrap(),
            qmf_coeff,
            qmf_shuffle,
            fft_coeff: f32_arr(&consts::FFT_COEFF_BITS),
            butterfly: f32::from_bits(consts::BUTTERFLY_COEF_BITS),
            rot_order: consts::ROTATION_ORDER,
            rot_coeff: f32_arr(&consts::ROTATION_COEFF_BITS),
            js_scale,
            js_matrix: f32_arr(&consts::JS_MATRIX_BITS),
            pcm_upper: f32::from_bits(consts::PCM_UPPER_BITS),
            pcm_lower: f32::from_bits(consts::PCM_LOWER_BITS),
            pcm_bias: f32::from_bits(consts::PCM_BIAS_BITS) as f64,
        }
    }
}

/// Group boundaries for the regular spectrum coefficient bands (33 entries).
pub const GROUP_BOUNDARIES: [usize; 33] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, 288, 320,
    352, 384, 416, 448, 480, 512, 576, 640, 704, 768, 896, 1024,
];
