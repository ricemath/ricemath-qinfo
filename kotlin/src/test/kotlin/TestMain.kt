import com.ricemath.qinfo.kotlin.ErrorKind
import com.ricemath.qinfo.kotlin.Pauli
import com.ricemath.qinfo.kotlin.Qinfo
import com.ricemath.qinfo.kotlin.QinfoException
import com.ricemath.qinfo.kotlin.QubitChannel
import com.ricemath.qinfo.kotlin.Subsystem
import java.io.File
import kotlin.math.abs
import kotlin.math.ulp

/** Tests of the Kotlin package. Run `main` with one name: coverage, replay, errors or page. */

private fun check(ok: Boolean, what: String) {
    if (!ok) throw AssertionError(what)
}

private fun camel(s: String): String {
    val p = s.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

private const val WRAPPER = "kotlin/src/main/kotlin/com/ricemath/qinfo/kotlin/Qinfo.kt"

private fun headerNames(): List<String> {
    val header = File("capi/include/ricemath_qinfo.h").readText()
    val re = Regex("(?m)^(?:int32_t|const char \\*) (rm_qinfo_\\w+)\\(")
    return re.findAll(header).map { it.groupValues[1] }.toList()
}

/** Every C function has a call in the wrapper or a line in the not-in-this-package table. */
private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "the header parse found no function")
    val wrapper = File(WRAPPER).readLines()
    val reasons = File("kotlin/not-in-this-package.tsv").readLines()
        .filter { it.isNotBlank() }.map { it.split("\t")[0] }.toSet()
    val missing = names.filter { sym ->
        val single = sym.endsWith("_f32")
        val base = if (single) sym.dropLast(4) else sym
        val name = camel(base.removePrefix("rm_qinfo_"))
        val found = wrapper.any { line ->
            val t = line.trim()
            val isFloat = t.contains("Float")
            t.startsWith("fun $name(") && t.contains("JavaQinfo.$name(") && isFloat == single
        }
        !found && sym !in reasons
    }
    check(missing.isEmpty(), "no Kotlin call and no reason for: $missing")
    println("coverage ok: ${names.size} header functions, ${reasons.size} with a reason")
}

private fun errors() {
    val mixed = doubleArrayOf(0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0)
    check(Qinfo.purity(d = 2, rho = mixed) == 0.5, "purity of the mixed qubit")
    try {
        Qinfo.purity(2, doubleArrayOf(1.0, 0.0))
        check(false, "a short matrix must fail")
    } catch (e: QinfoException) {
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind ${e.kind()}")
        check(e.field().isNotEmpty(), "the exception names the input")
        check(e.position() >= 0, "the position is set")
    }
    try {
        Qinfo.purity(2, doubleArrayOf(1.0, 0.0, 0.0))
        check(false, "an odd length must fail")
    } catch (e: QinfoException) {
        check(e.kind() == ErrorKind.INVALID_INPUT, "odd length kind")
    }
    check(Qinfo.purity(2, mixed) == 0.5, "the process goes on after an error")
    check(Qinfo.purity(1, floatArrayOf(1f, 0f)) == 1.0f, "float form")
    val c = Qinfo.qubitChannelKraus(QubitChannel.BIT_FLIP, 0.25)
    check(c.count == 2L && c.out.isNotEmpty(), "result with field names")
    check(Qinfo.hermitianEigen(2, mixed).values.isNotEmpty(), "eigen field names")
    println("errors ok")
}

private fun page() {
    val text = File("kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->"), "the page is still in preparation")
    check(text.contains("## Release notes"), "no release notes")
    val wrapper = File(WRAPPER).readLines()
    val names = wrapper.mapNotNull { Regex("^    fun (\\w+)\\(").find(it)?.groupValues?.get(1) }.toSet()
    check(names.isNotEmpty(), "no wrapper function found")
    val missing = names.filter { !text.contains("`Qinfo.$it`") }
    check(missing.isEmpty(), "no table line on the page for: $missing")
    println("page ok: ${names.size} functions in the table")
}

private fun nums(s: String): DoubleArray =
    if (s == "-") DoubleArray(0) else s.split(";").map { number(it) }.toDoubleArray()

private fun number(s: String): Double = when (s.lowercase()) {
    "nan" -> Double.NaN
    "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY
    "-inf", "-infinity" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

private fun ints(s: String): IntArray =
    if (s == "-") IntArray(0) else s.split(";").map { it.toInt() }.toIntArray()

private fun head(a: DoubleArray, n: Int) = a.copyOfRange(0, minOf(n, a.size))
private fun tail(a: DoubleArray, n: Int) = a.copyOfRange(minOf(n, a.size), a.size)
private fun one(v: Double) = doubleArrayOf(v)
private fun f(a: DoubleArray) = FloatArray(a.size) { a[it].toFloat() }
private fun d(a: FloatArray) = DoubleArray(a.size) { a[it].toDouble() }

private fun channel(s: String) =
    QubitChannel.valueOf(s.replace(Regex("([a-z])([A-Z])"), "$1_$2").uppercase())

private fun paulis(s: String): Array<Pauli> =
    if (s == "-") emptyArray() else Array(s.length) { Pauli.valueOf(s[it].toString()) }

private fun choiOf(d: Int, kraus: DoubleArray, count: Int): DoubleArray {
    val dd = d * d
    val j = DoubleArray(2 * dd * dd + 1)
    j[0] = count.toDouble()
    for (m in 0 until count) {
        val base = m * dd
        for (i in 0 until d) for (k in 0 until d) for (jj in 0 until d) for (l in 0 until d) {
            val at = 1 + 2 * ((i * d + k) * dd + jj * d + l)
            val p = 2 * (base + k * d + i)
            val q = 2 * (base + l * d + jj)
            j[at] += kraus[p] * kraus[q] + kraus[p + 1] * kraus[q + 1]
            j[at + 1] += kraus[p + 1] * kraus[q] - kraus[p] * kraus[q + 1]
        }
    }
    return j
}

/** Values of a row in double precision, or null when the function has no mapping here. */
private fun runDouble(fn: String, v: String, i: IntArray, a: DoubleArray): DoubleArray? {
    val d = if (i.isNotEmpty()) i[0] else 0
    return when (fn) {
        "hermitian_eigenvalues" -> Qinfo.hermitianEigenvalues(d, a)
        "hermitian_eigen" -> Qinfo.hermitianEigen(d, a).values
        "psd_sqrt" -> Qinfo.psdSqrt(d, a)
        "density_from_ket" -> Qinfo.densityFromKet(d, a)
        "purity" -> one(Qinfo.purity(d, a))
        "kron" -> Qinfo.kron(i[0], head(a, 2 * i[0] * i[0]), i[1], tail(a, 2 * i[0] * i[0]))
        "partial_trace" -> Qinfo.partialTrace(i[0], i[1], Subsystem.valueOf(v), a)
        "partial_transpose" -> Qinfo.partialTranspose(i[0], i[1], Subsystem.valueOf(v), a)
        "negativity" -> one(Qinfo.negativity(i[0], i[1], a))
        "log_negativity" -> one(Qinfo.logNegativity(i[0], i[1], a))
        "shannon_entropy" -> one(Qinfo.shannonEntropy(a))
        "von_neumann_entropy" -> one(Qinfo.vonNeumannEntropy(d, a))
        "renyi_entropy" -> one(Qinfo.renyiEntropy(d, a[0], tail(a, 1)))
        "relative_entropy" -> one(Qinfo.relativeEntropy(d, head(a, 2 * d * d), tail(a, 2 * d * d)))
        "fidelity" -> one(Qinfo.fidelity(d, head(a, 2 * d * d), tail(a, 2 * d * d)))
        "trace_distance" -> one(Qinfo.traceDistance(d, head(a, 2 * d * d), tail(a, 2 * d * d)))
        "bures_distance" -> one(Qinfo.buresDistance(d, head(a, 2 * d * d), tail(a, 2 * d * d)))
        "concurrence" -> one(Qinfo.concurrence(a))
        "entanglement_of_formation" -> one(Qinfo.entanglementOfFormation(a))
        "bloch_vector" -> Qinfo.blochVector(a)
        "density_from_bloch" -> Qinfo.densityFromBloch(a)
        "pauli_expectation" -> one(Qinfo.pauliExpectation(paulis(v), a))
        "qubit_channel_kraus" -> Qinfo.qubitChannelKraus(channel(v), a[0]).out
        "apply_kraus" -> Qinfo.applyKraus(d, head(a, a.size - 2 * d * d), tail(a, a.size - 2 * d * d))
        "depolarize" -> Qinfo.depolarize(d, a[0], tail(a, 1))
        "choi_from_kraus" -> Qinfo.choiFromKraus(d, a)
        "superoperator_from_kraus" -> Qinfo.superoperatorFromKraus(d, a)
        "ptm_from_kraus" -> Qinfo.ptmFromKraus(d, a)
        "kraus_from_choi" -> Qinfo.krausFromChoi(d, a).let { choiOf(d, it.out, it.count.toInt()) }
        "haar_state" -> Qinfo.haarState(d, a)
        "haar_unitary" -> Qinfo.haarUnitary(d, a)
        else -> null
    }
}

/** The same rows through the Float forms; the result is widened to double. */
private fun runFloat(fn: String, v: String, i: IntArray, a: DoubleArray): DoubleArray? {
    val d = if (i.isNotEmpty()) i[0] else 0
    val x = f(a)
    fun hd(n: Int) = x.copyOfRange(0, minOf(n, x.size))
    fun tl(n: Int) = x.copyOfRange(minOf(n, x.size), x.size)
    fun o(r: Float) = doubleArrayOf(r.toDouble())
    return when (fn) {
        "hermitian_eigenvalues" -> d(Qinfo.hermitianEigenvalues(d, x))
        "hermitian_eigen" -> d(Qinfo.hermitianEigen(d, x).values)
        "psd_sqrt" -> d(Qinfo.psdSqrt(d, x))
        "density_from_ket" -> d(Qinfo.densityFromKet(d, x))
        "purity" -> o(Qinfo.purity(d, x))
        "kron" -> d(Qinfo.kron(i[0], hd(2 * i[0] * i[0]), i[1], tl(2 * i[0] * i[0])))
        "partial_trace" -> d(Qinfo.partialTrace(i[0], i[1], Subsystem.valueOf(v), x))
        "partial_transpose" -> d(Qinfo.partialTranspose(i[0], i[1], Subsystem.valueOf(v), x))
        "negativity" -> o(Qinfo.negativity(i[0], i[1], x))
        "log_negativity" -> o(Qinfo.logNegativity(i[0], i[1], x))
        "shannon_entropy" -> o(Qinfo.shannonEntropy(x))
        "von_neumann_entropy" -> o(Qinfo.vonNeumannEntropy(d, x))
        "renyi_entropy" -> o(Qinfo.renyiEntropy(d, x[0], tl(1)))
        "relative_entropy" -> o(Qinfo.relativeEntropy(d, hd(2 * d * d), tl(2 * d * d)))
        "fidelity" -> o(Qinfo.fidelity(d, hd(2 * d * d), tl(2 * d * d)))
        "trace_distance" -> o(Qinfo.traceDistance(d, hd(2 * d * d), tl(2 * d * d)))
        "bures_distance" -> o(Qinfo.buresDistance(d, hd(2 * d * d), tl(2 * d * d)))
        "concurrence" -> o(Qinfo.concurrence(x))
        "entanglement_of_formation" -> o(Qinfo.entanglementOfFormation(x))
        "bloch_vector" -> d(Qinfo.blochVector(x))
        "density_from_bloch" -> d(Qinfo.densityFromBloch(x))
        "pauli_expectation" -> o(Qinfo.pauliExpectation(paulis(v), x))
        "qubit_channel_kraus" -> d(Qinfo.qubitChannelKraus(channel(v), x[0]).out)
        "apply_kraus" -> d(Qinfo.applyKraus(d, hd(x.size - 2 * d * d), tl(x.size - 2 * d * d)))
        "depolarize" -> d(Qinfo.depolarize(d, x[0], tl(1)))
        "choi_from_kraus" -> d(Qinfo.choiFromKraus(d, x))
        "superoperator_from_kraus" -> d(Qinfo.superoperatorFromKraus(d, x))
        "ptm_from_kraus" -> d(Qinfo.ptmFromKraus(d, x))
        "kraus_from_choi" -> Qinfo.krausFromChoi(d, x).let { choiOf(d, d(it.out), it.count.toInt()) }
        "haar_state" -> d(Qinfo.haarState(d, x))
        "haar_unitary" -> d(Qinfo.haarUnitary(d, x))
        else -> null
    }
}

private fun replay() {
    val lines = File("tests/fixtures/values.tsv").readLines()
    val epsDouble = 1.0.ulp
    val epsFloat = 1.0f.ulp.toDouble()
    var rows = 0
    var errors = 0
    var floatRows = 0
    val skipped = sortedSetOf<String>()
    val seen = sortedSetOf<String>()
    val failures = StringBuilder()
    for (line in lines) {
        if (line.startsWith("#") || line.startsWith("function\t") || line.isEmpty()) continue
        val c = line.split("\t")
        seen.add(camel(c[0]))
        val want = c[5]
        val o = nums(c[6])
        val at = "${c[0]} ${c[1]} ${c[2]} ints=${c[3]}"
        val y: DoubleArray?
        try {
            y = runDouble(c[0], c[1], ints(c[3]), nums(c[4]))
        } catch (e: QinfoException) {
            val ok = (want.startsWith("InvalidInput:") && e.kind() == ErrorKind.INVALID_INPUT &&
                e.field() == want.removePrefix("InvalidInput:")) ||
                (want == "NoValue" && e.kind() == ErrorKind.NO_VALUE)
            if (ok) { errors++; rows++ } else failures.append("$at: expected $want, got $e\n")
            continue
        }
        if (y == null) { skipped.add(camel(c[0])); continue }
        rows++
        if (want != "-") { failures.append("$at: expected error $want\n"); continue }
        if (y.size < o.size) { failures.append("$at: result too short\n"); continue }
        val factor = c[8].toDouble() * c[7].toDouble()
        compare(y, o, factor * epsDouble, "$at (double)", failures)
        val z = try { runFloat(c[0], c[1], ints(c[3]), nums(c[4])) } catch (e: QinfoException) { null }
        if (z != null && z.size >= o.size) {
            floatRows++
            compare(z, o, factor * epsFloat, "$at (float)", failures)
        }
    }
    if (rows < 400) failures.append("only $rows rows were replayed\n")
    if (failures.isNotEmpty()) throw AssertionError(failures.toString())
    println("replay ok: $rows rows, $errors error rows, $floatRows float rows")
    val wrapper = File(WRAPPER).readLines()
    val all = wrapper.mapNotNull { Regex("^    fun (\\w+)\\(").find(it)?.groupValues?.get(1) }.toSortedSet()
    val noData = all.filter { it !in seen || it in skipped }
    println("replay: no replay data in tests/fixtures/values.tsv (not a failure): $noData")
}

private fun compare(y: DoubleArray, o: DoubleArray, bound: Double, at: String, out: StringBuilder) {
    var worst = 0.0
    for (k in y.indices) {
        val w = if (k < o.size) o[k] else 0.0
        if (y[k].compareTo(w) == 0 && (w.isNaN() || w.isInfinite())) continue
        val diff = abs(y[k] - w)
        worst = if (diff.isNaN()) Double.POSITIVE_INFINITY else maxOf(worst, diff)
    }
    if (!(worst <= bound)) out.append("$at: error $worst above $bound\n")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
