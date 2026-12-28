package com.ricemath.psychro.kotlin

import java.nio.file.Files
import java.nio.file.Path
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.RecordComponent
import kotlin.system.exitProcess

/** Tests of the Kotlin package. Usage: TestMain coverage|replay|errors|page ARGUMENT. */
private val FACADES = listOf("PsychroFunctions", "ComfortFunctions", "ComfortUncertainFunctions", "BulkFunctions")
private val SOURCE = "kotlin/src/main/kotlin/com/ricemath/psychro/kotlin"

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun wrapperText(root: Path): String =
    Files.list(root.resolve(SOURCE)).use { s -> s.sorted().toList() }
        .joinToString("\n") { Files.readString(it) }

private fun headerNames(root: Path): Set<String> {
    val names = sortedSetOf<String>()
    Files.list(root.resolve("capi/generated")).use { s ->
        s.filter { it.fileName.toString() in HEADERS }.forEach {
            Regex("""\b(rm_psychro\w*)\s*\(""").findAll(Files.readString(it)).forEach { m -> names.add(m.groupValues[1]) }
        }
    }
    return names
}

private val HEADERS = setOf("ricemath_psychro.h", "ricemath_psychro_comfort.h",
    "ricemath_psychro_comfort_uncertain.h", "ricemath_psychro_uncertain.h", "ricemath_psychro_whole_task.h")

/** Each C function has a call in a wrapper or a line with a reason in the tsv file. */
private fun coverage(root: Path) {
    val names = headerNames(root)
    if (names.isEmpty()) fail("coverage: no function name was found in the C headers")
    val wrappers = wrapperText(root)
    val reasons = Files.readAllLines(root.resolve("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() }
        .associate { l -> val p = l.split('\t'); p[0] to p.getOrElse(1) { "" } }
    val missing = names.filter { n ->
        !Regex("""`${Regex.escape(n)}`""").containsMatchIn(wrappers) && reasons[n].isNullOrBlank()
    }
    if (missing.isNotEmpty()) fail("coverage: no wrapper and no reason for: " + missing.joinToString(", "))
    val bad = reasons.keys.filter { it !in names }
    if (bad.isNotEmpty()) fail("coverage: the tsv file names no C function: " + bad.joinToString(", "))
    println("coverage: ${names.size - reasons.size} functions have a wrapper call, ${reasons.size} have a reason")
}

private fun num(t: String): Double = when (t.lowercase()) {
    "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY
    "-inf", "-infinity" -> Double.NEGATIVE_INFINITY
    "nan", "+nan", "-nan" -> Double.NaN
    else -> t.toDouble()
}

private fun outputs(r: Any): DoubleArray {
    if (r is Number) return doubleArrayOf(r.toDouble())
    val cs: Array<RecordComponent> = r.javaClass.recordComponents
    return DoubleArray(cs.size) { (cs[it].accessor.invoke(r) as Number).toDouble() }
}

private fun findMethod(name: String, type: Class<*>): java.lang.reflect.Method? {
    val facade = Class.forName("com.ricemath.psychro.kotlin.PsychroFunctions")
    var found: java.lang.reflect.Method? = null
    for (c in facade.methods) {
        if (c.name != name) continue
        if (c.parameterCount > 0 && c.parameterTypes[0] == type) found = c
        if (c.parameterCount == 0) found = c
    }
    return found
}

private fun camel(s: String): String {
    val p = s.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

/** Replay the rows of the C replay table through the Kotlin functions, at the Java tolerances. */
private fun replay(table: String) {
    val failures = mutableListOf<String>()
    val replayed = sortedSetOf<String>()
    var values = 0
    var errors = 0
    var skipped = 0
    for (line in Files.readAllLines(Path.of(table))) {
        val t = line.trim().split(Regex("\\s+"))
        if (t.size < 5 || !(t[0] == "V" || t[0] == "E")) { skipped++; continue }
        val f32 = t[4] == "f32"
        val type: Class<*> = if (f32) Float::class.javaPrimitiveType!! else Double::class.javaPrimitiveType!!
        val mname = camel(t[2] + "_" + t[3])
        val m = findMethod(mname, type)
        if (m == null) { failures.add("${t[1]}: no function $mname"); continue }
        replayed.add(mname)
        val nin = m.parameterCount
        val args = Array<Any>(nin) { val v = num(t[5 + it]); if (f32) v.toFloat() else v }
        try {
            val r = m.invoke(null, *args)
            if (t[0] == "E") { failures.add("${t[1]}: expected an error, got a value"); continue }
            val got = outputs(r)
            val tol = num(t[5 + nin])
            val n = t[6 + nin].toInt()
            for (j in 0 until n) {
                val k = t[7 + nin + 4 * j].toInt()
                var want = num(t[8 + nin + 4 * j])
                val a = num(t[9 + nin + 4 * j])
                val s = num(t[10 + nin + 4 * j])
                val den = a * Math.abs(want) + s
                if (f32) { want = want.toFloat().toDouble(); got[k] = got[k].toFloat().toDouble() }
                val d = Math.abs(got[k] - want)
                val e = if (den > 0) d / den else d
                if (!(e <= tol)) failures.add("${t[1]} $mname output $k: got ${got[k]} want $want")
            }
            values++
        } catch (ex: InvocationTargetException) {
            val pe = ex.cause
            if (pe !is PsychroException || t[0] == "V") { failures.add("${t[1]}: unexpected $pe"); continue }
            val code = t[5 + nin].toInt()
            val want = ErrorKind.values()[(code and 0xff) - 1]
            val idx = if (code >= 256) code / 256 - 1 else -1
            if (pe.kind() != want || pe.inputIndex() != idx) {
                failures.add("${t[1]}: error ${pe.kind()}/${pe.inputIndex()} want $want/$idx")
            }
            errors++
        }
    }
    println("replay: $values value rows, $errors error rows, $skipped other rows skipped")
    for (facade in FACADES) {
        val own = Class.forName("com.ricemath.psychro.kotlin.$facade").methods
            .filter { it.declaringClass.simpleName == facade && !it.name.contains('$') }
            .map { it.name }.toSortedSet()
        val without = own - replayed
        if (without.isNotEmpty()) println("no replay data for $facade (the table has rows for the plain functions only): ${without.size} names, for example ${without.take(3).joinToString(", ")}")
    }
    if (failures.isNotEmpty() || values == 0) {
        failures.take(20).forEach { System.err.println(it) }
        fail("replay FAILED: ${failures.size}")
    }
}

/** A bad input gives a PsychroException with the kind, the function and the input. */
private fun errors() {
    try {
        humRatioFromRelHumSi(tDryBulb = 20.0, relHum = 2.0, pressure = 101325.0)
        fail("errors: no exception for a relative humidity of 2")
    } catch (e: PsychroException) {
        if (e.kind() != ErrorKind.OUT_OF_RANGE || e.inputIndex() != 1 || e.inputName() != "rel_hum") {
            fail("errors: wrong kind or input: ${e.message}")
        }
        if (e.message != "out_of_range in hum_ratio_from_rel_hum_si: input rel_hum (number 1)") fail("errors: message ${e.message}")
    }
    try {
        Measured(1.0, -1.0)
        fail("errors: no exception for a negative standard deviation")
    } catch (e: PsychroException) {
        if (e.kind() != ErrorKind.BAD_STD_DEV) fail("errors: wrong kind ${e.kind()}")
    }
    val r = humRatioFromRelHumSi(tDryBulb = Measured.exact(20.0), relHum = Measured(0.5, 0.01), pressure = Measured.exact(101325.0))
    if (!(r.stdDev() > 0.0)) fail("errors: no standard deviation")
    println("errors: ok")
}

/** The page has no preparation marker, and each table name is a function of the package. */
private fun page(root: Path) {
    val text = Files.readString(root.resolve("kotlin/README.md"))
    if (text.contains("package: in preparation")) fail("page: the preparation marker is still there")
    val begin = text.indexOf("<!-- functions:begin")
    val end = text.indexOf("<!-- functions:end -->")
    if (begin < 0 || end < begin) fail("page: no function table markers")
    val wrappers = wrapperText(root)
    val rows = Regex("""(?m)^\| `(\w+)` \|""").findAll(text.substring(begin, end)).map { it.groupValues[1] }.toList()
    if (rows.isEmpty()) fail("page: the table has no row")
    val missing = rows.filter { !Regex("""\bfun $it\(""").containsMatchIn(wrappers) }
    if (missing.isNotEmpty()) fail("page: not a function of the package: " + missing.joinToString(", "))
    println("page: ${rows.size} table rows")
}

fun main(args: Array<String>) {
    try {
        when (args.getOrNull(0)) {
            "coverage" -> coverage(Path.of(args[1]))
            "replay" -> replay(args[1])
            "errors" -> errors()
            "page" -> page(Path.of(args[1]))
            else -> fail("usage: TestMain coverage|replay|errors|page ARGUMENT")
        }
    } catch (e: Throwable) {
        System.err.println(e.message ?: e.toString())
        exitProcess(1)
    }
}
