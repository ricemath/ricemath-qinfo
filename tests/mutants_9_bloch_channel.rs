//! Boundary checks for bloch, channel and represent. See docs/mutants/9-bloch-channel.md.
use ricemath_qinfo::Complex;
use ricemath_qinfo::bloch::density_from_gell_mann;
use ricemath_qinfo::channel::process_fidelity;

#[test]
fn identity_channel_has_unit_process_fidelity() {
    let id = [
        Complex::real(1.0_f64),
        Complex::zero(),
        Complex::zero(),
        Complex::real(1.0),
    ];
    let f = process_fidelity(2, &id, &id).unwrap();
    assert_eq!(f.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn gell_mann_zero_vector_gives_maximally_mixed_state_over_dirty_buffer() {
    let mut out = [Complex::real(7.0_f64); 9];
    density_from_gell_mann(3, &[0.0_f64; 8], &mut out).unwrap();
    for (i, z) in out.iter().enumerate() {
        let want: f64 = if i % 4 == 0 { 1.0 / 3.0 } else { 0.0 };
        assert_eq!(z.re.to_bits(), want.to_bits());
        assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
    }
}
