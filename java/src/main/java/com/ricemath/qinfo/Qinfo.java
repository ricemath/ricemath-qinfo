package com.ricemath.qinfo;

/**
 * The functions of the library. A complex matrix or vector is a {@code double[]} (or {@code float[]})
 * of interleaved re, im pairs, row-major. Each function has a double form and a float form.
 * Every call uses its own memory and keeps none after it, so the functions can be called from many
 * threads at once.
 */
public final class Qinfo {
    private Qinfo() { }

    /** One of the two parts of a bipartite system. */
    public enum Subsystem {
        /** The first part. */
        A,
        /** The second part. */
        B
    }

    /** A Pauli operator of one qubit. */
    public enum Pauli {
        /** The identity. */
        I,
        /** Pauli X. */
        X,
        /** Pauli Y. */
        Y,
        /** Pauli Z. */
        Z
    }

    /** A noise channel of one qubit. */
    public enum QubitChannel {
        /** Bit flip. */
        BIT_FLIP,
        /** Phase flip. */
        PHASE_FLIP,
        /** Bit and phase flip. */
        BIT_PHASE_FLIP,
        /** Depolarizing noise. */
        DEPOLARIZING,
        /** Amplitude damping. */
        AMPLITUDE_DAMPING,
        /** Phase damping. */
        PHASE_DAMPING
    }

    /**
     * A matrix list and a count, in double precision.
     *
     * @param count the number the function returns (operators, or the output dimension)
     * @param out the complex entries as interleaved re, im pairs, row-major
     */
    public record Counted(long count, double[] out) { }

    /**
     * A matrix list and a count, in single precision.
     *
     * @param count the number the function returns (operators, or the output dimension)
     * @param out the complex entries as interleaved re, im pairs, row-major
     */
    public record CountedF32(long count, float[] out) { }

    /**
     * Eigenvalues and eigenvectors, in double precision.
     *
     * @param values the eigenvalues, ascending
     * @param vectors the eigenvectors as columns, complex entries as interleaved re, im pairs
     */
    public record Eigen(double[] values, double[] vectors) { }

    /**
     * Eigenvalues and eigenvectors, in single precision.
     *
     * @param values the eigenvalues, ascending
     * @param vectors the eigenvectors as columns, complex entries as interleaved re, im pairs
     */
    public record EigenF32(float[] values, float[] vectors) { }

    /**
     * Returns the version of the native library.
     *
     * @return the version text
     */
    public static String version() {
        return Core.version();
    }

    private static int[] ordinals(Pauli[] a) {
        int[] r = new int[a.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = a[i].ordinal();
        }
        return r;
    }

    private static int[] flags(boolean[] a) {
        int[] r = new int[a.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = a[i] ? 1 : 0;
        }
        return r;
    }

    private static Counted counted(Core.Out o) {
        return new Counted(o.count, o.d("out"));
    }

    private static CountedF32 countedF32(Core.Out o) {
        return new CountedF32(o.count, o.f("out"));
    }

    private static Eigen eigen(Core.Out o) {
        return new Eigen(o.d("values"), o.d("vectors"));
    }

    private static EigenF32 eigenF32(Core.Out o) {
        return new EigenF32(o.f("values"), o.f("vectors"));
    }

    /**
     * Eigenvalues of a Hermitian d x d matrix a (row-major), ascending; work holds d * d entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param a the matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] hermitianEigenvalues(int d, double[] a) {
        return Core.call("rm_qinfo_hermitian_eigenvalues", false, Core.size(d), Core.cin("a", a), Core.rout("values"), Core.cout("work")).d("values");
    }

    /**
     * Single-precision form. hermitian eigenvalues
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param a the matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] hermitianEigenvalues(int d, float[] a) {
        return Core.call("rm_qinfo_hermitian_eigenvalues_f32", true, Core.size(d), Core.cin("a", a), Core.rout("values"), Core.cout("work")).f("values");
    }

    /**
     * Eigenvalues and eigenvectors (columns) of a Hermitian matrix; vectors and work hold d * d entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param a the matrix as complex entries (re, im pairs), row-major
     * @return the eigenvalues and the eigenvectors
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static Eigen hermitianEigen(int d, double[] a) {
        return eigen(Core.call("rm_qinfo_hermitian_eigen", false, Core.size(d), Core.cin("a", a), Core.rout("values"), Core.cout("vectors"), Core.cout("work")));
    }

    /**
     * Single-precision form. hermitian eigen
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param a the matrix as complex entries (re, im pairs), row-major
     * @return the eigenvalues and the eigenvectors
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static EigenF32 hermitianEigen(int d, float[] a) {
        return eigenF32(Core.call("rm_qinfo_hermitian_eigen_f32", true, Core.size(d), Core.cin("a", a), Core.rout("values"), Core.cout("vectors"), Core.cout("work")));
    }

    /**
     * Square root of a positive semidefinite matrix; out holds d * d and work 2 * d * d entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param a the matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] psdSqrt(int d, double[] a) {
        return Core.call("rm_qinfo_psd_sqrt", false, Core.size(d), Core.cin("a", a), Core.cout("out"), Core.cout("work")).d("out");
    }

    /**
     * Single-precision form. psd sqrt
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param a the matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] psdSqrt(int d, float[] a) {
        return Core.call("rm_qinfo_psd_sqrt_f32", true, Core.size(d), Core.cin("a", a), Core.cout("out"), Core.cout("work")).f("out");
    }

    /**
     * Density matrix |ket&gt;&lt;ket| of a ket of length d; out holds d * d entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param ket the state vector as complex entries (re, im pairs)
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] densityFromKet(int d, double[] ket) {
        return Core.call("rm_qinfo_density_from_ket", false, Core.size(d), Core.cin("ket", ket), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. density from ket
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param ket the state vector as complex entries (re, im pairs)
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] densityFromKet(int d, float[] ket) {
        return Core.call("rm_qinfo_density_from_ket_f32", true, Core.size(d), Core.cin("ket", ket), Core.cout("out")).f("out");
    }

    /**
     * Purity tr(rho^2) of a density matrix.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double purity(int d, double[] rho) {
        return Core.call("rm_qinfo_purity", false, Core.size(d), Core.cin("rho", rho), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. purity
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float purity(int d, float[] rho) {
        return Core.call("rm_qinfo_purity_f32", true, Core.size(d), Core.cin("rho", rho), Core.res(1)).f("result")[0];
    }

    /**
     * Kronecker product of two matrices into out, dimensionless.
     *
     * @param da the dimension of part A
     * @param a the matrix as complex entries (re, im pairs), row-major
     * @param db the dimension of part B
     * @param b the second matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] kron(int da, double[] a, int db, double[] b) {
        return Core.call("rm_qinfo_kron", false, Core.size(da), Core.cin("a", a), Core.size(db), Core.cin("b", b), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. kron
     *
     * @param da the dimension of part A
     * @param a the matrix as complex entries (re, im pairs), row-major
     * @param db the dimension of part B
     * @param b the second matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] kron(int da, float[] a, int db, float[] b) {
        return Core.call("rm_qinfo_kron_f32", true, Core.size(da), Core.cin("a", a), Core.size(db), Core.cin("b", b), Core.cout("out")).f("out");
    }

    /**
     * Partial trace; dimensionless result.
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param keep the part to keep
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] partialTrace(int da, int db, Subsystem keep, double[] rho) {
        return Core.call("rm_qinfo_partial_trace", false, Core.size(da), Core.size(db), Core.i32(keep.ordinal()), Core.cin("rho", rho), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. partial trace
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param keep the part to keep
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] partialTrace(int da, int db, Subsystem keep, float[] rho) {
        return Core.call("rm_qinfo_partial_trace_f32", true, Core.size(da), Core.size(db), Core.i32(keep.ordinal()), Core.cin("rho", rho), Core.cout("out")).f("out");
    }

    /**
     * Partial transpose; dimensionless result.
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param which the part to transpose
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] partialTranspose(int da, int db, Subsystem which, double[] rho) {
        return Core.call("rm_qinfo_partial_transpose", false, Core.size(da), Core.size(db), Core.i32(which.ordinal()), Core.cin("rho", rho), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. partial transpose
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param which the part to transpose
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] partialTranspose(int da, int db, Subsystem which, float[] rho) {
        return Core.call("rm_qinfo_partial_transpose_f32", true, Core.size(da), Core.size(db), Core.i32(which.ordinal()), Core.cin("rho", rho), Core.cout("out")).f("out");
    }

    /**
     * Negativity of a bipartite matrix, dimensionless.
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double negativity(int da, int db, double[] rho) {
        return Core.call("rm_qinfo_negativity", false, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. negativity
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float negativity(int da, int db, float[] rho) {
        return Core.call("rm_qinfo_negativity_f32", true, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Log negativity of a bipartite matrix, in bits.
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double logNegativity(int da, int db, double[] rho) {
        return Core.call("rm_qinfo_log_negativity", false, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. log negativity
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float logNegativity(int da, int db, float[] rho) {
        return Core.call("rm_qinfo_log_negativity_f32", true, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Shannon entropy in bits.
     *
     * @param p the probability or noise strength (dimensionless, 0 to 1)
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double shannonEntropy(double[] p) {
        return Core.call("rm_qinfo_shannon_entropy", false, Core.rin("p", p), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. shannon entropy
     *
     * @param p the probability or noise strength (dimensionless, 0 to 1)
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float shannonEntropy(float[] p) {
        return Core.call("rm_qinfo_shannon_entropy_f32", true, Core.rin("p", p), Core.res(1)).f("result")[0];
    }

    /**
     * Von Neumann entropy in bits.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double vonNeumannEntropy(int d, double[] rho) {
        return Core.call("rm_qinfo_von_neumann_entropy", false, Core.size(d), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. von neumann entropy
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float vonNeumannEntropy(int d, float[] rho) {
        return Core.call("rm_qinfo_von_neumann_entropy_f32", true, Core.size(d), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Renyi entropy in bits.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param alpha the Renyi order, not 1 (dimensionless)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double renyiEntropy(int d, double alpha, double[] rho) {
        return Core.call("rm_qinfo_renyi_entropy", false, Core.size(d), Core.real(alpha), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. renyi entropy
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param alpha the Renyi order, not 1 (dimensionless)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float renyiEntropy(int d, float alpha, float[] rho) {
        return Core.call("rm_qinfo_renyi_entropy_f32", true, Core.size(d), Core.real(alpha), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Relative entropy of two matrices, in bits.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double relativeEntropy(int d, double[] rho, double[] sigma) {
        return Core.call("rm_qinfo_relative_entropy", false, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. relative entropy
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float relativeEntropy(int d, float[] rho, float[] sigma) {
        return Core.call("rm_qinfo_relative_entropy_f32", true, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Fidelity of two matrices, dimensionless.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double fidelity(int d, double[] rho, double[] sigma) {
        return Core.call("rm_qinfo_fidelity", false, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. fidelity
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float fidelity(int d, float[] rho, float[] sigma) {
        return Core.call("rm_qinfo_fidelity_f32", true, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Trace distance of two matrices, dimensionless.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double traceDistance(int d, double[] rho, double[] sigma) {
        return Core.call("rm_qinfo_trace_distance", false, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. trace distance
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float traceDistance(int d, float[] rho, float[] sigma) {
        return Core.call("rm_qinfo_trace_distance_f32", true, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Bures distance of two matrices, dimensionless.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double buresDistance(int d, double[] rho, double[] sigma) {
        return Core.call("rm_qinfo_bures_distance", false, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. bures distance
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float buresDistance(int d, float[] rho, float[] sigma) {
        return Core.call("rm_qinfo_bures_distance_f32", true, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Concurrence of two qubits, dimensionless.
     *
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double concurrence(double[] rho) {
        return Core.call("rm_qinfo_concurrence", false, Core.cin("rho", rho), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. concurrence
     *
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float concurrence(float[] rho) {
        return Core.call("rm_qinfo_concurrence_f32", true, Core.cin("rho", rho), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Entanglement of formation of two qubits, in bits.
     *
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double entanglementOfFormation(double[] rho) {
        return Core.call("rm_qinfo_entanglement_of_formation", false, Core.cin("rho", rho), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. entanglement of formation
     *
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float entanglementOfFormation(float[] rho) {
        return Core.call("rm_qinfo_entanglement_of_formation_f32", true, Core.cin("rho", rho), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Bloch vector in three dimensionless coordinates; result holds three scalars.
     *
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the three real coordinates
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] blochVector(double[] rho) {
        return Core.call("rm_qinfo_bloch_vector", false, Core.cin("rho", rho), Core.res(3)).d("result");
    }

    /**
     * Single-precision form. bloch vector
     *
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the three real coordinates
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] blochVector(float[] rho) {
        return Core.call("rm_qinfo_bloch_vector_f32", true, Core.cin("rho", rho), Core.res(3)).f("result");
    }

    /**
     * Qubit density matrix from three dimensionless coordinates at r; out holds four complex entries.
     *
     * @param r the coordinates (real numbers)
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] densityFromBloch(double[] r) {
        return Core.call("rm_qinfo_density_from_bloch", false, Core.r3in("r", r), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. density from bloch
     *
     * @param r the coordinates (real numbers)
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] densityFromBloch(float[] r) {
        return Core.call("rm_qinfo_density_from_bloch_f32", true, Core.r3in("r", r), Core.cout("out")).f("out");
    }

    /**
     * Expectation of a Pauli string, dimensionless; paulis holds 1 to 6 integer codes.
     *
     * @param paulis the Pauli operator of each qubit
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double pauliExpectation(Pauli[] paulis, double[] rho) {
        return Core.call("rm_qinfo_pauli_expectation", false, Core.i32in("paulis", ordinals(paulis)), Core.cin("rho", rho), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. pauli expectation
     *
     * @param paulis the Pauli operator of each qubit
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float pauliExpectation(Pauli[] paulis, float[] rho) {
        return Core.call("rm_qinfo_pauli_expectation_f32", true, Core.i32in("paulis", ordinals(paulis)), Core.cin("rho", rho), Core.res(1)).f("result")[0];
    }

    /**
     * Qubit channel Kraus operators, dimensionless; returns the operator count.
     *
     * @param channel the channel
     * @param p the probability or noise strength (dimensionless, 0 to 1)
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static Counted qubitChannelKraus(QubitChannel channel, double p) {
        return counted(Core.call("rm_qinfo_qubit_channel_kraus", false, Core.i32(channel.ordinal()), Core.real(p), Core.cout("out"), Core.cnt()));
    }

    /**
     * Single-precision form. qubit channel kraus
     *
     * @param channel the channel
     * @param p the probability or noise strength (dimensionless, 0 to 1)
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static CountedF32 qubitChannelKraus(QubitChannel channel, float p) {
        return countedF32(Core.call("rm_qinfo_qubit_channel_kraus_f32", true, Core.i32(channel.ordinal()), Core.real(p), Core.cout("out"), Core.cnt()));
    }

    /**
     * Kraus channel output matrix, dimensionless; out and work each hold d * d entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] applyKraus(int d, double[] kraus, double[] rho) {
        return Core.call("rm_qinfo_apply_kraus", false, Core.size(d), Core.cin("kraus", kraus), Core.cin("rho", rho), Core.cout("out"), Core.cout("work")).d("out");
    }

    /**
     * Single-precision form. apply kraus
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] applyKraus(int d, float[] kraus, float[] rho) {
        return Core.call("rm_qinfo_apply_kraus_f32", true, Core.size(d), Core.cin("kraus", kraus), Core.cin("rho", rho), Core.cout("out"), Core.cout("work")).f("out");
    }

    /**
     * Depolarized output matrix, dimensionless; out holds d * d entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param p the probability or noise strength (dimensionless, 0 to 1)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] depolarize(int d, double p, double[] rho) {
        return Core.call("rm_qinfo_depolarize", false, Core.size(d), Core.real(p), Core.cin("rho", rho), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. depolarize
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param p the probability or noise strength (dimensionless, 0 to 1)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] depolarize(int d, float p, float[] rho) {
        return Core.call("rm_qinfo_depolarize_f32", true, Core.size(d), Core.real(p), Core.cin("rho", rho), Core.cout("out")).f("out");
    }

    /**
     * Choi matrix from Kraus operators, dimensionless; out holds d^4 complex entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] choiFromKraus(int d, double[] kraus) {
        return Core.call("rm_qinfo_choi_from_kraus", false, Core.size(d), Core.cin("kraus", kraus), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. choi from kraus
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] choiFromKraus(int d, float[] kraus) {
        return Core.call("rm_qinfo_choi_from_kraus_f32", true, Core.size(d), Core.cin("kraus", kraus), Core.cout("out")).f("out");
    }

    /**
     * Superoperator from Kraus operators, dimensionless; out holds d^4 complex entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] superoperatorFromKraus(int d, double[] kraus) {
        return Core.call("rm_qinfo_superoperator_from_kraus", false, Core.size(d), Core.cin("kraus", kraus), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. superoperator from kraus
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] superoperatorFromKraus(int d, float[] kraus) {
        return Core.call("rm_qinfo_superoperator_from_kraus_f32", true, Core.size(d), Core.cin("kraus", kraus), Core.cout("out")).f("out");
    }

    /**
     * Pauli transfer matrix, dimensionless; out holds d^4 real entries for d = 2^n_qubits.
     *
     * @param nQubits the number of qubits
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @return the real output values
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] ptmFromKraus(int nQubits, double[] kraus) {
        return Core.call("rm_qinfo_ptm_from_kraus", false, Core.size(nQubits), Core.cin("kraus", kraus), Core.rout("out"), Core.cout("work")).d("out");
    }

    /**
     * Single-precision form. ptm from kraus
     *
     * @param nQubits the number of qubits
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @return the real output values
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] ptmFromKraus(int nQubits, float[] kraus) {
        return Core.call("rm_qinfo_ptm_from_kraus_f32", true, Core.size(nQubits), Core.cin("kraus", kraus), Core.rout("out"), Core.cout("work")).f("out");
    }

    /**
     * Kraus operators from a Choi matrix, dimensionless; returns the operator count.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param choi the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static Counted krausFromChoi(int d, double[] choi) {
        return counted(Core.call("rm_qinfo_kraus_from_choi", false, Core.size(d), Core.cin("choi", choi), Core.cout("out"), Core.cout("work"), Core.cnt()));
    }

    /**
     * Single-precision form. kraus from choi
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param choi the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static CountedF32 krausFromChoi(int d, float[] choi) {
        return countedF32(Core.call("rm_qinfo_kraus_from_choi_f32", true, Core.size(d), Core.cin("choi", choi), Core.cout("out"), Core.cout("work"), Core.cnt()));
    }

    /**
     * Haar state from 2 * d normal samples; out holds d dimensionless complex amplitudes.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param normals independent standard normal samples
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] haarState(int d, double[] normals) {
        return Core.call("rm_qinfo_haar_state", false, Core.size(d), Core.rin("normals", normals), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. haar state
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param normals independent standard normal samples
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] haarState(int d, float[] normals) {
        return Core.call("rm_qinfo_haar_state_f32", true, Core.size(d), Core.rin("normals", normals), Core.cout("out")).f("out");
    }

    /**
     * Haar unitary from 2 * d * d normal samples; out holds d * d dimensionless complex entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param normals independent standard normal samples
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] haarUnitary(int d, double[] normals) {
        return Core.call("rm_qinfo_haar_unitary", false, Core.size(d), Core.rin("normals", normals), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. haar unitary
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param normals independent standard normal samples
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] haarUnitary(int d, float[] normals) {
        return Core.call("rm_qinfo_haar_unitary_f32", true, Core.size(d), Core.rin("normals", normals), Core.cout("out")).f("out");
    }

    /**
     * Gell-Mann vector of a d x d matrix, dimensionless; out holds d * d - 1 real entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the real output values
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] gellMannVector(int d, double[] rho) {
        return Core.call("rm_qinfo_gell_mann_vector", false, Core.size(d), Core.cin("rho", rho), Core.rout("out")).d("out");
    }

    /**
     * Single-precision form. gell mann vector
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the real output values
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] gellMannVector(int d, float[] rho) {
        return Core.call("rm_qinfo_gell_mann_vector_f32", true, Core.size(d), Core.cin("rho", rho), Core.rout("out")).f("out");
    }

    /**
     * Density matrix from a Gell-Mann vector r of d * d - 1 coordinates; out holds d * d entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param r the coordinates (real numbers)
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] densityFromGellMann(int d, double[] r) {
        return Core.call("rm_qinfo_density_from_gell_mann", false, Core.size(d), Core.rin("r", r), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. density from gell mann
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param r the coordinates (real numbers)
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] densityFromGellMann(int d, float[] r) {
        return Core.call("rm_qinfo_density_from_gell_mann_f32", true, Core.size(d), Core.rin("r", r), Core.cout("out")).f("out");
    }

    /**
     * Pauli channel Kraus operators, dimensionless; returns the operator count.
     *
     * @param px the probability of an X error
     * @param py the probability of a Y error
     * @param pz the probability of a Z error
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static Counted pauliChannelKraus(double px, double py, double pz) {
        return counted(Core.call("rm_qinfo_pauli_channel_kraus", false, Core.real(px), Core.real(py), Core.real(pz), Core.cout("out"), Core.cnt()));
    }

    /**
     * Single-precision form. pauli channel kraus
     *
     * @param px the probability of an X error
     * @param py the probability of a Y error
     * @param pz the probability of a Z error
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static CountedF32 pauliChannelKraus(float px, float py, float pz) {
        return countedF32(Core.call("rm_qinfo_pauli_channel_kraus_f32", true, Core.real(px), Core.real(py), Core.real(pz), Core.cout("out"), Core.cnt()));
    }

    /**
     * Generalized amplitude damping Kraus operators, dimensionless; returns the operator count.
     *
     * @param gamma the damping strength (dimensionless, 0 to 1)
     * @param p the probability or noise strength (dimensionless, 0 to 1)
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static Counted generalizedAmplitudeDampingKraus(double gamma, double p) {
        return counted(Core.call("rm_qinfo_generalized_amplitude_damping_kraus", false, Core.real(gamma), Core.real(p), Core.cout("out"), Core.cnt()));
    }

    /**
     * Single-precision form. generalized amplitude damping kraus
     *
     * @param gamma the damping strength (dimensionless, 0 to 1)
     * @param p the probability or noise strength (dimensionless, 0 to 1)
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static CountedF32 generalizedAmplitudeDampingKraus(float gamma, float p) {
        return countedF32(Core.call("rm_qinfo_generalized_amplitude_damping_kraus_f32", true, Core.real(gamma), Core.real(p), Core.cout("out"), Core.cnt()));
    }

    /**
     * Process fidelity of a Kraus channel and a target, dimensionless.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @param target the target operator, d times d complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double processFidelity(int d, double[] kraus, double[] target) {
        return Core.call("rm_qinfo_process_fidelity", false, Core.size(d), Core.cin("kraus", kraus), Core.cin("target", target), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. process fidelity
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @param target the target operator, d times d complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float processFidelity(int d, float[] kraus, float[] target) {
        return Core.call("rm_qinfo_process_fidelity_f32", true, Core.size(d), Core.cin("kraus", kraus), Core.cin("target", target), Core.res(1)).f("result")[0];
    }

    /**
     * Average gate fidelity of a Kraus channel and a target, dimensionless.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @param target the target operator, d times d complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double averageGateFidelity(int d, double[] kraus, double[] target) {
        return Core.call("rm_qinfo_average_gate_fidelity", false, Core.size(d), Core.cin("kraus", kraus), Core.cin("target", target), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. average gate fidelity
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @param target the target operator, d times d complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float averageGateFidelity(int d, float[] kraus, float[] target) {
        return Core.call("rm_qinfo_average_gate_fidelity_f32", true, Core.size(d), Core.cin("kraus", kraus), Core.cin("target", target), Core.res(1)).f("result")[0];
    }

    /**
     * Partial trace over several subsystems, dimensionless; keep holds one 0 or 1 code for each subsystem; returns the output dimension.
     *
     * @param dims the dimension of each part
     * @param keep true for each part to keep
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static Counted partialTraceMulti(int[] dims, boolean[] keep, double[] rho) {
        return counted(Core.call("rm_qinfo_partial_trace_multi", false, Core.sizein("dims", dims), Core.i32in("keep", flags(keep)), Core.cin("rho", rho), Core.cout("out"), Core.cnt()));
    }

    /**
     * Single-precision form. partial trace multi
     *
     * @param dims the dimension of each part
     * @param keep true for each part to keep
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static CountedF32 partialTraceMulti(int[] dims, boolean[] keep, float[] rho) {
        return countedF32(Core.call("rm_qinfo_partial_trace_multi_f32", true, Core.sizein("dims", dims), Core.i32in("keep", flags(keep)), Core.cin("rho", rho), Core.cout("out"), Core.cnt()));
    }

    /**
     * Permutation of subsystems of a matrix, dimensionless.
     *
     * @param dims the dimension of each part
     * @param perm the new order of the parts, from 0
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] permuteSubsystems(int[] dims, int[] perm, double[] rho) {
        return Core.call("rm_qinfo_permute_subsystems", false, Core.sizein("dims", dims), Core.sizein("perm", perm), Core.cin("rho", rho), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. permute subsystems
     *
     * @param dims the dimension of each part
     * @param perm the new order of the parts, from 0
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] permuteSubsystems(int[] dims, int[] perm, float[] rho) {
        return Core.call("rm_qinfo_permute_subsystems_f32", true, Core.sizein("dims", dims), Core.sizein("perm", perm), Core.cin("rho", rho), Core.cout("out")).f("out");
    }

    /**
     * Concurrence of a two-qubit pure state, dimensionless.
     *
     * @param psi the state vector as complex entries (re, im pairs)
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double concurrencePure(double[] psi) {
        return Core.call("rm_qinfo_concurrence_pure", false, Core.cin("psi", psi), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. concurrence pure
     *
     * @param psi the state vector as complex entries (re, im pairs)
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float concurrencePure(float[] psi) {
        return Core.call("rm_qinfo_concurrence_pure_f32", true, Core.cin("psi", psi), Core.res(1)).f("result")[0];
    }

    /**
     * I-concurrence of a bipartite pure state, dimensionless.
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param psi the state vector as complex entries (re, im pairs)
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double iConcurrence(int da, int db, double[] psi) {
        return Core.call("rm_qinfo_i_concurrence", false, Core.size(da), Core.size(db), Core.cin("psi", psi), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. i concurrence
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param psi the state vector as complex entries (re, im pairs)
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float iConcurrence(int da, int db, float[] psi) {
        return Core.call("rm_qinfo_i_concurrence_f32", true, Core.size(da), Core.size(db), Core.cin("psi", psi), Core.res(1)).f("result")[0];
    }

    /**
     * Conditional entropy of a bipartite matrix, in bits.
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double conditionalEntropy(int da, int db, double[] rho) {
        return Core.call("rm_qinfo_conditional_entropy", false, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. conditional entropy
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float conditionalEntropy(int da, int db, float[] rho) {
        return Core.call("rm_qinfo_conditional_entropy_f32", true, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Mutual information of a bipartite matrix, in bits.
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double mutualInformation(int da, int db, double[] rho) {
        return Core.call("rm_qinfo_mutual_information", false, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. mutual information
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float mutualInformation(int da, int db, float[] rho) {
        return Core.call("rm_qinfo_mutual_information_f32", true, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Hilbert-Schmidt distance of two matrices, dimensionless.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double hilbertSchmidtDistance(int d, double[] rho, double[] sigma) {
        return Core.call("rm_qinfo_hilbert_schmidt_distance", false, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. hilbert schmidt distance
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float hilbertSchmidtDistance(int d, float[] rho, float[] sigma) {
        return Core.call("rm_qinfo_hilbert_schmidt_distance_f32", true, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.res(1)).f("result")[0];
    }

    /**
     * Jensen-Shannon divergence of two matrices, in bits.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result (in bits)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double jensenShannonDivergence(int d, double[] rho, double[] sigma) {
        return Core.call("rm_qinfo_jensen_shannon_divergence", false, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. jensen shannon divergence
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @param sigma the second state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float jensenShannonDivergence(int d, float[] rho, float[] sigma) {
        return Core.call("rm_qinfo_jensen_shannon_divergence_f32", true, Core.size(d), Core.cin("rho", rho), Core.cin("sigma", sigma), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Realigned matrix of a bipartite matrix, dimensionless.
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] realign(int da, int db, double[] rho) {
        return Core.call("rm_qinfo_realign", false, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. realign
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] realign(int da, int db, float[] rho) {
        return Core.call("rm_qinfo_realign_f32", true, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("out")).f("out");
    }

    /**
     * CCNR norm of a bipartite matrix, dimensionless.
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double ccnrNorm(int da, int db, double[] rho) {
        return Core.call("rm_qinfo_ccnr_norm", false, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. ccnr norm
     *
     * @param da the dimension of part A
     * @param db the dimension of part B
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float ccnrNorm(int da, int db, float[] rho) {
        return Core.call("rm_qinfo_ccnr_norm_f32", true, Core.size(da), Core.size(db), Core.cin("rho", rho), Core.cout("work"), Core.res(1)).f("result")[0];
    }

    /**
     * Superoperator from a Choi matrix, dimensionless; out holds d^4 complex entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param choi the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] superoperatorFromChoi(int d, double[] choi) {
        return Core.call("rm_qinfo_superoperator_from_choi", false, Core.size(d), Core.cin("choi", choi), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. superoperator from choi
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param choi the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] superoperatorFromChoi(int d, float[] choi) {
        return Core.call("rm_qinfo_superoperator_from_choi_f32", true, Core.size(d), Core.cin("choi", choi), Core.cout("out")).f("out");
    }

    /**
     * Choi matrix from a superoperator, dimensionless; out holds d^4 complex entries.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param superop the superoperator, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] choiFromSuperoperator(int d, double[] superop) {
        return Core.call("rm_qinfo_choi_from_superoperator", false, Core.size(d), Core.cin("superop", superop), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. choi from superoperator
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param superop the superoperator, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] choiFromSuperoperator(int d, float[] superop) {
        return Core.call("rm_qinfo_choi_from_superoperator_f32", true, Core.size(d), Core.cin("superop", superop), Core.cout("out")).f("out");
    }

    /**
     * Trace-preserving defect of a Choi matrix, dimensionless.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param choi the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double tracePreservingDefect(int d, double[] choi) {
        return Core.call("rm_qinfo_trace_preserving_defect", false, Core.size(d), Core.cin("choi", choi), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. trace preserving defect
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param choi the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float tracePreservingDefect(int d, float[] choi) {
        return Core.call("rm_qinfo_trace_preserving_defect_f32", true, Core.size(d), Core.cin("choi", choi), Core.res(1)).f("result")[0];
    }

    /**
     * Unital defect of a Choi matrix, dimensionless.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param choi the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double unitalDefect(int d, double[] choi) {
        return Core.call("rm_qinfo_unital_defect", false, Core.size(d), Core.cin("choi", choi), Core.res(1)).d("result")[0];
    }

    /**
     * Single-precision form. unital defect
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param choi the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major
     * @return the result
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float unitalDefect(int d, float[] choi) {
        return Core.call("rm_qinfo_unital_defect_f32", true, Core.size(d), Core.cin("choi", choi), Core.res(1)).f("result")[0];
    }

    /**
     * Stinespring isometry from Kraus operators, dimensionless; returns the operator count.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static Counted stinespringFromKraus(int d, double[] kraus) {
        return counted(Core.call("rm_qinfo_stinespring_from_kraus", false, Core.size(d), Core.cin("kraus", kraus), Core.cout("out"), Core.cnt()));
    }

    /**
     * Single-precision form. stinespring from kraus
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static CountedF32 stinespringFromKraus(int d, float[] kraus) {
        return countedF32(Core.call("rm_qinfo_stinespring_from_kraus_f32", true, Core.size(d), Core.cin("kraus", kraus), Core.cout("out"), Core.cnt()));
    }

    /**
     * Kraus operators from a Stinespring isometry of n blocks, dimensionless.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param n the number of output parts
     * @param v the Stinespring isometry as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static double[] krausFromStinespring(int d, int n, double[] v) {
        return Core.call("rm_qinfo_kraus_from_stinespring", false, Core.size(d), Core.size(n), Core.cin("v", v), Core.cout("out")).d("out");
    }

    /**
     * Single-precision form. kraus from stinespring
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param n the number of output parts
     * @param v the Stinespring isometry as complex entries (re, im pairs), row-major
     * @return the output complex entries (re, im pairs), row-major
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static float[] krausFromStinespring(int d, int n, float[] v) {
        return Core.call("rm_qinfo_kraus_from_stinespring_f32", true, Core.size(d), Core.size(n), Core.cin("v", v), Core.cout("out")).f("out");
    }

    /**
     * Complementary channel output matrix, dimensionless; returns the output dimension.
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static Counted complementaryChannel(int d, double[] kraus, double[] rho) {
        return counted(Core.call("rm_qinfo_complementary_channel", false, Core.size(d), Core.cin("kraus", kraus), Core.cin("rho", rho), Core.cout("out"), Core.cout("work"), Core.cnt()));
    }

    /**
     * Single-precision form. complementary channel
     *
     * @param d the dimension of the square matrix (1 to 64)
     * @param kraus the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major
     * @param rho the state matrix as complex entries (re, im pairs), row-major
     * @return the count and the output complex entries (re, im pairs)
     * @throws QinfoException when an input is invalid or no value exists
     */
    public static CountedF32 complementaryChannel(int d, float[] kraus, float[] rho) {
        return countedF32(Core.call("rm_qinfo_complementary_channel_f32", true, Core.size(d), Core.cin("kraus", kraus), Core.cin("rho", rho), Core.cout("out"), Core.cout("work"), Core.cnt()));
    }
}
