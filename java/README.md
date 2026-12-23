# qinfo, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. The library does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

Package `com.ricemath.qinfo` is the Java binding. It calls the C library of this repository through the Foreign Function and Memory API of Java. It needs Java 22 or later, and no other Java library.

## Install

Java has no release of this package yet. Build it from a checkout of the repository:

```sh
cargo build --release -p ricemath-qinfo-capi
mkdir -p target/java/main
javac -Xlint:all,-restricted -Werror --release 22 -d target/java/main $(find java/src/main -name '*.java')
```

Tell the package where the native library is. Use the system property `ricemath.qinfo.lib` or the environment variable `RICEMATH_QINFO_LIB`. Its value is the path of the file `libricemath_qinfo_capi.so` (`.dylib` on macOS, `.dll` on Windows). If neither is set, the package looks for the file in the folder `native/` of its own archive, and then in the library path of the system. Run your program with `--enable-native-access=ALL-UNNAMED`.

## Quick start

```java
import com.ricemath.qinfo.Qinfo;

double[] mixed = {0.5, 0, 0, 0, 0, 0, 0.5, 0};   // one qubit, half and half
System.out.println(Qinfo.purity(2, mixed));        // 0.5
System.out.println(Qinfo.vonNeumannEntropy(2, mixed)); // 1.0
```

## Functions

Every function of the C library is a static method of the class `Qinfo`. The name is the C name without `rm_qinfo_`, in camel case: `rm_qinfo_von_neumann_entropy` is `vonNeumannEntropy`. Each method has a `double` form and a `float` form (the C name with `_f32`). A complex matrix or vector is an array of interleaved pairs (real part, imaginary part), row-major. The dimension `d` is the side of the matrix. The functions need no work buffers from you: the package makes them and makes them larger when the library asks. The Javadoc of each method names its units, its inputs and its result.

The method `Qinfo.version()` gives the version of the native library. A test compares the list of C functions with the list of Java methods. Two C functions have no Java method, because the exception carries what they give:

- `rm_qinfo_error_kind` (the kind of an error code): the exception has `kind()`.
- `rm_qinfo_error_kind_name` (the name of that kind): the enum `ErrorKind` has the names.

## Errors

Every error is one `QinfoException` with the kind (`ErrorKind`), the position of the argument, the name of the input at fault, a short reason and, when the library knows them, the expected and found counts. The process goes on after an error. A native library that cannot be found gives the kind `LIBRARY_NOT_FOUND`.

## Threads

Each call uses its own memory and keeps none, so many threads can call at once. The test `ErrorTest` runs 4 threads.

## Tests

The gate compiles the Java code with warnings as errors, and runs three tests: `CoverageTest` (the C list and the Java list agree), `ReplayTest` (every row of the reference table within its tolerance) and `ErrorTest` (errors and 4 threads). Run them from the root of the repository with `tools/gate.sh`.

## Release notes

- Version 0.1 of the Java binding. Not on Maven Central yet.

## Technical notes

- The tests are plain Java programs with a `main` method and no test framework, so the library has no Java dependency.
- Restricted-method warnings of `javac` are off in the gate (`-Xlint:-restricted`) because the binding must call the native linker; the run uses `--enable-native-access`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
