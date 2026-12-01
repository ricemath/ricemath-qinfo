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
