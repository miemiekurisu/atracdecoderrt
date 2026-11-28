//! Little-endian readers for the embedded binary coefficient tables.

#[inline]
pub fn rd_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

#[inline]
pub fn rd_f32(b: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

pub fn slice_u32(b: &[u8], off: usize, n: usize) -> Vec<u32> {
    (0..n).map(|i| rd_u32(b, off + 4 * i)).collect()
}

pub fn slice_f32(b: &[u8], off: usize, n: usize) -> Vec<f32> {
    (0..n).map(|i| rd_f32(b, off + 4 * i)).collect()
}

/// Read `n` little-endian `f32` values and widen each exactly to `f64`.
pub fn slice_f32_as_f64(b: &[u8], off: usize, n: usize) -> Vec<f64> {
    (0..n).map(|i| rd_f32(b, off + 4 * i) as f64).collect()
}
