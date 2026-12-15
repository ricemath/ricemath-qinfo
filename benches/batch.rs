//! Batch timings and checks of the benchmark document. No benchmark dependency is used.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[test]
fn benchmark_table_is_complete() -> Result<(), Box<dyn std::error::Error>> {
    // Given the document, when read, then each function, type and size has three timings.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |"));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 12);
    for function in ["bloch_vector_batch", "concurrence_pure_batch"] {
        for ty in ["f32", "f64"] {
            for count in [64, 1_000, 100_000] {
                let prefix = format!("| `{function}` | {ty} | {count} |");
                let matching: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matching.len(), 1, "{prefix}");
                let row = matching.first().ok_or("missing measurement")?;
                let cells: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 8);
                for cell in cells.iter().skip(4).take(3) {
                    let timing: f64 = cell.parse()?;
                    assert!(timing.is_finite() && timing > 0.0);
                }
            }
        }
    }
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --bench batch"));
    assert!(doc.contains("RICEMATH_QINFO_FORCE_SCALAR=1"));
    assert!(doc.contains("rustc 1."));
    assert!(doc.contains("Processor family:"));
    Ok(())
}

#[test]
fn readme_explains_simd() -> Result<(), Box<dyn std::error::Error>> {
    // Given the README, when read, then it gives the feature switch and the bit guarantee.
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar functions"));
    assert!(readme.contains("docs/benchmarks.md"));
    Ok(())
}
