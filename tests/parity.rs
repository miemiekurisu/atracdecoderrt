//! Ground-truth regression: decode the bundled native vectors and require
//! byte-identical PCM. These `.ref.pcm` files are the reference decoder's own
//! output, so passing proves exact numeric parity.

use atrac_decoder::atrac1::Atrac1;
use atrac_decoder::atrac3::{ea3, Atrac3};

fn decode_oma(oma: &[u8]) -> Vec<u8> {
    let info = ea3::parse_ea3_header(oma, oma.len()).expect("valid EA3 header");
    let mut dec = Atrac3::new(info.lp4);
    dec.decode_payload(&oma[info.header_bytes..])
        .expect("decode succeeds")
}

#[test]
fn sp_matches_reference_pcm() {
    let mut dec = Atrac1::new(2, 2);
    let pcm = dec
        .decode(include_bytes!("vectors/sp_sine.raw"), true)
        .expect("decode succeeds");
    assert_eq!(
        pcm.as_slice(),
        &include_bytes!("vectors/sp_sine.ref.pcm")[..]
    );
}

#[test]
fn lp2_matches_reference_pcm() {
    let pcm = decode_oma(include_bytes!("vectors/lp2_control.oma"));
    assert_eq!(
        pcm.as_slice(),
        &include_bytes!("vectors/lp2_control.ref.pcm")[..]
    );
}

#[test]
fn lp4_matches_reference_pcm() {
    let pcm = decode_oma(include_bytes!("vectors/lp4_control.oma"));
    assert_eq!(
        pcm.as_slice(),
        &include_bytes!("vectors/lp4_control.ref.pcm")[..]
    );
}
