# qinfo, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. The library does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

Package `com.ricemath.qinfo` is the Java binding. It calls the C library of this repository through the Foreign Function and Memory API of Java. It needs Java 22 or later, and no other Java library.

## Install

The Maven coordinates are `com.ricemath:ricemath-qinfo:0.1.2`.
When the package is on Maven Central, this command installs it:
With Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-qinfo</artifactId>
  <version>0.1.2</version>
</dependency>
```

With Gradle:

```groovy
implementation 'com.ricemath:ricemath-qinfo:0.1.2'
```

The jar includes the native library for Linux x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. No separate C library installation is needed. Java 22 or later is required;
run with `--enable-native-access=ALL-UNNAMED` when using the classpath.

The loader selects `native/<os>-<arch>/<file>` from the jar, extracts it into a private temporary
directory, and unloads and removes it at process exit. Windows aarch64 is not bundled.
On an unsupported platform the error names the platform and the `ricemath.qinfo.lib` property.
To use a separately built native library, set that property or `RICEMATH_QINFO_LIB` to its file path;
the property takes precedence.

Until then, build it from the source. Run these steps from the root of the repository:

```
cargo build --release -p ricemath-qinfo-capi
mkdir -p target/java-classes
javac --release 22 -d target/java-classes $(find java/src/main/java -name '*.java')
jar --create --file target/ricemath-qinfo.jar -C target/java-classes .
```

Put the jar on your class path. Set the system property `ricemath.qinfo.lib` (or the environment variable `RICEMATH_QINFO_LIB`) to the full path of the C library file in `target/release/`.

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

The gate compiles the Java code with warnings as errors, and runs the tests both with an explicit native path and from a jar with no native path: `CoverageTest` (the C list and the Java list agree), `ReplayTest` (every row of the reference table within its tolerance) and `ErrorTest` (errors and 4 threads). Run them from the root of the repository with `tools/gate.sh`.

## Maven Central workflow

`.github/workflows/maven.yml` builds native libraries on the five platform runners above,
assembles one jar plus source and javadoc jars, and replays that jar on every runner.
A manual run builds and tests only. A `v<version>` tag may publish after every replay passes,
through the protected `maven-central` environment. The tag must match `Cargo.toml` and `pom.xml`.
A version already present on Maven Central is skipped. No publish was run for this change.

The owner supplies environment secrets `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`
(the Central user token), `MAVEN_GPG_PRIVATE_KEY` (an armored signing key), and
`MAVEN_GPG_PASSPHRASE`. Missing secrets stop publication with a clear message.
The project gate uses `javac`, `java` and `jar` offline; Maven runs only in the release workflow.

## Release notes

- Version 0.1 of the Java binding. Not on Maven Central yet.

## Technical notes

- The tests are plain Java programs with a `main` method and no test framework, so the library has no Java dependency.
- Restricted-method warnings of `javac` are off in the gate (`-Xlint:-restricted`) because the binding must call the native linker; the run uses `--enable-native-access`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
