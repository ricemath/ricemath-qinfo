//! Runnable README examples and package discovery checks.

#[cfg(test)]
mod common;

#[test]
fn readme_sections_follow_task_order() {
    // Given the README, when scanned, then task sections appear in the documented order.
    let readme = include_str!("../README.md");
    let mut rest = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute a density matrix",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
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
    // Given the first five guides, when read, then each Rust block matches its runnable test.
    let source = include_str!("doc_examples.rs");
    for page in [
        "density-matrices-and-hermitian-eigenvalues",
        "kronecker-products-and-partial-traces",
        "partial-transpose-negativity-and-concurrence",
        "shannon-von-neumann-renyi-relative-entropy",
        "fidelity-trace-distance-and-bures-distance",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).unwrap();
        assert!(guide.lines().count() <= 70);
        for heading in ["## Inputs", "## Errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(guide.contains(heading), "{page}: missing {heading}");
        }
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1);
        for (index, block) in blocks.iter().enumerate() {
            let name = page.replace('-', "_");
            let marker = format!("fn {name}_block_{}() {{\n", index + 1);
            let body = source.split_once(&marker).unwrap().1.split_once("\n}").unwrap().0;
            let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
            assert_eq!(block.split_once("```").unwrap().0.trim(), body, "{page}");
        }
    }
}
