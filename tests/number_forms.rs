//! Exact input forms preserve plain results, output buffers and input validation.

#[cfg(test)]
mod common;

use ricemath_qinfo::{
    Complex, Error, QubitChannel, density_from_gell_mann_ratio, depolarize_ratio,
    generalized_amplitude_damping_kraus_ratio, haar_state_ratio, haar_unitary_ratio,
    pauli_channel_kraus_ratio, qubit_channel_kraus_ratio, renyi_entropy_ratio,
    shannon_entropy_ratio,
};

fn same_bits(actual: &[Complex<f64>], expected: &[Complex<f64>]) {
    assert_eq!(actual.len(), expected.len());
    for (actual, expected) in actual.iter().zip(expected) {
        assert_eq!(actual.re.to_bits(), expected.re.to_bits());
        assert_eq!(actual.im.to_bits(), expected.im.to_bits());
    }
}

#[test]
fn every_list_has_complete_forms_and_reasons() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !folder.is_dir() {
        println!("number-form lists are absent from the package");
        return;
    }
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "tsv") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{}: {line}", path.display());
            assert!(!cells.contains(&"?"), "{}: {line}", path.display());
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].trim().is_empty(), "{line}");
            }
        }
    }
}

#[test]
fn ratio_channels_match_plain_output_bits() {
    use ricemath_qinfo::channel;
    let mut actual = [Complex::real(7.0); 17];
    let mut expected = actual;
    assert_eq!(
        pauli_channel_kraus_ratio((1, 4), (1, 8), (1, 8), &mut actual).unwrap(),
        channel::pauli_channel_kraus(0.25, 0.125, 0.125, &mut expected).unwrap()
    );
    same_bits(&actual, &expected);
    assert_eq!(
        generalized_amplitude_damping_kraus_ratio((1, 4), (1, 2), &mut actual).unwrap(),
        channel::generalized_amplitude_damping_kraus(0.25, 0.5, &mut expected).unwrap()
    );
    same_bits(&actual, &expected);
    for channel in [
        QubitChannel::BitFlip,
        QubitChannel::AmplitudeDamping,
        QubitChannel::Depolarizing,
    ] {
        assert_eq!(
            qubit_channel_kraus_ratio(channel, (1, 4), &mut actual).unwrap(),
            channel::qubit_channel_kraus(channel, 0.25, &mut expected).unwrap()
        );
        same_bits(&actual, &expected);
    }
    let rho = [
        Complex::one(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
    ];
    depolarize_ratio(2, (1, 4), &rho, &mut actual).unwrap();
    channel::depolarize(2, 0.25, &rho, &mut expected).unwrap();
    same_bits(&actual, &expected);
}

#[test]
fn ratio_real_slices_match_plain_output_bits() {
    use ricemath_qinfo::{bloch, haar};
    let mut actual = [Complex::real(7.0); 10];
    let mut expected = actual;
    density_from_gell_mann_ratio(3, &[(1, 8); 8], &mut actual, &mut [0.0; 8]).unwrap();
    bloch::density_from_gell_mann(3, &[0.125; 8], &mut expected).unwrap();
    same_bits(&actual, &expected);
    haar_state_ratio(2, &[1_i32, 0, 2, 0], &mut actual, &mut [0.0; 4]).unwrap();
    haar::haar_state(2, &[1.0, 0.0, 2.0, 0.0], &mut expected).unwrap();
    same_bits(&actual, &expected);
    haar_unitary_ratio(2, &[1_i64, 0, 0, 0, 0, 0, 1, 0], &mut actual, &mut [0.0; 8]).unwrap();
    haar::haar_unitary(2, &[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0], &mut expected).unwrap();
    same_bits(&actual, &expected);
}

#[test]
fn ratio_entropies_match_plain_bits() {
    let actual = shannon_entropy_ratio(&[(1, 3), (2, 3)], &mut [0.0; 2]).unwrap();
    let expected = ricemath_qinfo::shannon_entropy(&[1.0_f64 / 3.0, 2.0 / 3.0]).unwrap();
    assert_eq!(actual.to_bits(), expected.to_bits());
    let rho = [
        Complex::real(0.5),
        Complex::zero(),
        Complex::zero(),
        Complex::real(0.5),
    ];
    for alpha in [1_i32, 2_i32] {
        let actual = renyi_entropy_ratio(2, alpha, &rho, &mut [Complex::zero(); 4]).unwrap();
        let expected =
            ricemath_qinfo::renyi_entropy(2, f64::from(alpha), &rho, &mut [Complex::zero(); 4])
                .unwrap();
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}

#[test]
fn exact_input_errors_and_plain_domain_errors_are_preserved() {
    assert!(matches!(
        shannon_entropy_ratio(&[(1, 0)], &mut [0.0; 1]),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(shannon_entropy_ratio(&[1_i32], &mut []).is_err());
    assert!(shannon_entropy_ratio(&[-1_i64], &mut [0.0; 1]).is_err());
    assert!(shannon_entropy_ratio(&[9_007_199_254_740_993_i64], &mut [0.0; 1]).is_err());
    assert!(haar_state_ratio(1, &[0_i32, 0], &mut [Complex::zero(); 1], &mut [0.0; 2]).is_err());
    assert!(haar_unitary_ratio(2, &[0_i64; 8], &mut [Complex::zero(); 4], &mut [0.0; 8],).is_err());
    assert!(
        qubit_channel_kraus_ratio(QubitChannel::BitFlip, 2_i32, &mut [Complex::zero(); 8]).is_err()
    );
}
