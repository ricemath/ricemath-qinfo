// Package qinfo provides quantum information math for small dense systems.
// It ports the Rust crate ricemath-qinfo in this repository. Matrices use
// row-major entries and entropies are measured in bits, as in src/lib.rs.
package qinfo

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.0"

// Float admits float32 and float64, including types with those underlying types.
type Float interface{ ~float32 | ~float64 }
