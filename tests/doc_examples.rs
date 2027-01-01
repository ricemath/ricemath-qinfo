//! Runnable README and guide examples, with package discovery checks.

#[cfg(test)]
mod common;

mod examples {
    pub(crate) fn run_quick1() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN quick1
            use ricemath_qinfo::{Complex, density_from_ket, depolarize, purity};
            let ket = [Complex::real(1.0_f64), Complex::zero()];
            let mut rho = [Complex::zero(); 4];
            density_from_ket(2, &ket, &mut rho).unwrap();
            let p = purity(2, &rho).unwrap();
            println!("pure: {p}");
            let mut mixed = [Complex::zero(); 4];
            depolarize(2, 1.0, &rho, &mut mixed).unwrap();
            let mixed_purity = purity(2, &mixed).unwrap();
            println!("mixed: {mixed_purity}");
            // END quick1
        }
        captured
    }

    fn run_quick2() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN quick2
            use ricemath_qinfo::{Complex, purity};
            let bad = [Complex::real(1.0_f64); 3];
            match purity(2, &bad) {
                Ok(p) => println!("purity {p}"),
                Err(error) => println!("error: {error}"),
            }
            // END quick2
        }
        captured
    }

    fn run_bloch_vector() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN bloch_vector
            use ricemath_qinfo::{Complex, bloch_vector};
            let rho = [Complex::real(0.5_f64); 4];
            let r = bloch_vector(&rho).unwrap();
            println!("{r:?}");
            // END bloch_vector
        }
        captured
    }

    fn run_density_from_bloch() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN density_from_bloch
            use ricemath_qinfo::{Complex, density_from_bloch};
            let mut rho = [Complex::zero(); 4];
            density_from_bloch([0.0_f64, 0.0, 1.0], &mut rho).unwrap();
            println!("{:?}", rho.map(|c| c.re));
            // END density_from_bloch
        }
        captured
    }

    fn run_pauli_expectation() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN pauli_expectation
            use ricemath_qinfo::{Complex, Pauli, pauli_expectation};
            let rho = [
                Complex::real(0.75_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.25_f64),
            ];
            let z = pauli_expectation(&[Pauli::Z], &rho).unwrap();
            println!("{z}");
            // END pauli_expectation
        }
        captured
    }

    fn run_apply_kraus() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN apply_kraus
            use ricemath_qinfo::{Complex, apply_kraus};
            let x = [
                Complex::zero(),
                Complex::real(1.0_f64),
                Complex::real(1.0),
                Complex::zero(),
            ];
            let rho = [
                Complex::real(1.0_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.0_f64),
            ];
            let mut out = [Complex::zero(); 4];
            let mut work = [Complex::zero(); 4];
            apply_kraus(2, &x, &rho, &mut out, &mut work).unwrap();
            println!("{:?}", out.map(|c| c.re));
            // END apply_kraus
        }
        captured
    }

    fn run_depolarize() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN depolarize
            use ricemath_qinfo::{Complex, depolarize};
            let rho = [
                Complex::real(1.0_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.0_f64),
            ];
            let mut out = [Complex::zero(); 4];
            depolarize(2, 0.5, &rho, &mut out).unwrap();
            println!("{:?}", out.map(|c| c.re));
            // END depolarize
        }
        captured
    }

    // The README breaks a line at 72 columns; the copy here keeps that layout.
    #[rustfmt::skip]
    fn run_qubit_channel_kraus() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN qubit_channel_kraus
            use ricemath_qinfo::{Complex, QubitChannel, qubit_channel_kraus};
            let mut out = [Complex::zero(); 16];
            let count = qubit_channel_kraus(
                QubitChannel::BitFlip,
                0.25_f64,
                &mut out,
            )
            .unwrap();
            println!("{count} operators");
            println!("{:?}", out[..8].iter().map(|c| c.re).collect::<Vec<_>>());
            // END qubit_channel_kraus
        }
        captured
    }

    fn run_kron() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN kron
            use ricemath_qinfo::{Complex, kron};
            let z = [
                Complex::real(1.0_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(-1.0),
            ];
            let two = [Complex::real(2.0_f64)];
            let mut out = [Complex::zero(); 4];
            kron(2, &z, 1, &two, &mut out).unwrap();
            println!("{:?}", out.map(|c| c.re));
            // END kron
        }
        captured
    }

    fn run_partial_trace() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN partial_trace
            use ricemath_qinfo::{Complex, Subsystem, partial_trace};
            let mut rho = [Complex::zero(); 16];
            for i in [0, 3, 12, 15] {
                rho[i] = Complex::real(0.5_f64);
            }
            let mut out = [Complex::zero(); 4];
            partial_trace(2, 2, Subsystem::A, &rho, &mut out).unwrap();
            println!("{:?}", out.map(|c| c.re));
            // END partial_trace
        }
        captured
    }

    fn run_concurrence() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN concurrence
            use ricemath_qinfo::{Complex, concurrence};
            let mut rho = [Complex::zero(); 16];
            for i in [0, 3, 12, 15] {
                rho[i] = Complex::real(0.5_f64);
            }
            let mut work = [Complex::zero(); 64];
            let c = concurrence(&rho, &mut work).unwrap();
            println!("{c}");
            // END concurrence
        }
        captured
    }

    fn run_entanglement_of_formation() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN entanglement_of_formation
            use ricemath_qinfo::{Complex, entanglement_of_formation};
            let mut rho = [Complex::zero(); 16];
            for i in [0, 3, 12, 15] {
                rho[i] = Complex::real(0.5_f64);
            }
            let mut work = [Complex::zero(); 64];
            let e = entanglement_of_formation(&rho, &mut work).unwrap();
            println!("{e} bits");
            // END entanglement_of_formation
        }
        captured
    }

    fn run_bures_distance() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN bures_distance
            use ricemath_qinfo::{Complex, bures_distance};
            let rho = [
                Complex::real(1.0_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.0_f64),
            ];
            let sigma = [
                Complex::real(0.5_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.5_f64),
            ];
            let mut work = [Complex::zero(); 64];
            let b = bures_distance(2, &rho, &sigma, &mut work).unwrap();
            println!("{b:.6}");
            // END bures_distance
        }
        captured
    }

    fn run_fidelity() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN fidelity
            use ricemath_qinfo::{Complex, fidelity};
            let rho = [
                Complex::real(1.0_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.0_f64),
            ];
            let sigma = [
                Complex::real(0.5_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.5_f64),
            ];
            let mut work = [Complex::zero(); 64];
            let f = fidelity(2, &rho, &sigma, &mut work).unwrap();
            println!("{f}");
            // END fidelity
        }
        captured
    }

    fn run_trace_distance() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN trace_distance
            use ricemath_qinfo::{Complex, trace_distance};
            let rho = [
                Complex::real(1.0_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.0_f64),
            ];
            let sigma = [
                Complex::real(0.5_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.5_f64),
            ];
            let mut work = [Complex::zero(); 64];
            let t = trace_distance(2, &rho, &sigma, &mut work).unwrap();
            println!("{t}");
            // END trace_distance
        }
        captured
    }

    fn run_hermitian_eigen() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN hermitian_eigen
            use ricemath_qinfo::{Complex, hermitian_eigen};
            let a = [
                Complex::real(2.0_f64),
                Complex::real(1.0),
                Complex::real(1.0),
                Complex::real(2.0),
            ];
            let mut values = [0.0_f64; 2];
            let mut vectors = [Complex::zero(); 4];
            let mut work = [Complex::zero(); 32];
            hermitian_eigen(2, &a, &mut values, &mut vectors, &mut work).unwrap();
            println!("{values:.6?}");
            // END hermitian_eigen
        }
        captured
    }

    fn run_hermitian_eigenvalues() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN hermitian_eigenvalues
            use ricemath_qinfo::{Complex, hermitian_eigenvalues};
            let a = [
                Complex::real(2.0_f64),
                Complex::real(1.0),
                Complex::real(1.0),
                Complex::real(2.0),
            ];
            let mut values = [0.0_f64; 2];
            let mut work = [Complex::zero(); 32];
            hermitian_eigenvalues(2, &a, &mut values, &mut work).unwrap();
            println!("{values:.6?}");
            // END hermitian_eigenvalues
        }
        captured
    }

    fn run_psd_sqrt() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN psd_sqrt
            use ricemath_qinfo::{Complex, psd_sqrt};
            let a = [
                Complex::real(4.0_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(9.0),
            ];
            let mut out = [Complex::zero(); 4];
            let mut work = [Complex::zero(); 32];
            psd_sqrt(2, &a, &mut out, &mut work).unwrap();
            println!("{:.6?}", out.map(|c| c.re));
            // END psd_sqrt
        }
        captured
    }

    fn run_relative_entropy() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN relative_entropy
            use ricemath_qinfo::{Complex, relative_entropy};
            let rho = [
                Complex::real(0.75_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.25_f64),
            ];
            let sigma = [
                Complex::real(0.5_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.5_f64),
            ];
            let mut work = [Complex::zero(); 64];
            let s = relative_entropy(2, &rho, &sigma, &mut work).unwrap();
            println!("{s:.6} bits");
            // END relative_entropy
        }
        captured
    }

    fn run_renyi_entropy() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN renyi_entropy
            use ricemath_qinfo::{Complex, renyi_entropy};
            let rho = [
                Complex::real(0.75_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.25_f64),
            ];
            let mut work = [Complex::zero(); 32];
            let s = renyi_entropy(2, 2.0, &rho, &mut work).unwrap();
            println!("{s:.6} bits");
            // END renyi_entropy
        }
        captured
    }

    pub(crate) fn run_shannon_entropy() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN shannon_entropy
            use ricemath_qinfo::shannon_entropy;
            let h = shannon_entropy(&[0.5_f64, 0.25, 0.25]).unwrap();
            println!("{h} bits");
            // END shannon_entropy
        }
        captured
    }

    fn run_von_neumann_entropy() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN von_neumann_entropy
            use ricemath_qinfo::{Complex, von_neumann_entropy};
            let rho = [
                Complex::real(0.5_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.5_f64),
            ];
            let mut work = [Complex::zero(); 32];
            let s = von_neumann_entropy(2, &rho, &mut work).unwrap();
            println!("{s:.6} bits");
            // END von_neumann_entropy
        }
        captured
    }

    fn run_haar_state() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN haar_state
            use ricemath_qinfo::{Complex, haar_state};
            let normals = [3.0_f64, 0.0, 4.0, 0.0];
            let mut ket = [Complex::zero(); 2];
            haar_state(2, &normals, &mut ket).unwrap();
            println!("{:?}", ket.map(|c| c.re));
            // END haar_state
        }
        captured
    }

    fn run_haar_unitary() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN haar_unitary
            use ricemath_qinfo::{Complex, haar_unitary};
            let normals = [1.0_f64, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0];
            let mut u = [Complex::zero(); 4];
            haar_unitary(2, &normals, &mut u).unwrap();
            println!("{:.6?}", u.map(|c| c.re));
            // END haar_unitary
        }
        captured
    }

    fn run_log_negativity() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN log_negativity
            use ricemath_qinfo::{Complex, log_negativity};
            let mut rho = [Complex::zero(); 16];
            for i in [0, 3, 12, 15] {
                rho[i] = Complex::real(0.5_f64);
            }
            let mut work = [Complex::zero(); 128];
            let n = log_negativity(2, 2, &rho, &mut work).unwrap();
            println!("{n} bits");
            // END log_negativity
        }
        captured
    }

    fn run_negativity() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN negativity
            use ricemath_qinfo::{Complex, negativity};
            let mut rho = [Complex::zero(); 16];
            for i in [0, 3, 12, 15] {
                rho[i] = Complex::real(0.5_f64);
            }
            let mut work = [Complex::zero(); 128];
            let n = negativity(2, 2, &rho, &mut work).unwrap();
            println!("{n}");
            // END negativity
        }
        captured
    }

    fn run_partial_transpose() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN partial_transpose
            use ricemath_qinfo::{Complex, Subsystem, partial_transpose};
            let mut rho = [Complex::zero(); 16];
            for i in [0, 3, 12, 15] {
                rho[i] = Complex::real(0.5_f64);
            }
            let mut out = [Complex::zero(); 16];
            partial_transpose(2, 2, Subsystem::B, &rho, &mut out).unwrap();
            println!("{:?}", out.map(|c| c.re));
            // END partial_transpose
        }
        captured
    }

    fn run_choi_from_kraus() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN choi_from_kraus
            use ricemath_qinfo::{Complex, choi_from_kraus};
            let x = [
                Complex::zero(),
                Complex::real(1.0_f64),
                Complex::real(1.0),
                Complex::zero(),
            ];
            let mut choi = [Complex::zero(); 16];
            choi_from_kraus(2, &x, &mut choi).unwrap();
            println!("{:?}", choi.map(|c| c.re));
            // END choi_from_kraus
        }
        captured
    }

    fn run_kraus_from_choi() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN kraus_from_choi
            use ricemath_qinfo::{Complex, choi_from_kraus, kraus_from_choi};
            let x = [
                Complex::zero(),
                Complex::real(1.0_f64),
                Complex::real(1.0),
                Complex::zero(),
            ];
            let mut choi = [Complex::zero(); 16];
            choi_from_kraus(2, &x, &mut choi).unwrap();
            let mut out = [Complex::zero(); 64];
            let mut work = [Complex::zero(); 128];
            let count = kraus_from_choi(2, &choi, &mut out, &mut work).unwrap();
            println!("{count} operator");
            // END kraus_from_choi
        }
        captured
    }

    fn run_ptm_from_kraus() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN ptm_from_kraus
            use ricemath_qinfo::{Complex, ptm_from_kraus};
            let x = [
                Complex::zero(),
                Complex::real(1.0_f64),
                Complex::real(1.0),
                Complex::zero(),
            ];
            let mut ptm = [0.0_f64; 16];
            let mut work = [Complex::zero(); 64];
            ptm_from_kraus(1, &x, &mut ptm, &mut work).unwrap();
            println!("{ptm:?}");
            // END ptm_from_kraus
        }
        captured
    }

    fn run_superoperator_from_kraus() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN superoperator_from_kraus
            use ricemath_qinfo::{Complex, superoperator_from_kraus};
            let x = [
                Complex::zero(),
                Complex::real(1.0_f64),
                Complex::real(1.0),
                Complex::zero(),
            ];
            let mut s = [Complex::zero(); 16];
            superoperator_from_kraus(2, &x, &mut s).unwrap();
            println!("{:?}", s.map(|c| c.re));
            // END superoperator_from_kraus
        }
        captured
    }

    fn run_density_from_ket() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN density_from_ket
            use ricemath_qinfo::{Complex, density_from_ket};
            let ket = [Complex::real(0.6_f64), Complex::real(0.8)];
            let mut rho = [Complex::zero(); 4];
            density_from_ket(2, &ket, &mut rho).unwrap();
            println!("{:.2?}", rho.map(|c| c.re));
            // END density_from_ket
        }
        captured
    }

    pub(crate) fn run_purity() -> String {
        let mut captured = String::new();
        macro_rules! println {
            ($($t:tt)*) => {{
                captured.push_str(&format!($($t)*));
                captured.push('\n');
            }};
        }
        {
            // BEGIN purity
            use ricemath_qinfo::{Complex, purity};
            let rho = [
                Complex::real(0.75_f64),
                Complex::zero(),
                Complex::zero(),
                Complex::real(0.25_f64),
            ];
            let p = purity(2, &rho).unwrap();
            println!("{p}");
            // END purity
        }
        captured
    }

    pub(crate) type Example = (&'static str, fn() -> String);

    pub(crate) const ALL: &[Example] = &[
        ("quick1", run_quick1),
        ("quick2", run_quick2),
        ("bloch_vector", run_bloch_vector),
        ("density_from_bloch", run_density_from_bloch),
        ("pauli_expectation", run_pauli_expectation),
        ("apply_kraus", run_apply_kraus),
        ("depolarize", run_depolarize),
        ("qubit_channel_kraus", run_qubit_channel_kraus),
        ("kron", run_kron),
        ("partial_trace", run_partial_trace),
        ("concurrence", run_concurrence),
        ("entanglement_of_formation", run_entanglement_of_formation),
        ("bures_distance", run_bures_distance),
        ("fidelity", run_fidelity),
        ("trace_distance", run_trace_distance),
        ("hermitian_eigen", run_hermitian_eigen),
        ("hermitian_eigenvalues", run_hermitian_eigenvalues),
        ("psd_sqrt", run_psd_sqrt),
        ("relative_entropy", run_relative_entropy),
        ("renyi_entropy", run_renyi_entropy),
        ("shannon_entropy", run_shannon_entropy),
        ("von_neumann_entropy", run_von_neumann_entropy),
        ("haar_state", run_haar_state),
        ("haar_unitary", run_haar_unitary),
        ("log_negativity", run_log_negativity),
        ("negativity", run_negativity),
        ("partial_transpose", run_partial_transpose),
        ("choi_from_kraus", run_choi_from_kraus),
        ("kraus_from_choi", run_kraus_from_choi),
        ("ptm_from_kraus", run_ptm_from_kraus),
        ("superoperator_from_kraus", run_superoperator_from_kraus),
        ("density_from_ket", run_density_from_ket),
        ("purity", run_purity),
    ];
}

#[test]
fn readme_sections_follow_task_order() {
    // Given the README, when scanned, then task sections appear in the documented order.
    let readme =
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
            .unwrap();
    let mut rest = readme.as_str();
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let (_, after) = rest.split_once(&format!("\n{heading}\n")).unwrap();
        rest = after;
    }
}

#[test]
fn readme_examples_run_and_print_results() {
    // Given README Rust examples, when run, then each prints the result that follows it,
    // and its code equals the tested copy in this file.
    let readme =
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
            .unwrap();
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/doc_examples.rs"),
    )
    .unwrap();
    let blocks: Vec<_> = readme
        .split("```rust\n")
        .skip(1)
        .map(|rest| rest.split_once("```").unwrap())
        .filter(|(code, _)| code.starts_with("use "))
        .collect();
    assert_eq!(blocks.len(), examples::ALL.len());
    let mut faults = Vec::new();
    for ((code, after), (key, run)) in blocks.iter().zip(examples::ALL) {
        let begin = format!("// BEGIN {key}\n");
        let end = format!("// END {key}\n");
        let body = source
            .split_once(&begin)
            .unwrap()
            .1
            .split_once(&end)
            .unwrap()
            .0;
        let body = body
            .trim()
            .lines()
            .map(str::trim)
            .collect::<Vec<_>>()
            .join("\n");
        let code = code
            .trim()
            .lines()
            .map(str::trim)
            .collect::<Vec<_>>()
            .join("\n");
        if body != code {
            faults.push(format!("CODE {key}"));
        }
        let shown = after
            .strip_prefix("\n\nPrinted result:\n\n```text\n")
            .unwrap()
            .split_once("```")
            .unwrap()
            .0;
        let printed = run();
        if printed.trim_end() != shown.trim_end() {
            faults.push(format!("ACTUAL {key}\n{printed}END"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn readme_index_covers_root_function_exports() {
    // Given root exports, when indexed, then every free function has output units and inputs.
    let readme =
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
            .unwrap();
    // Generated forms inherit the README section of their plain function.
    let generated: std::collections::BTreeSet<String> =
        std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated"))
            .unwrap()
            .flat_map(|entry| {
                std::fs::read_to_string(entry.unwrap().path())
                    .unwrap()
                    .lines()
                    .filter_map(|line| line.strip_prefix("pub fn "))
                    .filter_map(|rest| rest.split(['(', '<']).next())
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .collect();
    let mut count = 0;
    for line in
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"))
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("pub use "))
    {
        if let Some((_, names)) = line.split_once("::{") {
            for name in names.trim_end_matches("};").split(", ") {
                if !name.starts_with(char::is_lowercase) || generated.contains(name) {
                    continue;
                }
                let prefix = format!("- [`{name}`](#{name}): returns ");
                let row = readme.lines().find(|row| row.starts_with(&prefix)).unwrap();
                let row = row.strip_prefix(&prefix).unwrap();
                let (returns, inputs) = row.split_once("; inputs ").unwrap();
                assert!(
                    returns.contains("units")
                        || returns.contains("unitless")
                        || returns.contains("bits")
                );
                let (inputs, _) = inputs.split_once(" f64 error ").unwrap();
                assert_ne!(inputs.trim_end_matches('.').trim(), "");
                let heading = format!("\n### `{name}`\n");
                assert!(readme.contains(&heading), "{name}");
                for label in [
                    "- **In plain words:**",
                    "- **Call:**",
                    "- **Inputs:**",
                    "- **Result:**",
                    "- **Errors:**",
                    "- **Example:**",
                    "- **Method:**",
                ] {
                    let section = readme.split_once(&heading).unwrap().1;
                    let section = section.split("\n### ").next().unwrap();
                    let section = section.split("\n## ").next().unwrap();
                    assert!(section.contains(label), "{name}: {label}");
                }
                count += 1;
            }
        }
    }
    assert_eq!(count, 31);
    assert_eq!(
        readme.lines().filter(|row| row.starts_with("- [`")).count(),
        count
    );
}

#[test]
fn package_metadata_respects_discovery_limits() {
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/metadata.toml")
        .is_file()
    {
        println!("repository documentation absent from CARGO_MANIFEST_DIR");
        return;
    }
    // Given package metadata, when inspected, then discovery fields satisfy their size and syntax limits.
    assert!(env!("CARGO_PKG_DESCRIPTION").len() <= 200);
    let cargo = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
    )
    .unwrap();
    for (key, limit) in [("keywords = ", 5), ("categories = ", 5)] {
        let line = cargo.lines().find(|line| line.starts_with(key)).unwrap();
        let values: Vec<_> = line.split('"').skip(1).step_by(2).collect();
        assert!(!values.is_empty() && values.len() <= limit);
        for value in values {
            assert!(value.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'));
            if key.starts_with("categories") {
                assert!(["science", "mathematics", "no-std"].contains(&value));
            }
        }
    }
    let metadata = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/metadata.toml"),
    )
    .unwrap();
    let description = metadata.lines().next().unwrap().split('"').nth(1).unwrap();
    assert!(!description.is_empty() && description.len() <= 350);
    let topics = metadata
        .lines()
        .find(|line| line.starts_with("topics = "))
        .unwrap();
    let topics: Vec<_> = topics.split('"').skip(1).step_by(2).collect();
    assert!(!topics.is_empty() && topics.len() <= 20);
    for topic in topics {
        assert!(topic.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'));
    }
    let phrases = metadata.split_once("search_phrases = [").unwrap().1;
    assert!((10..=20).contains(&phrases.split('"').skip(1).step_by(2).count()));
}

#[test]
fn guide_pages_match_runnable_examples() {
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/guide")
        .is_dir()
    {
        println!("repository documentation absent from CARGO_MANIFEST_DIR");
        return;
    }
    // Given each guide, when checked, then its required sections and runnable example agree.
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/doc_examples.rs"),
    )
    .unwrap();
    for page in [
        "density-matrices-and-hermitian-eigenvalues",
        "kronecker-products-and-partial-traces",
        "partial-transpose-negativity-and-concurrence",
        "shannon-von-neumann-renyi-relative-entropy",
        "fidelity-trace-distance-and-bures-distance",
        "bloch-vectors-and-pauli-expectations",
        "qubit-channels-and-kraus-choi-representations",
        "haar-random-states-and-unitaries",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).unwrap();
        assert!(guide.lines().count() <= 70);
        for section in "Inputs Errors Accuracy Pitfalls Related".split_whitespace() {
            assert!(guide.contains(&format!("## {section}")));
        }
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1);
        let marker = format!("fn {}_block_1() {{\n", page.replace('-', "_"));
        let (_, tail) = source.split_once(&marker).unwrap();
        let (body, _) = tail.split_once("\n}").unwrap();
        let (documented, _) = blocks[0].split_once("```").unwrap();
        let documented = documented.trim().lines().map(str::trim);
        assert!(documented.eq(body.lines().map(str::trim)), "{page}");
    }
}

#[test]
fn density_matrices_and_hermitian_eigenvalues_block_1() {
    use ricemath_qinfo::{Complex, density_from_ket, hermitian_eigen, psd_sqrt, purity};
    let ket = [Complex::real(1.0_f64), Complex::zero()]; // Unitless |0>.
    let mut rho = [Complex::zero(); 4];
    density_from_ket(2, &ket, &mut rho).unwrap();
    let p = purity(2, &rho).unwrap();
    let mut values = [0.0; 2];
    let mut vectors = [Complex::zero(); 4];
    let mut work = [Complex::zero(); 8];
    hermitian_eigen(2, &rho, &mut values, &mut vectors, &mut work).unwrap();
    let mut root = [Complex::zero(); 4];
    psd_sqrt(2, &rho, &mut root, &mut work).unwrap();
    println!("rho={rho:?}, purity={p}, eigenvalues={values:?}, sqrt={root:?}");
}

#[test]
fn fidelity_trace_distance_and_bures_distance_block_1() {
    use ricemath_qinfo::{Complex, bures_distance, fidelity, trace_distance};
    let z = Complex::zero();
    let rho = [Complex::real(1.0_f64), z, z, z]; // Unitless |0><0|.
    let sigma = [z, z, z, Complex::real(1.0)]; // Unitless |1><1|.
    let mut work = [z; 16];
    let f = fidelity(2, &rho, &sigma, &mut work).unwrap();
    let t = trace_distance(2, &rho, &sigma, &mut work).unwrap();
    let b = bures_distance(2, &rho, &sigma, &mut work).unwrap();
    println!("squared Uhlmann fidelity={f}, trace distance={t}, Bures distance={b}");
}

#[test]
fn kronecker_products_and_partial_traces_block_1() {
    use ricemath_qinfo::{Complex, Subsystem, kron, partial_trace};
    let zero = Complex::zero();
    let a = [Complex::real(1.0_f64), zero, zero, zero]; // Unitless |0><0|.
    let b = [Complex::real(0.5), zero, zero, Complex::real(0.5)]; // I/2.
    let mut joint = [zero; 16];
    kron(2, &a, 2, &b, &mut joint).unwrap();
    let mut reduced = [zero; 4];
    partial_trace(2, 2, Subsystem::A, &joint, &mut reduced).unwrap();
    println!("joint={joint:?}, reduced A={reduced:?}");
}

#[test]
fn partial_transpose_negativity_and_concurrence_block_1() {
    use ricemath_qinfo::{Complex, Subsystem, concurrence, entanglement_of_formation};
    use ricemath_qinfo::{log_negativity, negativity, partial_transpose};
    let z = Complex::zero();
    let h = Complex::real(0.5_f64);
    let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h]; // Unitless Bell state.
    let mut pt = [z; 16];
    partial_transpose(2, 2, Subsystem::B, &rho, &mut pt).unwrap();
    let mut work = [z; 64];
    let n = negativity(2, 2, &rho, &mut work).unwrap();
    let log_n = log_negativity(2, 2, &rho, &mut work).unwrap();
    let c = concurrence(&rho, &mut work).unwrap();
    let e = entanglement_of_formation(&rho, &mut work).unwrap();
    println!("partial transpose={pt:?}, N={n}, log N={log_n} bits, C={c}, E={e} bits");
}

#[test]
fn shannon_von_neumann_renyi_relative_entropy_block_1() {
    use ricemath_qinfo::{Complex, relative_entropy, renyi_entropy};
    use ricemath_qinfo::{shannon_entropy, von_neumann_entropy};
    let weights = [0.5_f64, 0.5]; // Unitless probabilities.
    let z = Complex::zero();
    let rho = [Complex::real(0.5), z, z, Complex::real(0.5)]; // Unitless I/2, row-major.
    let mut work = [z; 12];
    let classical = shannon_entropy(&weights).unwrap();
    let quantum = von_neumann_entropy(2, &rho, &mut work).unwrap();
    let renyi = renyi_entropy(2, 2.0, &rho, &mut work).unwrap();
    let relative = relative_entropy(2, &rho, &rho, &mut work).unwrap();
    println!("Shannon={classical}, von Neumann={quantum}, Renyi={renyi}, relative={relative} bits");
}

#[test]
fn readme_and_guide_links_resolve_inside_repository() {
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/guide")
        .is_dir()
    {
        println!("repository documentation absent from CARGO_MANIFEST_DIR");
        return;
    }
    // Given README and all guides, when links are resolved, then every target exists in the repository.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            paths.push(path);
        }
    }
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap();
        for tail in text.split("](").skip(1) {
            let (target, _) = tail.split_once(')').unwrap();
            let file = target.split('#').next().unwrap();
            if file.starts_with("https://") {
                assert!(
                    file.starts_with("https://github.com/ricemath/ricemath-qinfo/")
                        || file.starts_with("https://justanyone.com")
                        || file.starts_with("https://pkg.go.dev/"),
                    "{target}"
                );
                continue;
            }
            let resolved = if file.is_empty() {
                path.clone()
            } else {
                path.parent().unwrap().join(file)
            };
            let resolved = resolved.canonicalize().unwrap_or_else(|error| {
                panic!("{}: {target}: {error}", path.display());
            });
            assert!(resolved.starts_with(root), "{}: {target}", path.display());
        }
    }
}

#[test]
fn guide_index_covers_readme_tasks_and_question_map() {
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/guide")
        .is_dir()
    {
        println!("repository documentation absent from CARGO_MANIFEST_DIR");
        return;
    }
    // Given README task groups, when the index is read, then each has a page and question mapping.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let (_, questions) = index.split_once("## Which function do I need?").unwrap();
    let readme =
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
            .unwrap();
    let tasks = readme.split_once("Task guides:").unwrap().1;
    let tasks = tasks.split_once("\nAll 31 free functions").unwrap().0;
    for task in tasks.lines().filter(|line| line.starts_with("- [")) {
        let (_, tail) = task
            .split_once("](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/guide/")
            .unwrap();
        let (page, _) = tail.split_once(')').unwrap();
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(index.contains(&format!("]({page})")), "{page}");
        assert!(questions.contains(&format!("]({page})")), "{page}");
    }
}

#[test]
fn bloch_vectors_and_pauli_expectations_block_1() {
    use ricemath_qinfo::{Complex, Pauli, bloch_vector, density_from_bloch, pauli_expectation};
    let r = [0.0_f64, 1.0, 0.0]; // The +Y qubit state, not spherical angles.
    let mut rho = [Complex::zero(); 4];
    density_from_bloch(r, &mut rho).unwrap();
    let recovered = bloch_vector(&rho).unwrap();
    let y = pauli_expectation(&[Pauli::Y], &rho).unwrap();
    assert_eq!(recovered.map(f64::to_bits), r.map(f64::to_bits));
    assert_eq!(y.to_bits(), 1.0_f64.to_bits());
    println!("rho={rho:?}, Bloch vector={recovered:?}, Y expectation={y}");
}

#[test]
fn qubit_channels_and_kraus_choi_representations_block_1() {
    use ricemath_qinfo::{Complex, QubitChannel, apply_kraus, choi_from_kraus, depolarize};
    use ricemath_qinfo::{kraus_from_choi, ptm_from_kraus};
    use ricemath_qinfo::{qubit_channel_kraus, superoperator_from_kraus};
    let z = Complex::zero();
    let rho = [Complex::real(1.0_f64), z, z, z]; // |0><0|.
    let mut kraus = [z; 16];
    let n = qubit_channel_kraus(QubitChannel::Depolarizing, 0.5, &mut kraus).unwrap();
    let mut out = [z; 4];
    let mut work = [z; 32];
    apply_kraus(2, &kraus[..4 * n], &rho, &mut out, &mut work).unwrap();
    let mut direct = [z; 4];
    depolarize(2, 0.5, &rho, &mut direct).unwrap();
    let bound = 32.0 * f64::EPSILON;
    assert!(out.iter().zip(direct).all(|(a, b)| (*a - b).abs() <= bound));
    let mut choi = [z; 16];
    choi_from_kraus(2, &kraus[..4 * n], &mut choi).unwrap();
    let mut superoperator = [z; 16];
    superoperator_from_kraus(2, &kraus[..4 * n], &mut superoperator).unwrap();
    let mut ptm = [0.0; 16];
    ptm_from_kraus(1, &kraus[..4 * n], &mut ptm, &mut work).unwrap();
    let mut recovered = [z; 16];
    let count = kraus_from_choi(2, &choi, &mut recovered, &mut work).unwrap();
    println!("output={out:?}, PTM={ptm:?}, recovered Kraus count={count}");
}

#[test]
fn haar_random_states_and_unitaries_block_1() {
    use ricemath_qinfo::{Complex, density_from_ket, haar_state, haar_unitary};
    // Fixed samples demonstrate storage, not a source of randomness.
    let state_samples = [1.0_f64, 0.0, 0.0, 1.0];
    let mut ket = [Complex::zero(); 2];
    haar_state(2, &state_samples, &mut ket).unwrap();
    let mut rho = [Complex::zero(); 4];
    density_from_ket(2, &ket, &mut rho).unwrap();
    let matrix_samples = [1.0_f64, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let mut unitary = [Complex::zero(); 4];
    haar_unitary(2, &matrix_samples, &mut unitary).unwrap();
    let norm_squared: f64 = ket.iter().map(|z| z.norm_sqr()).sum();
    assert!((norm_squared - 1.0).abs() <= 32.0 * f64::EPSILON);
    println!("ket={ket:?}, density={rho:?}, unitary={unitary:?}");
}

#[test]
fn worked_examples_page_results_match_runnable_rust_examples() {
    // Given the worked examples page, when checked, then displayed results match the tested Rust examples.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !path.is_file() {
        println!("docs/pages/examples.md is absent (unpacked crate file): page check skipped");
        return;
    }
    let page = std::fs::read_to_string(path).unwrap();
    assert!(examples::run_quick1().starts_with("pure: 1\n"));
    assert_eq!(examples::run_shannon_entropy(), "1.5 bits\n");
    let zero = [
        ricemath_qinfo::Complex::real(1.0_f64),
        ricemath_qinfo::Complex::zero(),
        ricemath_qinfo::Complex::zero(),
        ricemath_qinfo::Complex::zero(),
    ];
    let one = [
        ricemath_qinfo::Complex::zero(),
        ricemath_qinfo::Complex::zero(),
        ricemath_qinfo::Complex::zero(),
        ricemath_qinfo::Complex::real(1.0),
    ];
    let mut work = [ricemath_qinfo::Complex::zero(); 64];
    assert_eq!(
        ricemath_qinfo::trace_distance(2, &zero, &one, &mut work).unwrap(),
        1.0
    );
    let expected = [
        ("Check whether a qubit is pure", "1"),
        ("Measure uncertainty across three outcomes", "1.5 bits"),
        ("Compare two possible qubit states", "1"),
    ];
    for (heading, result) in expected {
        let section = page.split_once(&format!("## {heading}\n")).unwrap().1;
        assert!(
            section.contains(&format!("```text\n{result}\n```")),
            "{heading}"
        );
        assert!(
            section.contains("```rust\n") && section.contains("```python\n"),
            "{heading}"
        );
    }
}
