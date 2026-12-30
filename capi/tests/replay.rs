//! Replay every fixture through the C boundary, including error details.
use ricemath_qinfo::{Complex, Error, Float, Pauli, QubitChannel, Subsystem};
use ricemath_qinfo_capi::{self as c, RmQinfoErrorDetail};

#[cfg(test)]
mod common {
    use super::*;
    pub(super) struct Row<'a, T> {
        pub(super) variant: &'a str,
        pub(super) error: &'a str,
        pub(super) ints: Vec<usize>,
        pub(super) args: Vec<T>,
    }

    impl<T: Float> Row<'_, T> {
        pub(super) fn dim(&self, n: usize) -> usize {
            self.ints.get(n).copied().unwrap_or(0)
        }
        pub(super) fn arg(&self, n: usize) -> T {
            self.args.get(n).copied().unwrap()
        }
        pub(super) fn split(&self, n: usize) -> (&[T], &[T]) {
            self.args.split_at(n.min(self.args.len()))
        }
        pub(super) fn sub(&self) -> Subsystem {
            match self.variant {
                "A" => Subsystem::A,
                "B" => Subsystem::B,
                _ => panic!("bad subsystem"),
            }
        }
    }

    pub(super) fn cm<T: Float>(a: &[T]) -> Vec<Complex<T>> {
        a.chunks_exact(2)
            .map(|z| Complex::new(z[0], z[1]))
            .collect()
    }

    pub(super) trait Bits {
        fn bits(&self) -> Vec<u64>;
    }
    impl Bits for f64 {
        fn bits(&self) -> Vec<u64> {
            vec![self.to_bits()]
        }
    }
    impl Bits for f32 {
        fn bits(&self) -> Vec<u64> {
            vec![u64::from(self.to_bits())]
        }
    }
    impl<T: Bits> Bits for Complex<T> {
        fn bits(&self) -> Vec<u64> {
            self.re.bits().into_iter().chain(self.im.bits()).collect()
        }
    }
    impl Bits for usize {
        fn bits(&self) -> Vec<u64> {
            vec![u64::try_from(*self).unwrap()]
        }
    }
    impl<T: Bits, const N: usize> Bits for [T; N] {
        fn bits(&self) -> Vec<u64> {
            self.iter().flat_map(Bits::bits).collect()
        }
    }
    pub(super) fn paulis(v: &str) -> (Vec<Pauli>, Vec<i32>) {
        if v == "-" {
            return (Vec::new(), Vec::new());
        }
        v.chars()
            .map(|p| match p {
                'I' => (Pauli::I, c::RM_QINFO_PAULI_I),
                'X' => (Pauli::X, c::RM_QINFO_PAULI_X),
                'Y' => (Pauli::Y, c::RM_QINFO_PAULI_Y),
                'Z' => (Pauli::Z, c::RM_QINFO_PAULI_Z),
                _ => panic!("bad Pauli"),
            })
            .unzip()
    }
    pub(super) fn channel(v: &str) -> (QubitChannel, i32) {
        match v {
            "BitFlip" => (QubitChannel::BitFlip, c::RM_QINFO_CHANNEL_BIT_FLIP),
            "PhaseFlip" => (QubitChannel::PhaseFlip, c::RM_QINFO_CHANNEL_PHASE_FLIP),
            "BitPhaseFlip" => (
                QubitChannel::BitPhaseFlip,
                c::RM_QINFO_CHANNEL_BIT_PHASE_FLIP,
            ),
            "Depolarizing" => (QubitChannel::Depolarizing, c::RM_QINFO_CHANNEL_DEPOLARIZING),
            "AmplitudeDamping" => (
                QubitChannel::AmplitudeDamping,
                c::RM_QINFO_CHANNEL_AMPLITUDE_DAMPING,
            ),
            "PhaseDamping" => (
                QubitChannel::PhaseDamping,
                c::RM_QINFO_CHANNEL_PHASE_DAMPING,
            ),
            _ => panic!("bad channel"),
        }
    }
    pub(super) struct Pair<T> {
        pub(super) core: Vec<T>,
        pub(super) c: Vec<T>,
    }
    impl<T: Clone + Bits> Pair<T> {
        pub(super) fn new(n: usize, marker: T) -> Self {
            Self {
                core: vec![marker.clone(); n],
                c: vec![marker; n],
            }
        }
        pub(super) fn same(&self) -> bool {
            self.core
                .iter()
                .zip(&self.c)
                .all(|(a, b)| a.bits() == b.bits())
        }
    }

    pub(super) fn make_detail(filled: bool) -> RmQinfoErrorDetail {
        let n = u8::from(filled) * 90;
        RmQinfoErrorDetail {
            code: i32::from(n),
            set: u32::from(n),
            expected: u64::from(n),
            found: u64::from(n),
            index: u64::from(n),
            expected_value: f64::from(n),
            found_value: f64::from(n),
            field: [if filled { 90 } else { 0 }; 32],
            reason: [if filled { 90 } else { 0 }; 128],
        }
    }
    pub(super) fn same_detail(a: &RmQinfoErrorDetail, b: &RmQinfoErrorDetail) -> bool {
        (
            a.code,
            a.set,
            a.expected,
            a.found,
            a.index,
            a.expected_value.to_bits(),
            a.found_value.to_bits(),
            a.field,
            a.reason,
        ) == (
            b.code,
            b.set,
            b.expected,
            b.found,
            b.index,
            b.expected_value.to_bits(),
            b.found_value.to_bits(),
            b.field,
            b.reason,
        )
    }

    pub(super) fn check<T: Bits>(
        outcome: &Result<T, Error>,
        code: i32,
        result: &T,
        marker: &T,
        names: &[&str],
        error: &str,
    ) -> Vec<&'static str> {
        let mut differences = Vec::new();
        match outcome {
            Ok(value) => {
                if code != 0 {
                    differences.push("success code");
                }
                if result.bits() != value.bits() {
                    differences.push("result bits");
                }
                if error != "-" {
                    differences.push("expected fixture error");
                }
            }
            Err(e) => {
                if code != c::error_code(e, names) {
                    differences.push("error code");
                }
                if result.bits() != marker.bits() {
                    differences.push("result marker");
                }
                let expected = if let Some(name) = error.strip_prefix("InvalidInput:") {
                    1 + 256
                        * i32::try_from(names.iter().position(|n| *n == name).unwrap() + 1).unwrap()
                } else if error == "NoValue" {
                    2
                } else {
                    0
                };
                if code != expected {
                    differences.push("fixture error code");
                }
            }
        }
        differences
    }
}
use common::*;

// Each shape supplies both calls and the C argument-name positions, including length arguments.
#[rustfmt::skip]
macro_rules! replay {
    (|$r:ident| {$($table:tt)*}) => {
        replay!(@module f64s, f64, f64::from_bits(0x7ff8_dead_beef_0001),
                "values.tsv", include_str!("../../tests/fixtures/values.tsv"), $r, {$($table)*});
        replay!(@module f32s, f32, f32::from_bits(0x7fc0_dead),
                "values_f32.tsv", include_str!("../../tests/fixtures/values_f32.tsv"), $r, {$($table)*});
    };
    (@module $module:ident, $t:ty, $marker:expr, $file:literal, $text:expr, $r:ident,
     {$($m:ident::$f:ident, $c64:ident, $c32:ident, $counts:expr, ($($shape:tt)*) -> $res:ident;)*}) => {
        mod $module {
            use super::*;
            $(fn $f($r: &Row<'_, $t>) -> (bool, Vec<&'static str>) {
                let marker: $t = $marker;
                let mut differences = Vec::new();
                for null_detail in [false, true] {
                    replay!(@args $t, $module, $m::$f, $c64, $c32, $res, $r, marker,
                            null_detail, differences, [] [] [] [] $($shape)*);
                }
                (false, differences)
            })*
            #[test]
            fn fixtures() {
                let start = std::time::Instant::now();
                let mut lines = $text.lines().filter(|l| !l.starts_with('#'));
                let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
                let col = |name| columns.iter().position(|c| *c == name).unwrap();
                let mut counts = std::collections::BTreeMap::new();
                let mut differences = Vec::new();
                for line in lines {
                    let fields: Vec<_> = line.split('\t').collect();
                    let function = fields[col("function")];
                    assert!(matches!(function, $(stringify!($f))|*), "uncovered function: {function}");
                    let ints = fields[col("ints")];
                    let args = fields[col("args")];
                    let $r = Row {
                        variant: fields[col("variant")], error: fields[col("error")],
                        ints: if ints == "-" { vec![] } else { ints.split(';').map(|n| usize::try_from(n.parse::<u64>().unwrap()).unwrap_or(usize::MAX)).collect() },
                        args: if args == "-" { vec![] } else { args.split(';').map(|n| <$t as Float>::from_f64(n.parse::<f64>().unwrap())).collect() },
                    };
                    let (is_error, failures) = match function {
                        $(stringify!($f) => $f(&$r),)* _ => unreachable!(),
                    };
                    let count = counts.entry(function).or_insert((0, 0));
                    count.0 += 1;
                    count.1 += usize::from(is_error);
                    for failure in failures {
                        differences.push(format!("{} {function} {} ints={ints}: {failure}", $file, fields[col("case")]));
                    }
                }
                $(assert_eq!(counts.get(stringify!($f)), Some(&$counts), "{} {} counts", $file, stringify!($f));)*
                assert_eq!(counts.len(), 31);
                let total = counts.values().fold((0,0), |a,b| (a.0+b.0,a.1+b.1));
                println!("{}: {} replayed rows, {} error rows, {:?}; {counts:?}", $file, total.0, total.1, start.elapsed());
                assert_eq!(total, (505, 94));
                assert!(differences.is_empty(), "{} differences:\n{}", differences.len(), differences.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
            }
        }
    };
    (@c f64s, $c64:ident, $c32:ident) => { c::$c64 };
    (@c f32s, $c64:ident, $c32:ident) => { c::$c32 };
    (@marker count, $marker:ident) => { usize::MAX };
    (@marker vec3, $marker:ident) => { [$marker; 3] };
    (@marker $res:ident, $marker:ident) => { $marker };
    (@scalar count, $n:ident, $marker:ident) => { let mut $n = usize::MAX; };
    (@scalar vec3, $n:ident, $marker:ident) => { let mut $n = [$marker; 3]; };
    (@scalar unit, $n:ident, $marker:ident) => { let $n = $marker; };
    (@scalar value, $n:ident, $marker:ident) => { let mut $n = $marker; };
    (@names unit, [$($names:tt)*]) => { &[$($names)*] };
    (@names count, [$($names:tt)*]) => { &[$($names)* "result"] };
    (@names vec3, [$($names:tt)*]) => { &[$($names)* "result"] };
    (@names value, [$($names:tt)*]) => { &[$($names)* "result"] };
    (@result unit, $v:expr, $marker:ident) => { $v.map(|()| $marker) };
    (@result $res:ident, $v:expr, $marker:ident) => { $v };
    (@args $t:ty, $module:ident, $m:ident::$f:ident, $c64:ident, $c32:ident, $res:ident,
     $r:ident, $marker:ident, $null:ident, $diff:ident, [$($core:tt)*] [$($c:tt)*] [$($names:tt)*] [$($same:tt)*]) => {
        let core = replay!(@result $res, ricemath_qinfo::$m::$f($($core)*), $marker);
        replay!(@scalar $res, result, $marker);
        let mut detail = make_detail(true);
        let pointer = if $null { core::ptr::null_mut() } else { &raw mut detail };
        let code = replay!(@invoke $res, $module, $c64, $c32, [$($c)*], result, pointer);
        let names = replay!(@names $res, [$($names)*]);
        $diff.extend(check(&core, code, &result, &replay!(@marker $res, $marker), names, $r.error));
        if !$null {
            let expected = core.as_ref().err().map_or_else(|| make_detail(false), |e| c::fault_of(e, names).detail());
            if !same_detail(&detail, &expected) { $diff.push("detail"); }
        }
        if core.is_ok() {
            if !(true $($same)*) { $diff.push("output bits"); }
            return (false, $diff);
        }
        if $null { return (true, $diff); }
    };
    (@invoke unit, $module:ident, $c64:ident, $c32:ident, [$($args:tt)*], $result:ident, $detail:ident) => {{
        // SAFETY: each pointer comes from a live, aligned Vec with its actual length; all writes use distinct storage.
        unsafe { replay!(@c $module, $c64, $c32)($($args)* $detail) }
    }};
    (@invoke count, $($tail:tt)*) => { replay!(@invoke value, $($tail)*) };
    (@invoke vec3, $module:ident, $c64:ident, $c32:ident, [$($args:tt)*], $result:ident, $detail:ident) => {{
        // SAFETY: live disjoint inputs and writable three-element result and detail.
        unsafe { replay!(@c $module, $c64, $c32)($($args)* $result.as_mut_ptr(), $detail) }
    }};
    (@invoke value, $module:ident, $c64:ident, $c32:ident, [$($args:tt)*], $result:ident, $detail:ident) => {{
        // SAFETY: the Vecs and scalar/detail outputs are live, writable where needed, and disjoint.
        unsafe { replay!(@c $module, $c64, $c32)($($args)* &raw mut $result, $detail) }
    }};
    (@args $t:ty, $module:ident, $m:ident::$f:ident, $c64:ident, $c32:ident, $res:ident,
     $r:ident, $marker:ident, $null:ident, $diff:ident, [$($core:tt)*] [$($c:tt)*] [$($names:tt)*] [$($same:tt)*]
     $kind:ident $name:ident = $expr:expr $(, $($rest:tt)*)?) => {
        replay!(@arg $kind, $name, $expr, $t, $module, $m::$f, $c64, $c32, $res,
                $r, $marker, $null, $diff, [$($core)*] [$($c)*] [$($names)*] [$($same)*] [$($($rest)*)?]);
    };
    (@arg dim, $n:ident, $e:expr, $t:ty, $module:ident, $m:ident::$f:ident, $c64:ident, $c32:ident, $res:ident,
     $r:ident, $marker:ident, $null:ident, $diff:ident, [$($core:tt)*] [$($c:tt)*] [$($names:tt)*] [$($same:tt)*] [$($rest:tt)*]) => {
        let $n = $e;
        replay!(@args $t,$module,$m::$f,$c64,$c32,$res,$r,$marker,$null,$diff,[$($core)* $n,] [$($c)* $n,] [$($names)* stringify!($n),] [$($same)*] $($rest)*);
    };
    (@arg real, $n:ident, $e:expr, $($tail:tt)*) => { replay!(@arg dim, $n, $e, $($tail)*); };
    (@arg sub, $n:ident, $e:expr, $t:ty, $module:ident, $m:ident::$f:ident, $c64:ident, $c32:ident, $res:ident,
     $r:ident, $marker:ident, $null:ident, $diff:ident, [$($core:tt)*] [$($c:tt)*] [$($names:tt)*] [$($same:tt)*] [$($rest:tt)*]) => {
        let $n = $e;
        replay!(@args $t,$module,$m::$f,$c64,$c32,$res,$r,$marker,$null,$diff,[$($core)* $n,] [$($c)* match $n { Subsystem::A => c::RM_QINFO_SUBSYSTEM_A, Subsystem::B => c::RM_QINFO_SUBSYSTEM_B },] [$($names)* stringify!($n),] [$($same)*] $($rest)*);
    };
    (@arg channel, $n:ident, $e:expr, $t:ty, $module:ident, $m:ident::$f:ident, $c64:ident, $c32:ident, $res:ident,
     $r:ident, $marker:ident, $null:ident, $diff:ident, [$($core:tt)*] [$($c:tt)*] [$($names:tt)*] [$($same:tt)*] [$($rest:tt)*]) => {
        let $n = $e;
        replay!(@args $t,$module,$m::$f,$c64,$c32,$res,$r,$marker,$null,$diff,[$($core)* $n.0,] [$($c)* $n.1,] [$($names)* stringify!($n),] [$($same)*] $($rest)*);
    };
    (@arg vec3, $n:ident, $e:expr, $t:ty, $module:ident, $m:ident::$f:ident, $c64:ident, $c32:ident, $res:ident,
     $r:ident, $marker:ident, $null:ident, $diff:ident, [$($core:tt)*] [$($c:tt)*] [$($names:tt)*] [$($same:tt)*] [$($rest:tt)*]) => {
        let $n = $e;
        replay!(@args $t,$module,$m::$f,$c64,$c32,$res,$r,$marker,$null,$diff,[$($core)* $n,] [$($c)* $n.as_ptr(),] [$($names)* "r",] [$($same)*] $($rest)*);
    };
    (@arg $kind:ident, $n:ident, $e:expr, $t:ty, $module:ident, $m:ident::$f:ident, $c64:ident, $c32:ident, $res:ident,
     $r:ident, $marker:ident, $null:ident, $diff:ident, [$($core:tt)*] [$($c:tt)*] [$($names:tt)*] [$($same:tt)*] [$($rest:tt)*]) => {
        replay!(@buffer $kind, $n, $e, $t, $marker);
        replay!(@args $t,$module,$m::$f,$c64,$c32,$res,$r,$marker,$null,$diff,
            [$($core)* replay!(@core $kind,$n),] [$($c)* replay!(@ptr $kind,$n), replay!(@len $kind,$n),]
            [$($names)* stringify!($n), concat!(stringify!($n), "_len"),] [$($same)* && replay!(@same $kind,$n)] $($rest)*);
    };
    (@buffer paulis, $n:ident, $e:expr, $t:ty, $marker:ident) => { let $n = $e; };
    (@buffer cin, $n:ident, $e:expr, $t:ty, $marker:ident) => { let $n = cm($e); };
    (@buffer rin, $n:ident, $e:expr, $t:ty, $marker:ident) => { let $n = $e; };
    (@buffer cout, $n:ident, $e:expr, $t:ty, $marker:ident) => { let mut $n = Pair::new($e, Complex::new($marker, $marker)); };
    (@buffer rout, $n:ident, $e:expr, $t:ty, $marker:ident) => { let mut $n = Pair::new($e, $marker); };
    (@core paulis,$n:ident) => { &$n.0 };
    (@core cin,$n:ident) => { &$n }; (@core rin,$n:ident) => { $n };
    (@core $kind:ident,$n:ident) => { &mut $n.core };
    (@ptr paulis,$n:ident) => { $n.1.as_ptr() };
    (@ptr cin,$n:ident) => { $n.as_ptr() }; (@ptr rin,$n:ident) => { $n.as_ptr() };
    (@ptr $kind:ident,$n:ident) => { $n.c.as_mut_ptr() };
    (@len paulis,$n:ident) => { $n.1.len() };
    (@len cin,$n:ident) => { $n.len() }; (@len rin,$n:ident) => { $n.len() };
    (@len $kind:ident,$n:ident) => { $n.c.len() };
    (@same paulis,$n:ident) => { true };
    (@same cin,$n:ident) => { true }; (@same rin,$n:ident) => { true };
    (@same $kind:ident,$n:ident) => { $n.same() };
}

replay!(|r| {
    eigen::hermitian_eigenvalues, rm_qinfo_hermitian_eigenvalues, rm_qinfo_hermitian_eigenvalues_f32, (24,4),
        (dim d = r.dim(0), cin a = &r.args, rout values = d, cout work = d*d) -> unit;
    eigen::hermitian_eigen, rm_qinfo_hermitian_eigen, rm_qinfo_hermitian_eigen_f32, (24,4),
        (dim d = r.dim(0), cin a = &r.args, rout values = d, cout vectors = d*d, cout work = d*d) -> unit;
    eigen::psd_sqrt, rm_qinfo_psd_sqrt, rm_qinfo_psd_sqrt_f32, (16,3),
        (dim d = r.dim(0), cin a = &r.args, cout out = d*d, cout work = 2*d*d) -> unit;
    state::density_from_ket, rm_qinfo_density_from_ket, rm_qinfo_density_from_ket_f32, (10,3),
        (dim d = r.dim(0), cin ket = &r.args, cout out = d*d) -> unit;
    state::purity, rm_qinfo_purity, rm_qinfo_purity_f32, (13,3),
        (dim d = r.dim(0), cin rho = &r.args) -> value;
    composite::kron, rm_qinfo_kron, rm_qinfo_kron_f32, (9,3),
        (dim da = r.dim(0), cin a = r.split(2*da*da).0, dim db = r.dim(1), cin b = r.split(2*da*da).1, cout out = (da*db)*(da*db)) -> unit;
    composite::partial_trace, rm_qinfo_partial_trace, rm_qinfo_partial_trace_f32, (21,3),
        (dim da = r.dim(0), dim db = r.dim(1), sub keep = r.sub(), cin rho = &r.args, cout out = if keep == Subsystem::A { da*da } else { db*db }) -> unit;
    ppt::partial_transpose, rm_qinfo_partial_transpose, rm_qinfo_partial_transpose_f32, (21,3),
        (dim da = r.dim(0), dim db = r.dim(1), sub which = r.sub(), cin rho = &r.args, cout out = (da*db)*(da*db)) -> unit;
    ppt::negativity, rm_qinfo_negativity, rm_qinfo_negativity_f32, (13,2),
        (dim da = r.dim(0), dim db = r.dim(1), cin rho = &r.args, cout work = 2*(da*db)*(da*db)) -> value;
    ppt::log_negativity, rm_qinfo_log_negativity, rm_qinfo_log_negativity_f32, (13,2),
        (dim da = r.dim(0), dim db = r.dim(1), cin rho = &r.args, cout work = 2*(da*db)*(da*db)) -> value;
    entropy::shannon_entropy, rm_qinfo_shannon_entropy, rm_qinfo_shannon_entropy_f32, (10,3),
        (rin p = r.args.as_slice()) -> value;
    entropy::von_neumann_entropy, rm_qinfo_von_neumann_entropy, rm_qinfo_von_neumann_entropy_f32, (13,3),
        (dim d = r.dim(0), cin rho = &r.args, cout work = d*d) -> value;
    entropy::renyi_entropy, rm_qinfo_renyi_entropy, rm_qinfo_renyi_entropy_f32, (67,7),
        (dim d = r.dim(0), real alpha = r.args.first().copied().unwrap_or(0.0), cin rho = r.split(1).1, cout work = d*d) -> value;
    entropy::relative_entropy, rm_qinfo_relative_entropy, rm_qinfo_relative_entropy_f32, (10,4),
        (dim d = r.dim(0), cin rho = r.split(2*d*d).0, cin sigma = r.split(2*d*d).1, cout work = 3*d*d) -> value;
    distance::fidelity, rm_qinfo_fidelity, rm_qinfo_fidelity_f32, (15,4),
        (dim d = r.dim(0), cin rho = r.split(2*d*d).0, cin sigma = r.split(2*d*d).1, cout work = 4*d*d) -> value;
    distance::trace_distance, rm_qinfo_trace_distance, rm_qinfo_trace_distance_f32, (14,3),
        (dim d = r.dim(0), cin rho = r.split(2*d*d).0, cin sigma = r.split(2*d*d).1, cout work = 2*d*d) -> value;
    distance::bures_distance, rm_qinfo_bures_distance, rm_qinfo_bures_distance_f32, (13,2),
        (dim d = r.dim(0), cin rho = r.split(2*d*d).0, cin sigma = r.split(2*d*d).1, cout work = 4*d*d) -> value;
    concurrence::concurrence, rm_qinfo_concurrence, rm_qinfo_concurrence_f32, (19,3),
        (cin rho = &r.args, cout work = 64) -> value;
    concurrence::entanglement_of_formation, rm_qinfo_entanglement_of_formation, rm_qinfo_entanglement_of_formation_f32, (19,3),
        (cin rho = &r.args, cout work = 64) -> value;
    bloch::bloch_vector, rm_qinfo_bloch_vector, rm_qinfo_bloch_vector_f32, (10,2),
        (cin rho = &r.args) -> vec3;
    bloch::density_from_bloch, rm_qinfo_density_from_bloch, rm_qinfo_density_from_bloch_f32, (8,1),
        (vec3 vector = [r.arg(0), r.arg(1), r.arg(2)], cout out = 4) -> unit;
    bloch::pauli_expectation, rm_qinfo_pauli_expectation, rm_qinfo_pauli_expectation_f32, (21,3),
        (paulis paulis = paulis(r.variant), cin rho = &r.args) -> value;
    channel::qubit_channel_kraus, rm_qinfo_qubit_channel_kraus, rm_qinfo_qubit_channel_kraus_f32, (39,3),
        (channel channel = channel(r.variant), real p = r.arg(0), cout out = 16) -> count;
    channel::apply_kraus, rm_qinfo_apply_kraus, rm_qinfo_apply_kraus_f32, (12,3),
        (dim d = r.dim(0), cin kraus = r.split(r.args.len().saturating_sub(2*d*d)).0, cin rho = r.split(r.args.len().saturating_sub(2*d*d)).1, cout out = d*d, cout work = d*d) -> unit;
    channel::depolarize, rm_qinfo_depolarize, rm_qinfo_depolarize_f32, (12,2),
        (dim d = r.dim(0), real p = r.arg(0), cin rho = r.split(1).1, cout out = d*d) -> unit;
    represent::choi_from_kraus, rm_qinfo_choi_from_kraus, rm_qinfo_choi_from_kraus_f32, (12,3),
        (dim d = r.dim(0), cin kraus = &r.args, cout out = d*d*d*d) -> unit;
    represent::superoperator_from_kraus, rm_qinfo_superoperator_from_kraus, rm_qinfo_superoperator_from_kraus_f32, (12,3),
        (dim d = r.dim(0), cin kraus = &r.args, cout out = d*d*d*d) -> unit;
    represent::ptm_from_kraus, rm_qinfo_ptm_from_kraus, rm_qinfo_ptm_from_kraus_f32, (11,3),
        (dim n_qubits = r.dim(0), cin kraus = &r.args, rout out = if n_qubits < 8 { 1 << (4*n_qubits) } else { 1 }, cout work = if n_qubits < 8 { 3*(1 << (2*n_qubits)) } else { 3 }) -> unit;
    represent::kraus_from_choi, rm_qinfo_kraus_from_choi, rm_qinfo_kraus_from_choi_f32, (9,3),
        (dim d = r.dim(0), cin choi = &r.args, cout out = d*d*d*d, cout work = 2*d*d*d*d) -> count;
    haar::haar_state, rm_qinfo_haar_state, rm_qinfo_haar_state_f32, (7,3),
        (dim d = r.dim(0), rin normals = r.args.as_slice(), cout out = d) -> unit;
    haar::haar_unitary, rm_qinfo_haar_unitary, rm_qinfo_haar_unitary_f32, (8,3),
        (dim d = r.dim(0), rin normals = r.args.as_slice(), cout out = d*d) -> unit;
});
