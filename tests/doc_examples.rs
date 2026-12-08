//! Runnable README and guide examples, with package discovery checks.

#[cfg(test)]
mod common;

#[test]
fn readme_sections_follow_task_order() {
    // Given the README, when scanned, then task sections appear in the documented order.
    let readme = include_str!("../README.md");
    let mut rest = readme;
    for heading in [
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Function index",
        "## Errors and input rules",
        "## Number types and features",
        "## Accuracy and validation",
        "## Other languages",
        "## Citations and licence",
    ] {
        let (_, after) = rest.split_once(heading).unwrap();
        rest = after;
    }
}

#[test]
fn readme_quick_start_block_1() {
    use ricemath_qinfo::{Complex, density_from_ket, purity};
    let ket = [Complex::real(1.0_f64), Complex::zero()];
    let mut rho = [Complex::zero(); 4];
    density_from_ket(2, &ket, &mut rho).unwrap();
    let p = purity(2, &rho).unwrap();
    assert_eq!(p.to_bits(), 1.0_f64.to_bits());
    let mut mixed = [Complex::zero(); 4];
    ricemath_qinfo::depolarize(2, 1.0, &rho, &mut mixed).unwrap();
    let mixed_purity = purity(2, &mixed).unwrap();
    assert_eq!(mixed_purity.to_bits(), 0.5_f64.to_bits());
}

#[test]
fn readme_rust_blocks_match_runnable_tests() {
    // Given README Rust blocks, when compared with test bodies, then none is untested or stale.
    let blocks: Vec<_> = include_str!("../README.md")
        .split("```rust\n")
        .skip(1)
        .map(|rest| rest.split_once("```").unwrap().0.trim())
        .collect();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].lines().count(), 10);
    let body = include_str!("doc_examples.rs")
        .split_once("fn readme_quick_start_block_1() {\n")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    assert_eq!(blocks[0], body);
}

#[test]
fn readme_index_covers_root_function_exports() {
    // Given root exports, when indexed, then every free function has output units and inputs.
    let readme = include_str!("../README.md");
    let mut count = 0;
    for line in include_str!("../src/lib.rs")
        .lines()
        .filter(|line| line.starts_with("pub use "))
    {
        if let Some((_, names)) = line.split_once("::{") {
            for name in names.trim_end_matches("};").split(", ") {
                if !name.starts_with(char::is_lowercase) {
                    continue;
                }
                let prefix = format!("| `{name}` |");
                let row = readme.lines().find(|row| row.starts_with(&prefix)).unwrap();
                let cells: Vec<_> = row.split(" | ").collect();
                assert!(
                    cells[1].contains("units")
                        || cells[1].contains("unitless")
                        || cells[1].contains("bits")
                );
                assert_ne!(cells[2].trim(), "");
                count += 1;
            }
        }
    }
    assert_eq!(count, 31);
    assert_eq!(
        readme.lines().filter(|row| row.starts_with("| `")).count(),
        count
    );
}

#[test]
fn package_metadata_respects_discovery_limits() {
    // Given package metadata, when inspected, then discovery fields satisfy their size and syntax limits.
    assert!(env!("CARGO_PKG_DESCRIPTION").len() <= 200);
    let cargo = include_str!("../Cargo.toml");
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
    let metadata = include_str!("../docs/metadata.toml");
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
    // Given each guide, when checked, then its required sections and runnable example agree.
    let source = include_str!("doc_examples.rs");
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
    // Given README task groups, when the index is read, then each has a page and question mapping.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let (_, questions) = index.split_once("## Which function do I need?").unwrap();
    let readme = include_str!("../README.md");
    let tasks = readme.split_once("## What you can calculate").unwrap().1;
    let tasks = tasks.split_once("\n## ").unwrap().0;
    for task in tasks.lines().filter(|line| line.starts_with("- [")) {
        let (_, tail) = task.split_once("](docs/guide/").unwrap();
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
