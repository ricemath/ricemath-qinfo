// Package qinfocgo calls the Rust quantum-information functions through the C
// library. Build target/release/libricemath_qinfo_capi.a before using this package;
// a C compiler and cgo are required. The default package is the pure Go qinfo.
//
// Functions accept qinfo.Complex, qinfo.Subsystem, qinfo.Pauli and
// qinfo.QubitChannel values. Unsuffixed functions use float64; F32 functions
// use float32. Output and work slices are caller-owned, and calls are stateless.
// All 54 computation functions currently declared in the C header are covered;
// no computation function remains available only in pure Go.
//
// This package is for tests in a clone of this repository. Its files carry the
// build tag ricemath_capi. First build the C library with cargo build --release
// of the capi crate, as tools/gate.sh does. Then run go test -tags ricemath_capi
// ./cgo/... in go/. It does not work from the module cache.
package qinfocgo
