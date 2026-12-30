//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_qinfo::*;
use ricemath_qinfo::{
    batch, bloch::*, channel::*, composite::*, concurrence::*, distance::*, eigen::*,
};
use ricemath_qinfo::{entropy::*, haar::*, ppt::*, represent::*, state::*};

type C = Complex<f64>;

const CASES: u32 = 2000;
/// The documented accuracy of the direct formulas: a small multiple of the machine epsilon.
const DIRECT: f64 = 64.0 * f64::EPSILON;
/// The documented accuracy of the functions that use the eigen solver: the cutoff is `8 d eps`, and the
/// error of a value near a degenerate pair is the square root of that, so the law is held to 1e-6 there.
const EIGEN: f64 = 1.0e-6;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// The same with an absolute tolerance, for values near zero.
fn near(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance,
        "{what}: {got:e}, not {want:e}"
    );
}

fn c(re: f64, im: f64) -> C {
    Complex::new(re, im)
}

fn zeros(n: usize) -> Vec<C> {
    vec![C::zero(); n]
}

/// A normalized ket of `n` entries from `2 n` numbers.
fn ket(x: &[f64]) -> Vec<C> {
    let k: Vec<C> = x.chunks(2).map(|p| c(p[0], p[1])).collect();
    let norm = k.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt();
    k.iter().map(|z| z.scale(1.0 / norm)).collect()
}

/// The density matrix of a ket.
fn density(k: &[C]) -> Vec<C> {
    let mut out = zeros(k.len() * k.len());
    density_from_ket(k.len(), k, &mut out).unwrap();
    out
}

/// The mix `(1 - w) |a><a| + w |b><b|` of two pure states of dimension `n`, from `4 n + 1` numbers.
fn mixed(x: &[f64]) -> Vec<C> {
    let n = (x.len() - 1) / 4;
    let (a, b) = (density(&ket(&x[..2 * n])), density(&ket(&x[2 * n..4 * n])));
    let w = x[4 * n];
    a.iter()
        .zip(&b)
        .map(|(p, q)| p.scale(1.0 - w) + q.scale(w))
        .collect()
}

fn limits<const N: usize>() -> [(f64, f64); N] {
    [(-1.0, 1.0); N]
}

/// The limits of numbers for `mixed` with 9 numbers for each state: the last number of each is a weight.
fn limits_mixed<const N: usize>() -> [(f64, f64); N] {
    let mut l = [(-1.0, 1.0); N];
    for i in (8..N).step_by(9) {
        l[i] = (0.0, 1.0);
    }
    l
}

#[test]
fn a_bloch_vector_and_its_density_matrix_are_inverse_functions() {
    // The Bloch vector of a density matrix from a Bloch vector is that vector.
    law(13, [(-0.5, 0.5); 3], |r| {
        let mut rho = zeros(4);
        density_from_bloch(r, &mut rho).unwrap();
        let back = bloch_vector(&rho).unwrap();
        for (a, b) in back.iter().zip(r) {
            near("bloch", *a, b, DIRECT);
        }
    });
}

#[test]
fn bloch_gell_mann_and_pauli_agree() {
    law(17, limits_mixed::<9>(), |x| {
        let rho = mixed(&x);
        let r = bloch_vector(&rho).unwrap();
        let mut g = [0.0; 3];
        gell_mann_vector(2, &rho, &mut g).unwrap();
        // The Gell-Mann vector of a qubit is the Bloch vector times a fixed scale, the same for every state.
        let paulis = [Pauli::X, Pauli::Y, Pauli::Z];
        for (i, p) in paulis.into_iter().enumerate() {
            near(
                "pauli",
                pauli_expectation(&[p], &rho).unwrap(),
                r[i],
                DIRECT,
            );
        }
        let ratio = g[0] / r[0];
        if r[0].abs() > 1e-3 {
            near(
                "gell-mann scale",
                g[1] / r[1],
                ratio,
                1e-9 * ratio.abs().max(1.0) * 1e3,
            );
        }
        // The round trip with the inverse function.
        let mut back = zeros(4);
        density_from_gell_mann(2, &g, &mut back).unwrap();
        for (a, b) in back.iter().zip(&rho) {
            near("gell-mann round trip", (*a - *b).abs(), 0.0, DIRECT);
        }
    });
}

#[test]
fn channels_keep_the_trace_and_do_not_raise_the_purity() {
    law(19, limits_mixed::<9>(), |x| {
        let rho = mixed(&x);
        let p = (x[0] + 1.0) / 2.0;
        let mut out = zeros(4);
        depolarize(2, p, &rho, &mut out).unwrap();
        near("trace", (out[0] + out[3]).re, 1.0, DIRECT);
        let before = purity(2, &rho).unwrap();
        let after = purity(2, &out).unwrap();
        assert!(after <= before + DIRECT, "purity grew: {before} to {after}");
        // The identity Kraus set leaves the state alone.
        let id = [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(1.0, 0.0)];
        apply_kraus(2, &id, &rho, &mut out, &mut zeros(4)).unwrap();
        for (a, b) in out.iter().zip(&rho) {
            near("identity channel", (*a - *b).abs(), 0.0, DIRECT);
        }
        // A Pauli channel is trace preserving: the defect of its Choi matrix is zero.
        let mut kraus = zeros(16);
        let (px, py, pz) = (p / 4.0, p / 5.0, p / 6.0);
        pauli_channel_kraus(px, py, pz, &mut kraus).unwrap();
        let mut choi = zeros(16);
        choi_from_kraus(2, &kraus, &mut choi).unwrap();
        near(
            "defect",
            trace_preserving_defect(2, &choi).unwrap(),
            0.0,
            DIRECT,
        );
        near("unital", unital_defect(2, &choi).unwrap(), 0.0, DIRECT);
        let f = process_fidelity(2, &kraus, &id).unwrap();
        assert!((0.0..=1.0 + DIRECT).contains(&f), "process fidelity {f}");
        let g = average_gate_fidelity(2, &kraus, &id).unwrap();
        near("gate fidelity law", g, (2.0 * f + 1.0) / 3.0, DIRECT);
    });
}

#[test]
fn a_product_traced_over_one_factor_gives_the_other() {
    law(23, limits_mixed::<18>(), |x| {
        let (a, b) = (mixed(&x[..9]), mixed(&x[9..]));
        let mut ab = zeros(16);
        kron(2, &a, 2, &b, &mut ab).unwrap();
        let mut got = zeros(4);
        partial_trace(2, 2, Subsystem::B, &ab, &mut got).unwrap();
        let mut keep = zeros(4);
        partial_trace_multi(&[2, 2], &[true, false], &ab, &mut keep).unwrap();
        for i in 0..4 {
            near("keep B", (got[i] - b[i]).abs(), 0.0, DIRECT);
        }
        partial_trace(2, 2, Subsystem::A, &ab, &mut got).unwrap();
        for i in 0..4 {
            near("keep A", (got[i] - a[i]).abs(), 0.0, DIRECT);
            near("multi", (keep[i] - a[i]).abs(), 0.0, DIRECT);
        }
        // Swapping the factors twice gives the state back, and once gives the other product.
        let (mut swapped, mut again) = (zeros(16), zeros(16));
        permute_subsystems(&[2, 2], &[1, 0], &ab, &mut swapped).unwrap();
        permute_subsystems(&[2, 2], &[1, 0], &swapped, &mut again).unwrap();
        let mut ba = zeros(16);
        kron(2, &b, 2, &a, &mut ba).unwrap();
        for i in 0..16 {
            near("swap twice", (again[i] - ab[i]).abs(), 0.0, DIRECT);
            near("swap", (swapped[i] - ba[i]).abs(), 0.0, DIRECT);
        }
    });
}

#[test]
fn the_concurrence_of_a_pure_state_has_three_forms_and_a_product_has_none() {
    law(29, limits::<8>(), |x| {
        let psi = ket(&x);
        let one = concurrence_pure(&psi).unwrap();
        near(
            "i-concurrence",
            i_concurrence(2, 2, &psi).unwrap(),
            one,
            DIRECT,
        );
        assert!((0.0..=1.0 + DIRECT).contains(&one), "concurrence {one}");
        let rho = density(&psi);
        let mixed_form = concurrence(&rho, &mut zeros(64)).unwrap();
        near("Wootters", mixed_form, one, EIGEN);
        // The batch form gives the same bits as the plain call.
        let mut out = [0.0];
        let mut status = [Ok(())];
        batch::concurrence_pure_batch(&psi, &mut out, &mut status).unwrap();
        assert_eq!(out[0].to_bits(), one.to_bits());
        // A product state has no concurrence.
        let (a, b) = (ket(&x[..4]), ket(&x[4..]));
        let mut product = zeros(4);
        for i in 0..2 {
            for j in 0..2 {
                product[2 * i + j] = a[i] * b[j];
            }
        }
        near("product", concurrence_pure(&product).unwrap(), 0.0, 1.0e-12);
    });
}

#[test]
fn distances_are_symmetric_and_ordered() {
    law(31, limits_mixed::<9>(), |x| {
        let (rho, sigma) = (
            mixed(&x),
            mixed(&[x[4], x[3], x[2], x[1], x[0], x[5], x[6], x[7], x[8]]),
        );
        let mut w = zeros(64);
        let (f1, f2) = (
            fidelity(2, &rho, &sigma, &mut w).unwrap(),
            fidelity(2, &sigma, &rho, &mut w).unwrap(),
        );
        near("fidelity symmetry", f1, f2, EIGEN);
        assert!((-EIGEN..=1.0 + EIGEN).contains(&f1), "fidelity {f1}");
        near(
            "self fidelity",
            fidelity(2, &rho, &rho, &mut w).unwrap(),
            1.0,
            EIGEN,
        );
        let (t1, t2) = (
            trace_distance(2, &rho, &sigma, &mut w).unwrap(),
            trace_distance(2, &sigma, &rho, &mut w).unwrap(),
        );
        near("trace distance symmetry", t1, t2, EIGEN);
        near(
            "self distance",
            trace_distance(2, &rho, &rho, &mut w).unwrap(),
            0.0,
            EIGEN,
        );
        // The Fuchs-van de Graaf order for the squared fidelity F: 1 - sqrt(F) <= T <= sqrt(1 - F).
        let root = f1.max(0.0).sqrt();
        assert!(1.0 - root <= t1 + EIGEN, "lower bound: {t1}");
        assert!(
            t1 <= (1.0 - f1).max(0.0).sqrt() + EIGEN,
            "upper bound: {t1}"
        );
        let (b1, b2) = (
            bures_distance(2, &rho, &sigma, &mut w).unwrap(),
            bures_distance(2, &sigma, &rho, &mut w).unwrap(),
        );
        near("bures symmetry", b1, b2, EIGEN);
        let (h1, h2) = (
            hilbert_schmidt_distance(2, &rho, &sigma).unwrap(),
            hilbert_schmidt_distance(2, &sigma, &rho).unwrap(),
        );
        close("hilbert-schmidt symmetry", h1, h2, DIRECT);
        let (j1, j2) = (
            jensen_shannon_divergence(2, &rho, &sigma, &mut w).unwrap(),
            jensen_shannon_divergence(2, &sigma, &rho, &mut w).unwrap(),
        );
        near("jensen-shannon symmetry", j1, j2, EIGEN);
        assert!(j1 >= -EIGEN, "jensen-shannon {j1}");
    });
}

#[test]
fn eigenvalues_add_to_the_trace_and_the_vectors_rebuild_the_matrix() {
    law(37, limits_mixed::<9>(), |x| {
        let rho = mixed(&x);
        let mut values = [0.0; 2];
        hermitian_eigenvalues(2, &rho, &mut values, &mut zeros(4)).unwrap();
        near("trace", values[0] + values[1], 1.0, EIGEN);
        assert!(values[0] <= values[1] + DIRECT, "order: {values:?}");
        let (mut v, mut u) = ([0.0; 2], zeros(4));
        hermitian_eigen(2, &rho, &mut v, &mut u, &mut zeros(4)).unwrap();
        for (a, b) in v.iter().zip(values) {
            near("same values", *a, b, EIGEN);
        }
        // The matrix is the sum of `value * vector * vector^dagger`, with the vectors as columns.
        for i in 0..2 {
            for j in 0..2 {
                let mut sum = C::zero();
                for k in 0..2 {
                    sum = sum + (u[i * 2 + k] * u[j * 2 + k].conj()).scale(v[k]);
                }
                near("rebuild", (sum - rho[i * 2 + j]).abs(), 0.0, EIGEN);
            }
        }
        // The square root squares back to the matrix.
        let mut root = zeros(4);
        psd_sqrt(2, &rho, &mut root, &mut zeros(8)).unwrap();
        for i in 0..2 {
            for j in 0..2 {
                let sq = root[i * 2] * root[j] + root[i * 2 + 1] * root[2 + j];
                near("sqrt", (sq - rho[i * 2 + j]).abs(), 0.0, EIGEN);
            }
        }
    });
}

#[test]
fn entropies_have_bounds_and_the_unit_of_a_bit() {
    law(41, limits_mixed::<9>(), |x| {
        let rho = mixed(&x);
        let mut w = zeros(64);
        let s = von_neumann_entropy(2, &rho, &mut w).unwrap();
        assert!((-EIGEN..=1.0 + EIGEN).contains(&s), "entropy {s}");
        // The Renyi entropy of order 2 is `-log2` of the purity, and at order near 1 it is the von Neumann entropy.
        let two = renyi_entropy(2, 2.0, &rho, &mut w).unwrap();
        near("renyi 2", two, -purity(2, &rho).unwrap().log2(), EIGEN);
        assert!(two <= s + EIGEN, "renyi order: {two} above {s}");
        near(
            "self relative entropy",
            relative_entropy(2, &rho, &rho, &mut w).unwrap(),
            0.0,
            EIGEN,
        );
        // The Shannon entropy of the eigenvalues is the von Neumann entropy.
        let mut values = [0.0; 2];
        hermitian_eigenvalues(2, &rho, &mut values, &mut w).unwrap();
        let p = values.map(|v| v.max(0.0));
        near("shannon", shannon_entropy(&p).unwrap(), s, EIGEN);
        let uniform = shannon_entropy(&[0.25; 4]).unwrap();
        near("uniform", uniform, 2.0, DIRECT);
    });
}

#[test]
fn a_product_state_has_no_mutual_information_and_a_conditional_entropy_of_one_factor() {
    law(43, limits_mixed::<18>(), |x| {
        let (a, b) = (mixed(&x[..9]), mixed(&x[9..]));
        let mut ab = zeros(16);
        kron(2, &a, 2, &b, &mut ab).unwrap();
        let mut w = zeros(256);
        near(
            "mutual",
            mutual_information(2, 2, &ab, &mut w).unwrap(),
            0.0,
            EIGEN,
        );
        let s_a = von_neumann_entropy(2, &a, &mut w).unwrap();
        near(
            "conditional",
            conditional_entropy(2, 2, &ab, &mut w).unwrap(),
            s_a,
            EIGEN,
        );
    });
}

#[test]
fn haar_states_and_unitaries_are_normalized_and_orthogonal() {
    law(47, [(-3.0, 3.0); 8], |x| {
        let mut psi = zeros(2);
        haar_state(2, &x[..4], &mut psi).unwrap();
        near(
            "norm",
            psi.iter().map(|z| z.norm_sqr()).sum::<f64>(),
            1.0,
            DIRECT,
        );
        let mut u = zeros(4);
        haar_unitary(2, &x, &mut u).unwrap();
        // The columns are orthonormal: `U^dagger U` is the unit matrix.
        for i in 0..2 {
            for j in 0..2 {
                let mut sum = C::zero();
                for k in 0..2 {
                    sum = sum + u[k * 2 + i].conj() * u[k * 2 + j];
                }
                near(
                    "unitary",
                    (sum - if i == j { C::one() } else { C::zero() }).abs(),
                    0.0,
                    DIRECT,
                );
            }
        }
    });
}

#[test]
fn partial_transpose_is_an_involution_and_a_product_is_not_entangled() {
    law(53, limits_mixed::<18>(), |x| {
        let (a, b) = (mixed(&x[..9]), mixed(&x[9..]));
        let mut ab = zeros(16);
        kron(2, &a, 2, &b, &mut ab).unwrap();
        let (mut once, mut twice) = (zeros(16), zeros(16));
        partial_transpose(2, 2, Subsystem::B, &ab, &mut once).unwrap();
        partial_transpose(2, 2, Subsystem::B, &once, &mut twice).unwrap();
        for i in 0..16 {
            near("twice", (twice[i] - ab[i]).abs(), 0.0, DIRECT);
        }
        let mut w = zeros(128);
        near(
            "negativity",
            negativity(2, 2, &ab, &mut w).unwrap(),
            0.0,
            EIGEN,
        );
        near(
            "log negativity",
            log_negativity(2, 2, &ab, &mut w).unwrap(),
            0.0,
            EIGEN,
        );
        // The CCNR norm of a product is the product of the Hilbert-Schmidt norms: the roots of the purities.
        let want = (purity(2, &a).unwrap() * purity(2, &b).unwrap()).sqrt();
        near("ccnr", ccnr_norm(2, 2, &ab, &mut w).unwrap(), want, EIGEN);
        let mut realigned = zeros(16);
        realign(2, 2, &ab, &mut realigned).unwrap();
        near(
            "realign norm",
            realigned.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt(),
            want,
            DIRECT,
        );
    });
}

#[test]
fn channel_forms_convert_back_and_forth() {
    law(59, [(0.0, 0.2), (0.0, 0.2), (0.0, 0.2)], |[px, py, pz]| {
        let mut kraus = zeros(16);
        let n = pauli_channel_kraus(px, py, pz, &mut kraus).unwrap();
        let (mut choi, mut sup) = (zeros(16), zeros(16));
        choi_from_kraus(2, &kraus, &mut choi).unwrap();
        superoperator_from_kraus(2, &kraus, &mut sup).unwrap();
        // The round trip with the inverse function: Choi to superoperator and back.
        let (mut sup2, mut choi2) = (zeros(16), zeros(16));
        superoperator_from_choi(2, &choi, &mut sup2).unwrap();
        choi_from_superoperator(2, &sup2, &mut choi2).unwrap();
        for i in 0..16 {
            near("superoperator", (sup[i] - sup2[i]).abs(), 0.0, DIRECT);
            near("choi", (choi[i] - choi2[i]).abs(), 0.0, DIRECT);
        }
        // The Pauli transfer matrix of a Pauli channel is diagonal, and its first entry is 1.
        let mut ptm = [0.0; 16];
        ptm_from_kraus(1, &kraus, &mut ptm, &mut zeros(12)).unwrap();
        near("ptm first", ptm[0], 1.0, DIRECT);
        for (i, v) in ptm.iter().enumerate() {
            if i % 5 != 0 {
                near("ptm off diagonal", *v, 0.0, DIRECT);
            }
        }
        // Kraus operators from the Choi matrix give the same Choi matrix.
        let (mut back, mut again) = (zeros(16), zeros(16));
        let m = kraus_from_choi(2, &choi, &mut back, &mut zeros(32)).unwrap();
        choi_from_kraus(2, &back[..4 * m], &mut again).unwrap();
        for i in 0..16 {
            near("kraus from choi", (choi[i] - again[i]).abs(), 0.0, EIGEN);
        }
        // The Stinespring isometry gives the Kraus operators back, and the complementary channel keeps the trace.
        let mut v = zeros(64);
        let k = stinespring_from_kraus(2, &kraus[..4 * n], &mut v).unwrap();
        let mut from_v = zeros(16);
        kraus_from_stinespring(2, k, &v[..2 * k * 2], &mut from_v).unwrap();
        for i in 0..4 * k {
            near("stinespring", (from_v[i] - kraus[i]).abs(), 0.0, DIRECT);
        }
        let rho = [c(0.7, 0.0), c(0.1, 0.2), c(0.1, -0.2), c(0.3, 0.0)];
        let mut env = zeros(16);
        let e = complementary_channel(2, &kraus[..4 * n], &rho, &mut env, &mut zeros(16)).unwrap();
        let trace: f64 = (0..e).map(|i| env[i * e + i].re).sum();
        near("environment trace", trace, 1.0, DIRECT);
    });
}

#[test]
fn a_ket_gives_a_pure_density_matrix_with_the_right_purity_range() {
    law(61, limits_mixed::<9>(), |x| {
        let rho = mixed(&x);
        let p = purity(2, &rho).unwrap();
        assert!((0.5 - DIRECT..=1.0 + DIRECT).contains(&p), "purity {p}");
        let pure = density(&ket(&x[..4]));
        near("pure", purity(2, &pure).unwrap(), 1.0, DIRECT);
    });
}
