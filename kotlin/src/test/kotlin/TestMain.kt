import com.ricemath.ellipticmodular.Complex
import com.ricemath.ellipticmodular.ComplexF32
import com.ricemath.ellipticmodular.EllipticException
import com.ricemath.ellipticmodular.ErrorKind
import com.ricemath.ellipticmodular.Measured
import com.ricemath.ellipticmodular.kotlin.Elliptic
import com.ricemath.ellipticmodular.kotlin.complex
import com.ricemath.ellipticmodular.kotlin.measured
import java.io.File
import kotlin.math.hypot
import kotlin.math.pow

/** The tests of the Kotlin package. The first argument is the test name. */

private val failures = ArrayList<String>()

private fun fail(text: String) {
    failures.add(text)
}

private fun camel(snake: String): String {
    val p = snake.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun num(s: String): Double =
    when (s.lowercase()) {
        "nan" -> Double.NaN
        "inf" -> Double.POSITIVE_INFINITY
        "-inf" -> Double.NEGATIVE_INFINITY
        else -> s.toDouble()
    }

private fun opt(s: String): Double = if (s == "-") 0.0 else num(s)

private fun parts(z: Complex) = doubleArrayOf(z.re(), z.im())

private fun parts(z: ComplexF32) = doubleArrayOf(z.re().toDouble(), z.im().toDouble())

/** Names of the functions that the replay called. */
private val replayed = HashSet<String>()

private fun call64(f: String, a: Double, ai: Double, b: Double, bi: Double): DoubleArray {
    val z = complex(a, ai)
    val q = complex(b, bi)
    return when (f) {
        "ellipk" -> doubleArrayOf(Elliptic.ellipk(m = a), 0.0)
        "ellipe" -> doubleArrayOf(Elliptic.ellipe(m = a), 0.0)
        "nome" -> doubleArrayOf(Elliptic.nome(m = a), 0.0)
        "parameter_from_nome" -> doubleArrayOf(Elliptic.parameterFromNome(q = a), 0.0)
        "jacobi_sn" -> doubleArrayOf(Elliptic.jacobiSn(u = a, m = b), 0.0)
        "jacobi_cn" -> doubleArrayOf(Elliptic.jacobiCn(u = a, m = b), 0.0)
        "jacobi_dn" -> doubleArrayOf(Elliptic.jacobiDn(u = a, m = b), 0.0)
        "jacobi_am" -> doubleArrayOf(Elliptic.jacobiAm(u = a, m = b), 0.0)
        "jacobi_sn_complex" -> parts(Elliptic.jacobiSnComplex(z, b))
        "jacobi_cn_complex" -> parts(Elliptic.jacobiCnComplex(z, b))
        "jacobi_dn_complex" -> parts(Elliptic.jacobiDnComplex(z, b))
        "theta1" -> parts(Elliptic.theta1(z, q))
        "theta2" -> parts(Elliptic.theta2(z, q))
        "theta3" -> parts(Elliptic.theta3(z, q))
        "theta4" -> parts(Elliptic.theta4(z, q))
        "dedekind_eta" -> parts(Elliptic.dedekindEta(z))
        "eisenstein_e4" -> parts(Elliptic.eisensteinE4(z))
        "eisenstein_e6" -> parts(Elliptic.eisensteinE6(z))
        "modular_discriminant" -> parts(Elliptic.modularDiscriminant(z))
        "klein_j" -> parts(Elliptic.kleinJ(z))
        else -> throw IllegalStateException("unknown function $f")
    }
}

private fun call32(f: String, a: Double, ai: Double, b: Double, bi: Double): DoubleArray {
    val fa = a.toFloat()
    val fb = b.toFloat()
    val z = ComplexF32(fa, ai.toFloat())
    val q = ComplexF32(fb, bi.toFloat())
    return when (f) {
        "ellipk" -> doubleArrayOf(Elliptic.ellipk(m = fa).toDouble(), 0.0)
        "ellipe" -> doubleArrayOf(Elliptic.ellipe(m = fa).toDouble(), 0.0)
        "nome" -> doubleArrayOf(Elliptic.nome(m = fa).toDouble(), 0.0)
        "parameter_from_nome" -> doubleArrayOf(Elliptic.parameterFromNome(q = fa).toDouble(), 0.0)
        "jacobi_sn" -> doubleArrayOf(Elliptic.jacobiSn(u = fa, m = fb).toDouble(), 0.0)
        "jacobi_cn" -> doubleArrayOf(Elliptic.jacobiCn(u = fa, m = fb).toDouble(), 0.0)
        "jacobi_dn" -> doubleArrayOf(Elliptic.jacobiDn(u = fa, m = fb).toDouble(), 0.0)
        "jacobi_am" -> doubleArrayOf(Elliptic.jacobiAm(u = fa, m = fb).toDouble(), 0.0)
        "jacobi_sn_complex" -> parts(Elliptic.jacobiSnComplex(z, fb))
        "jacobi_cn_complex" -> parts(Elliptic.jacobiCnComplex(z, fb))
        "jacobi_dn_complex" -> parts(Elliptic.jacobiDnComplex(z, fb))
        "theta1" -> parts(Elliptic.theta1(z, q))
        "theta2" -> parts(Elliptic.theta2(z, q))
        "theta3" -> parts(Elliptic.theta3(z, q))
        "theta4" -> parts(Elliptic.theta4(z, q))
        "dedekind_eta" -> parts(Elliptic.dedekindEta(z))
        "eisenstein_e4" -> parts(Elliptic.eisensteinE4(z))
        "eisenstein_e6" -> parts(Elliptic.eisensteinE6(z))
        "modular_discriminant" -> parts(Elliptic.modularDiscriminant(z))
        "klein_j" -> parts(Elliptic.kleinJ(z))
        else -> throw IllegalStateException("unknown function $f")
    }
}

private fun errorMatches(e: EllipticException, expected: String): Boolean {
    val p = expected.split(":", limit = 2)
    val kind =
        when (p[0]) {
            "NoValue" -> ErrorKind.NO_VALUE
            "InvalidInput" -> ErrorKind.INVALID_INPUT
            "Unsupported" -> ErrorKind.UNSUPPORTED
            else -> throw IllegalStateException("unknown error $expected")
        }
    return e.kind() == kind && (p.size < 2 || p[1] == e.field())
}

private fun rows(file: File): List<List<String>> =
    file.readLines()
        .filter { it.isNotEmpty() && !it.startsWith("#") }
        .drop(1)
        .map { it.split("\t") }

private fun values(file: File, f32: Boolean): Int {
    val eps = if (f32) 2.0.pow(-23) else 2.0.pow(-52)
    var count = 0
    for (r in rows(file)) {
        count++
        val a = opt(r[1])
        val ai = opt(r[2])
        val b = opt(r[3])
        val bi = opt(r[4])
        val err = r[10]
        val label = file.name + ": " + r.joinToString(" ")
        replayed.add(camel(r[0]))
        try {
            val y = if (f32) call32(r[0], a, ai, b, bi) else call64(r[0], a, ai, b, bi)
            if (err != "-") {
                fail("$label should fail with $err")
                continue
            }
            val dist = hypot(y[0] - num(r[5]), y[1] - opt(r[6]))
            if (!(dist <= num(r[8]) * eps * num(r[7]))) {
                fail("$label got ${y[0]} ${y[1]}")
            }
        } catch (e: EllipticException) {
            if (err == "-" || !errorMatches(e, err)) {
                fail("$label threw ${e.message}")
            }
        }
    }
    return count
}

private fun reductions(file: File, f32: Boolean): Int {
    val eps = if (f32) 2.0.pow(-23) else 2.0.pow(-52)
    var count = 0
    replayed.add("reduceTau")
    replayed.add("automorphyFactor")
    for (r in rows(file)) {
        count++
        val label = file.name + ": " + r.joinToString(" ")
        try {
            val tre = num(r[0])
            val tim = num(r[1])
            val t: DoubleArray
            val m = LongArray(4)
            val root: Int
            if (f32) {
                val x = Elliptic.reduceTau(ComplexF32(tre.toFloat(), tim.toFloat()))
                t = parts(x.tau())
                m[0] = x.a(); m[1] = x.b(); m[2] = x.c(); m[3] = x.d()
                root = x.etaRoot()
            } else {
                val x = Elliptic.reduceTau(complex(tre, tim))
                t = parts(x.tau())
                m[0] = x.a(); m[1] = x.b(); m[2] = x.c(); m[3] = x.d()
                root = x.etaRoot()
                val f = Elliptic.automorphyFactor(x, complex(tre, tim))
                val ex = complex(m[2] * tre + m[3], m[2] * tim)
                if (hypot(f.re() - ex.re(), f.im() - ex.im()) > 1e-9 * (1 + kotlin.math.abs(m[2] * tre))) {
                    fail("$label automorphy factor $f")
                }
            }
            if (r[12] != "-") {
                fail("$label should fail with ${r[12]}")
                continue
            }
            val dist = hypot(t[0] - num(r[2]), t[1] - num(r[3]))
            if (!(dist <= num(r[10]) * eps * num(r[9]))) {
                fail("$label got ${t[0]} ${t[1]}")
            }
            if (m[0] * m[3] - m[1] * m[2] != 1L) {
                fail("$label determinant is not 1")
            }
            if (r[11] == "1" && (m[0] != r[4].toLong() || m[1] != r[5].toLong() ||
                    m[2] != r[6].toLong() || m[3] != r[7].toLong() || root != r[8].toInt())) {
                fail("$label matrix differs")
            }
        } catch (e: EllipticException) {
            if (r[12] == "-") {
                fail("$label threw ${e.message}")
            }
        }
    }
    return count
}

private fun wrapperNames(): List<java.lang.reflect.Method> =
    Class.forName("com.ricemath.ellipticmodular.kotlin.Elliptic").methods
        .filter { it.declaringClass.name == "com.ricemath.ellipticmodular.kotlin.Elliptic" && '$' !in it.name }

private fun replay() {
    val dir = File(System.getProperty("ricemath.fixtures", "tests/fixtures"))
    var n = values(File(dir, "values.tsv"), false)
    n += values(File(dir, "values_f32.tsv"), true)
    n += reductions(File(dir, "reduce.tsv"), false)
    n += reductions(File(dir, "reduce_f32.tsv"), true)
    if (n < 1000) {
        fail("too few rows replayed: $n")
    }
    val all = wrapperNames().map { it.name }.toSortedSet()
    for (name in all - replayed) {
        println("no replay data for $name: the fixture tables have no row for this function")
    }
    println("replay: $n rows, ${replayed.size} functions")
}

private fun expectError(call: () -> Unit): EllipticException {
    try {
        call()
    } catch (e: EllipticException) {
        return e
    }
    throw AssertionError("no exception")
}

private fun errors() {
    var e = expectError { Elliptic.ellipk(m = 2.0) }
    if (e.kind() != ErrorKind.INVALID_INPUT) fail("kind of ellipk(2) is ${e.kind()}")
    if (e.field() != "m") fail("field is ${e.field()}")
    if (!e.position().isPresent || e.position().asInt != 0) fail("position is ${e.position()}")
    if (e.reason().isEmpty() || !e.message!!.contains("invalid_input")) fail("message ${e.message}")
    e = expectError { Elliptic.ellipk(m = 1.0) }
    if (e.kind() != ErrorKind.NO_VALUE) fail("kind of ellipk(1) is ${e.kind()}")
    e = expectError { Elliptic.ellipk(m = Double.NaN) }
    if (e.kind() != ErrorKind.INVALID_INPUT) fail("kind of ellipk(NaN) is ${e.kind()}")
    e = expectError { Elliptic.theta3(complex(0.1), complex(0.99)) }
    if (e.kind() != ErrorKind.UNSUPPORTED || e.field() != "q") fail("theta3 error ${e.message}")
    e = expectError { measured(1.0, stdDev = -1.0) }
    if (e.kind() != ErrorKind.BAD_STD_DEV) fail("kind of a negative std dev is ${e.kind()}")
    val k = Elliptic.ellipk(measured(0.5, stdDev = 0.01))
    if (k.value() != Elliptic.ellipk(m = 0.5)) fail("measured value differs from the plain value")
    if (!(k.stdDev() > 0.0)) fail("std dev of a measured result is ${k.stdDev()}")
    val exact: Measured = measured(0.5)
    if (exact.stdDev() != 0.0) fail("default stdDev is ${exact.stdDev()}")
    println("errors: ok")
}

private fun readText(property: String, default: String): String =
    File(System.getProperty(property, default)).readText()

private fun coverage() {
    val dir = System.getProperty("ricemath.headers", "capi/include")
    val names = sortedSetOf<String>()
    val rx = Regex("(?m)^[A-Za-z_0-9 *]*?\\b(rm_elliptic_\\w+)\\(")
    for (h in listOf("ricemath_elliptic.h", "ricemath_elliptic_uncertain.h")) {
        for (m in rx.findAll(File(dir, h).readText())) {
            names.add(m.groupValues[1].removePrefix("rm_elliptic_"))
        }
    }
    if (names.isEmpty()) {
        fail("the header parse found no function")
        return
    }
    val reasons = HashMap<String, String>()
    File(System.getProperty("ricemath.reasons", "kotlin/not-in-this-package.tsv"))
        .readLines()
        .filter { it.isNotBlank() && !it.startsWith("#") }
        .forEach {
            val p = it.split("\t", limit = 2)
            if (p.size < 2 || p[1].isBlank()) fail("no reason in the line: $it")
            reasons[p[0]] = p.getOrElse(1) { "" }
        }
    for (r in reasons.keys) {
        if (r !in names) fail("not-in-this-package.tsv names $r, which is not in the headers")
    }
    val methods = wrapperNames()
    var covered = 0
    for (name in names) {
        if (name in reasons) continue
        val f32 = name.endsWith("_f32")
        val found =
            when {
                name.endsWith("_propagate") -> methods.any { it.name == "propagate" }
                name.endsWith("_u") -> {
                    val base = camel(name.removeSuffix("_u"))
                    methods.any { it.name == base && it.parameterTypes.firstOrNull() == Measured::class.java }
                }
                else -> {
                    val base = camel(if (f32) name.removeSuffix("_f32") else name)
                    methods.any {
                        val single = it.returnType == Float::class.javaPrimitiveType ||
                            it.returnType.simpleName.endsWith("F32")
                        it.name == base && single == f32 && it.parameterTypes.none { p -> p == Measured::class.java }
                    }
                }
            }
        if (found) covered++ else fail("no Kotlin call and no line in not-in-this-package.tsv for $name")
    }
    println("coverage: ${names.size} functions in the headers, $covered with a call, ${reasons.size} with a reason")
}

private fun page() {
    val text = readText("ricemath.readme", "kotlin/README.md")
    if ("<!-- package: in preparation -->" in text) fail("the page still says: in preparation")
    for (bad in listOf("Maven Central", "Packagist", "NuGet", "Swift Package Index")) {
        val line = text.lines().firstOrNull { bad in it && "not " !in it }
        if (line != null) fail("the page names $bad: $line")
    }
    val headings = text.lines().filter { it.startsWith("### ") }.map { it.removePrefix("### ") }.toSet()
    val table = text.lines().filter { it.startsWith("| `") }
    val names = wrapperNames().map { it.name }.toSortedSet()
    for (n in names) {
        if (n !in headings) fail("the page has no section for $n")
        if (table.none { it.startsWith("| `$n(") }) fail("the table of the page has no line for $n")
    }
    if (!text.contains("## Release notes")) fail("the page has no Release notes")
    println("page: ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
    if (failures.isNotEmpty()) {
        failures.take(20).forEach(System.err::println)
        throw IllegalStateException("${args[0]} FAILED: ${failures.size} faults")
    }
    println("${args[0]} ok")
}
