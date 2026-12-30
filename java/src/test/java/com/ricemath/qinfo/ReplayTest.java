package com.ricemath.qinfo;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import java.util.TreeSet;
import java.util.Set;

/** Replays the repository's own test table (tests/fixtures/values.tsv) through the Java methods. */
public final class ReplayTest {
    private ReplayTest() { }

    static double[] nums(String s) {
        return s.equals("-") ? new double[0] : Arrays.stream(s.split(";")).mapToDouble(ReplayTest::number).toArray();
    }

    static double number(String s) {
        return switch (s.toLowerCase()) {
            case "nan" -> Double.NaN;
            case "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY;
            case "-inf", "-infinity" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    static int[] ints(String s) {
        return s.equals("-") ? new int[0] : Arrays.stream(s.split(";")).mapToInt(Integer::parseInt).toArray();
    }

    static double[] head(double[] a, int n) {
        return Arrays.copyOfRange(a, 0, Math.min(n, a.length));
    }

    static double[] tail(double[] a, int n) {
        return Arrays.copyOfRange(a, Math.min(n, a.length), a.length);
    }

    static double[] one(double v) {
        return new double[] {v};
    }

    static Qinfo.QubitChannel channel(String s) {
        return Qinfo.QubitChannel.valueOf(s.replaceAll("([a-z])([A-Z])", "$1_$2").toUpperCase());
    }

    static Qinfo.Pauli[] paulis(String s) {
        if (s.equals("-")) {
            return new Qinfo.Pauli[0];
        }
        Qinfo.Pauli[] r = new Qinfo.Pauli[s.length()];
        for (int i = 0; i < r.length; i++) {
            r[i] = Qinfo.Pauli.valueOf(String.valueOf(s.charAt(i)));
        }
        return r;
    }

    static double[] choiOf(int d, double[] kraus, int count) {
        int dd = d * d;
        double[] j = new double[2 * dd * dd + 1];
        j[0] = count;
        for (int m = 0; m < count; m++) {
            int base = m * dd;
            for (int i = 0; i < d; i++) {
                for (int k = 0; k < d; k++) {
                    for (int jj = 0; jj < d; jj++) {
                        for (int l = 0; l < d; l++) {
                            int at = 1 + 2 * ((i * d + k) * dd + jj * d + l);
                            int p = 2 * (base + k * d + i);
                            int q = 2 * (base + l * d + jj);
                            j[at] += kraus[p] * kraus[q] + kraus[p + 1] * kraus[q + 1];
                            j[at + 1] += kraus[p + 1] * kraus[q] - kraus[p] * kraus[q + 1];
                        }
                    }
                }
            }
        }
        return j;
    }

    /** Returns the values of the row, or null when the function has no mapping here. */
    static double[] run(String f, String v, int[] i, double[] a) {
        int d = i.length > 0 ? i[0] : 0;
        return switch (f) {
            case "hermitian_eigenvalues" -> Qinfo.hermitianEigenvalues(d, a);
            case "hermitian_eigen" -> Qinfo.hermitianEigen(d, a).values();
            case "psd_sqrt" -> Qinfo.psdSqrt(d, a);
            case "density_from_ket" -> Qinfo.densityFromKet(d, a);
            case "purity" -> one(Qinfo.purity(d, a));
            case "kron" -> Qinfo.kron(i[0], head(a, 2 * i[0] * i[0]), i[1], tail(a, 2 * i[0] * i[0]));
            case "partial_trace" -> Qinfo.partialTrace(i[0], i[1], Qinfo.Subsystem.valueOf(v), a);
            case "partial_transpose" -> Qinfo.partialTranspose(i[0], i[1], Qinfo.Subsystem.valueOf(v), a);
            case "negativity" -> one(Qinfo.negativity(i[0], i[1], a));
            case "log_negativity" -> one(Qinfo.logNegativity(i[0], i[1], a));
            case "shannon_entropy" -> one(Qinfo.shannonEntropy(a));
            case "von_neumann_entropy" -> one(Qinfo.vonNeumannEntropy(d, a));
            case "renyi_entropy" -> one(Qinfo.renyiEntropy(d, a[0], tail(a, 1)));
            case "relative_entropy" -> one(Qinfo.relativeEntropy(d, head(a, 2 * d * d), tail(a, 2 * d * d)));
            case "fidelity" -> one(Qinfo.fidelity(d, head(a, 2 * d * d), tail(a, 2 * d * d)));
            case "trace_distance" -> one(Qinfo.traceDistance(d, head(a, 2 * d * d), tail(a, 2 * d * d)));
            case "bures_distance" -> one(Qinfo.buresDistance(d, head(a, 2 * d * d), tail(a, 2 * d * d)));
            case "concurrence" -> one(Qinfo.concurrence(a));
            case "entanglement_of_formation" -> one(Qinfo.entanglementOfFormation(a));
            case "bloch_vector" -> Qinfo.blochVector(a);
            case "density_from_bloch" -> Qinfo.densityFromBloch(a);
            case "pauli_expectation" -> one(Qinfo.pauliExpectation(paulis(v), a));
            case "qubit_channel_kraus" -> Qinfo.qubitChannelKraus(channel(v), a[0]).out();
            case "apply_kraus" -> Qinfo.applyKraus(d, head(a, a.length - 2 * d * d), tail(a, a.length - 2 * d * d));
            case "depolarize" -> Qinfo.depolarize(d, a[0], tail(a, 1));
            case "choi_from_kraus" -> Qinfo.choiFromKraus(d, a);
            case "superoperator_from_kraus" -> Qinfo.superoperatorFromKraus(d, a);
            case "ptm_from_kraus" -> Qinfo.ptmFromKraus(d, a);
            case "kraus_from_choi" -> {
                Qinfo.Counted c = Qinfo.krausFromChoi(d, a);
                yield choiOf(d, c.out(), (int) c.count());
            }
            case "haar_state" -> Qinfo.haarState(d, a);
            case "haar_unitary" -> Qinfo.haarUnitary(d, a);
            default -> null;
        };
    }

    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/fixtures/values.tsv"));
        double eps = Math.ulp(1.0);
        int rows = 0;
        int errors = 0;
        Set<String> skipped = new TreeSet<>();
        StringBuilder failures = new StringBuilder();
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t") || line.isEmpty()) {
                continue;
            }
            String[] c = line.split("\t");
            String want = c[5];
            double[] o = nums(c[6]);
            String at = c[0] + " " + c[1] + " " + c[2] + " ints=" + c[3];
            double[] y;
            try {
                y = run(c[0], c[1], ints(c[3]), nums(c[4]));
            } catch (QinfoException e) {
                if (want.startsWith("InvalidInput:") && e.kind() == ErrorKind.INVALID_INPUT
                        && e.field().equals(want.substring("InvalidInput:".length()))) {
                    errors++;
                    rows++;
                } else if (want.equals("NoValue") && e.kind() == ErrorKind.NO_VALUE) {
                    errors++;
                    rows++;
                } else {
                    failures.append(at).append(": expected ").append(want).append(", got ").append(e).append('\n');
                }
                continue;
            }
            if (y == null) {
                skipped.add(c[0]);
                continue;
            }
            rows++;
            if (!want.equals("-")) {
                failures.append(at).append(": expected error ").append(want).append('\n');
                continue;
            }
            if (y.length < o.length) {
                failures.append(at).append(": result too short\n");
                continue;
            }
            double bound = Double.parseDouble(c[8]) * eps * Double.parseDouble(c[7]);
            double worst = 0;
            for (int k = 0; k < y.length; k++) {
                double w = k < o.length ? o[k] : 0.0;
                if (Double.compare(y[k], w) == 0 && (Double.isNaN(w) || Double.isInfinite(w))) {
                    continue;
                }
                double diff = Math.abs(y[k] - w);
                worst = Double.isNaN(diff) ? Double.POSITIVE_INFINITY : Math.max(worst, diff);
            }
            if (!(worst <= bound)) {
                failures.append(at).append(": error ").append(worst).append(" above ").append(bound).append('\n');
            }
        }
        if (rows < 400) {
            failures.append("only ").append(rows).append(" rows were replayed\n");
        }
        if (failures.length() > 0) {
            throw new AssertionError(failures.toString());
        }
        System.out.println("ReplayTest ok: " + rows + " rows, " + errors + " error rows, not mapped: " + skipped);
    }
}
