//! Tests that kill mutants of src/entropy.rs, src/represent.rs and src/eigen.rs (workspace sizes at their exact limit, zero matrices, equal eigenvalues, cutoff boundary).

use ricemath_qinfo::entropy::{conditional_entropy, mutual_information};
use ricemath_qinfo::represent::{
    complementary_channel, ptm_from_kraus, stinespring_from_kraus, superoperator_from_choi,
};
use ricemath_qinfo::{
    Complex, hermitian_eigen, kraus_from_choi, psd_sqrt, relative_entropy, renyi_entropy,
    von_neumann_entropy,
};

type C = Complex<f64>;

fn z() -> C {
    Complex::zero()
}

fn re(x: f64) -> C {
    Complex::new(x, 0.0)
}

/// Identity matrix of dimension `d`, row-major.
fn identity(d: usize) -> Vec<C> {
    let mut a = vec![z(); d * d];
    for i in 0..d {
        a[i * d + i] = Complex::one();
    }
    a
}

/// Diagonal matrix of the given entries, row-major.
fn diag(values: &[f64]) -> Vec<C> {
    let d = values.len();
    let mut a = vec![z(); d * d];
    for (i, &v) in values.iter().enumerate() {
        a[i * d + i] = re(v);
    }
    a
}

#[test]
fn eigen_workspace_limits() {
    // hermitian_eigen: work needs exactly d * d.
    let a = identity(2);
    let (mut values, mut vectors) = ([0.0; 2], [z(); 4]);
    assert!(hermitian_eigen(2, &a, &mut values, &mut vectors, &mut [z(); 3]).is_err());
    assert!(hermitian_eigen(2, &a, &mut values, &mut vectors, &mut [z(); 4]).is_ok());
    // psd_sqrt: out needs d * d and work 2 * d * d (d = 3 tells the products apart from sums).
    let a = identity(3);
    assert!(psd_sqrt(3, &a, &mut [z(); 8], &mut [z(); 18]).is_err());
    assert!(psd_sqrt(3, &a, &mut [z(); 9], &mut [z(); 17]).is_err());
    assert!(psd_sqrt(3, &a, &mut [z(); 9], &mut [z(); 18]).is_ok());
}

#[test]
fn entropy_workspace_limits() {
    let rho2 = diag(&[0.5, 0.5]);
    assert!(von_neumann_entropy(2, &rho2, &mut [z(); 3]).is_err());
    assert!(von_neumann_entropy(2, &rho2, &mut [z(); 4]).is_ok());
    let rho3 = diag(&[0.5, 0.25, 0.25]);
    assert!(von_neumann_entropy(3, &rho3, &mut [z(); 8]).is_err());
    assert!(renyi_entropy(3, 2.0, &rho3, &mut [z(); 8]).is_err());
    assert!(renyi_entropy(3, 2.0, &rho3, &mut [z(); 9]).is_ok());
    // relative_entropy: work needs 3 * d * d.
    assert!(relative_entropy(3, &rho3, &rho3, &mut [z(); 26]).is_err());
    assert!(relative_entropy(2, &rho2, &rho2, &mut [z(); 11]).is_err());
    assert!(relative_entropy(3, &rho3, &rho3, &mut [z(); 27]).is_ok());
    // Bipartite entropies: work needs 3 * (da * db)^2.
    for (da, db) in [(1, 2), (2, 1)] {
        assert!(conditional_entropy(da, db, &rho2, &mut [z(); 11]).is_err());
        assert!(mutual_information(da, db, &rho2, &mut [z(); 11]).is_err());
        assert!(conditional_entropy(da, db, &rho2, &mut [z(); 12]).is_ok());
    }
}

#[test]
fn bipartite_dimension_exactly_at_the_limit() {
    // da * db = MAX_DIM (64) is allowed; 65 is not.
    let n = 64;
    let mut values = vec![0.0; n];
    values[0] = 1.0;
    let rho = diag(&values);
    let mut work = vec![z(); 3 * n * n];
    let s = conditional_entropy(8, 8, &rho, &mut work).unwrap();
    assert!(s.abs() < 1e-12);
    let m = mutual_information(8, 8, &rho, &mut work).unwrap();
    assert!(m.abs() < 1e-12);
    let big = vec![z(); 65 * 65];
    assert!(conditional_entropy(5, 13, &big, &mut vec![z(); 3 * 65 * 65]).is_err());
}

#[test]
fn zero_matrices_are_valid_with_a_zero_cutoff() {
    // Eigenvalue 0 equals the cutoff 0: it is not negative and not weight outside the support.
    let zero = vec![z(); 4];
    let s = von_neumann_entropy(2, &zero, &mut [z(); 4]).unwrap();
    assert!(s.abs() < 1e-300);
    let sigma = diag(&[1.0, 0.0]);
    let r = relative_entropy(2, &zero, &sigma, &mut [z(); 12]).unwrap();
    assert!(r.abs() < 1e-300);
    // A zero Choi matrix gives zero Kraus operators (d = 1 and d = 2).
    assert_eq!(
        kraus_from_choi(1, &[z()], &mut [z(); 1], &mut [z(); 2]).unwrap(),
        0
    );
    let zero16 = vec![z(); 16];
    assert_eq!(
        kraus_from_choi(2, &zero16, &mut [z(); 16], &mut [z(); 32]).unwrap(),
        0
    );
}

#[test]
fn relative_entropy_uses_signed_overlaps() {
    // rho = |+><+|; sigma = 0.75 |+><+| + 0.25 |-><-|. The result is -log2(0.75) = 2 - log2(3).
    let rho = vec![re(0.5); 4];
    let sigma = vec![re(0.5), re(0.25), re(0.25), re(0.5)];
    let r = relative_entropy(2, &rho, &sigma, &mut [z(); 12]).unwrap();
    assert!((r - (2.0 - 3.0_f64.log2())).abs() < 1e-14);
}

#[test]
fn relative_entropy_support_weight_at_the_cutoff_is_not_an_error() {
    // rho is not in the support of sigma only by weight 16 eps = the cutoff of rho.
    // rho = diag(1, x) with x above the cutoff cannot give an equal weight, so use an exact zero.
    let rho = diag(&[0.0, 0.0]);
    let sigma = diag(&[0.0, 1.0]);
    assert!(relative_entropy(2, &rho, &sigma, &mut [z(); 12]).is_ok());
}

#[test]
fn eigen_reads_the_whole_lower_triangle() {
    // Only the entry (1, 1) is nonzero: the scale of the matrix comes from it.
    let a = diag(&[0.0, 5.0]);
    let (mut values, mut vectors, mut work) = ([0.0; 2], [z(); 4], [z(); 4]);
    hermitian_eigen(2, &a, &mut values, &mut vectors, &mut work).unwrap();
    assert_eq!(values[0].to_bits(), 0.0_f64.to_bits());
    assert_eq!(values[1].to_bits(), 5.0_f64.to_bits());
}

#[test]
fn eigen_equal_values_keep_their_order() {
    // The sort is stable: equal eigenvalues leave the identity vectors in place.
    let a = identity(3);
    let (mut values, mut vectors, mut work) = ([0.0; 3], [z(); 9], [z(); 9]);
    hermitian_eigen(3, &a, &mut values, &mut vectors, &mut work).unwrap();
    assert_eq!(vectors.to_vec(), identity(3));
}

#[test]
fn eigen_vector_signs_for_equal_diagonal() {
    // [[1, 1], [1, 1]]: eigenvalue 0 with (1, -1) / sqrt 2, eigenvalue 2 with (1, 1) / sqrt 2.
    let a = vec![re(1.0); 4];
    let (mut values, mut vectors, mut work) = ([0.0; 2], [z(); 4], [z(); 4]);
    hermitian_eigen(2, &a, &mut values, &mut vectors, &mut work).unwrap();
    let h = 0.5_f64.sqrt();
    assert!((values[0]).abs() < 1e-15 && (values[1] - 2.0).abs() < 1e-15);
    assert!((vectors[0].re - h).abs() < 1e-15);
    assert!((vectors[2].re + h).abs() < 1e-15);
    assert!((vectors[1].re - h).abs() < 1e-15);
    assert!((vectors[3].re - h).abs() < 1e-15);
}

#[test]
fn psd_sqrt_drops_an_eigenvalue_equal_to_the_cutoff() {
    // The cutoff of diag(1, 16 eps) is 8 * 2 * eps * 1 = 16 eps: that eigenvalue counts as zero.
    let a = diag(&[1.0, 16.0 * f64::EPSILON]);
    let mut out = [z(); 4];
    psd_sqrt(2, &a, &mut out, &mut [z(); 8]).unwrap();
    assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
    assert_eq!(out[3].re.abs().to_bits(), 0.0_f64.to_bits());
}

#[test]
fn represent_workspace_limits() {
    // superoperator_from_choi: out needs D * D with D = d * d.
    let choi = vec![z(); 16];
    assert!(superoperator_from_choi(2, &choi, &mut [z(); 15]).is_err());
    assert!(superoperator_from_choi(2, &choi, &mut [z(); 16]).is_ok());
    // ptm_from_kraus: out needs D * D and work 3 * D with D = 4 (one qubit).
    let kraus = identity(2);
    assert!(ptm_from_kraus(1, &kraus, &mut [0.0; 15], &mut [z(); 12]).is_err());
    assert!(ptm_from_kraus(1, &kraus, &mut [0.0; 16], &mut [z(); 11]).is_err());
    assert!(ptm_from_kraus(1, &kraus, &mut [0.0; 16], &mut [z(); 12]).is_ok());
    // kraus_from_choi: work needs 2 * D * D.
    let choi = vec![z(); 16];
    assert!(kraus_from_choi(2, &choi, &mut [z(); 16], &mut [z(); 31]).is_err());
    assert!(kraus_from_choi(2, &choi, &mut [z(); 16], &mut [z(); 32]).is_ok());
}

#[test]
fn kraus_length_must_be_a_multiple_of_d_squared() {
    let five = [Complex::<f64>::one(); 5];
    assert!(stinespring_from_kraus(2, &five, &mut [z(); 8]).is_err());
    // complementary_channel with n = 2 operators needs n * n = 4 output entries.
    let kraus = [Complex::<f64>::one(), z()];
    let rho = [Complex::<f64>::one()];
    assert!(complementary_channel(1, &kraus, &rho, &mut [z(); 3], &mut [z(); 2]).is_err());
    assert_eq!(
        complementary_channel(1, &kraus, &rho, &mut [z(); 4], &mut [z(); 2]).unwrap(),
        2
    );
}
