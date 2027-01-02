import com.ricemath.constants.ConstantsException
import com.ricemath.constants.ErrorKind
import com.ricemath.constants.kotlin.Constants
import com.ricemath.constants.kotlin.ConstantsF32
import com.ricemath.constants.kotlin.Measured
import java.io.File
import kotlin.math.abs

private var checks = 0

private fun check(ok: Boolean, what: String) {
    checks++
    if (!ok) throw IllegalStateException("FAIL: $what")
}

private fun root(): File {
    var dir: File? = File("").absoluteFile
    while (dir != null && !File(dir, "capi/include/ricemath_constants.h").exists()) dir = dir.parentFile
    return dir ?: throw IllegalStateException("repository root not found")
}

private fun bits(v: Double): String = "%016x".format(java.lang.Double.doubleToRawLongBits(v))

private fun camel(snake: String): String {
    val p = snake.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun headerNames(root: File): List<String> {
    val text = File(root, "capi/include/ricemath_constants.h").readText()
    return Regex("^int32_t rm_constants_(\\w+)\\(", RegexOption.MULTILINE).findAll(text).map { it.groupValues[1] }.toList()
}

private fun thrown(block: () -> Unit): ConstantsException? =
    try { block(); null } catch (e: ConstantsException) { e }

private fun coverage(root: File) {
    val names = headerNames(root)
    check(names.isNotEmpty(), "the headers have no function")
    val source = File(root, "kotlin/src/main/kotlin/com/ricemath/constants/kotlin").walk()
        .filter { it.extension == "kt" }.joinToString("\n") { it.readText() }
    val skipped = File(root, "kotlin/not-in-this-package.tsv").readLines()
        .filter { it.isNotBlank() && !it.startsWith("#") }.associate { it.substringBefore('\t') to it.substringAfter('\t', "") }
    val missing = names.filter { n -> !source.contains("Codata.${camel(n)}(") && !source.contains("CodataF32.${camel(n)}(") && n !in skipped }
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $missing")
    for ((n, reason) in skipped) check(reason.isNotBlank(), "no reason for $n")
    println("coverage: ${names.size - skipped.size} functions wrapped, ${skipped.size} listed with a reason")
}

private fun table(root: File, name: String): List<Map<String, String>> {
    val lines = File(root, "tests/data/$name").readLines()
    val head = lines[0].split("\t")
    return lines.drop(1).filter { it.isNotEmpty() }.map { l -> head.zip(l.split("\t")).toMap() }
}

private fun named(name: String): Pair<Double, Measured> {
    val f = Constants::class.java.getMethod(name)
    val g = Constants::class.java.getMethod(name + "U")
    return Pair(f.invoke(Constants) as Double, g.invoke(Constants) as Measured)
}

private fun replay() {
    val root = root()
    val rust = System.getenv("RUST_RESULTS")
    check(!rust.isNullOrEmpty(), "RUST_RESULTS is not set (kotlin/gate.sh sets it)")
    val rows = File(rust).readLines().filter { it.isNotEmpty() }.map { it.split("\t") }
    for (r in rows) when (r[0]) {
        "constant" -> {
            val i = r[1].toInt()
            val m = Constants.measured(i)
            check(bits(m.value) == r[3] && bits(m.stdDev) == r[4], "measured ${r[2]}")
            check(bits(Constants.value(i)) == r[3], "value ${r[2]}")
            check(bits(Constants.uncertainty(i)) == r[4], "uncertainty ${r[2]}")
            check(bits(Constants.relativeUncertainty(i)) == r[5], "relative ${r[2]}")
            check(Constants.isExact(i) == (r[6] == "1"), "exact ${r[2]}")
            check(Constants.unit(i) == r[7], "unit ${r[2]}")
            check(Constants.name(i) == r[8], "name ${r[2]}")
            check(Constants.key(i) == r[2], "key ${r[2]}")
            check(Constants.fromKey(r[2]) == i, "from_key ${r[2]}")
            check(Constants.find(r[2]) == i, "find ${r[2]}")
        }
        "year" -> {
            val i = r[1].toInt(); val y = r[2].toInt()
            if (r[3] == "err") {
                check(thrown { Constants.valueIn(i, y) } != null, "year err ${r[1]}")
                check(thrown { Constants.measuredIn(i, y) } != null, "year err ${r[1]}")
                check(thrown { Constants.isExactIn(i, y) } != null, "year err ${r[1]}")
            } else {
                val m = Constants.measuredIn(i, y)
                check(bits(m.value) == r[3] && bits(m.stdDev) == r[4], "measured_in ${r[1]} ${r[2]}")
                check(bits(Constants.valueIn(i, y)) == r[3], "value_in ${r[1]} ${r[2]}")
                check(Constants.isExactIn(i, y) == (r[5] == "1"), "is_exact_in ${r[1]} ${r[2]}")
            }
        }
        "sigma" -> {
            val i = r[1].toInt(); val a = r[2].toInt(); val b = r[3].toInt()
            if (r[4] == "err") check(thrown { Constants.changeInSigma(i, a, b) } != null, "sigma err")
            else check(bits(Constants.changeInSigma(i, a, b)) == r[4], "sigma ${r[1]} ${r[2]} ${r[3]}")
        }
        "named" -> {
            val (plain, u) = named(camel(r[1]))
            check(bits(plain) == r[2], r[1])
            check(bits(u.value) == r[2] && bits(u.stdDev) == r[3], r[1] + "_u")
        }
        "year_main" -> check(Constants.codataYear() == r[1].toInt(), "codata_year")
        "years" -> check(Constants.years().joinToString(prefix = "[", postfix = "]", separator = ",") == r[1].replace(" ", ""), "years")
    }
    check(rows.size > 1000, "enough rows replayed")
    for (row in table(root, "named_constants.tsv")) {
        val want = row.getValue("expected").toDouble()
        val got = named(camel(row.getValue("function"))).first
        check(abs(got - want) <= 1e-15 * abs(want), row.getValue("function"))
        check(Constants.measured(Constants.fromKey(row.getValue("key"))).stdDev == row.getValue("uncertainty").toDouble(), "uncertainty " + row["key"])
    }
    for (row in table(root, "earlier_years.tsv")) {
        val want = row.getValue("expected").toDouble()
        val year = row.getValue("year").toInt()
        val c = Constants.fromKey(row.getValue("key"))
        if (row["kind"] == "value") {
            check(abs(Constants.valueIn(c, year) - want) <= 1e-15 * abs(want), "value_in " + row["key"])
        } else {
            val from = row.getValue("from_year").toInt()
            val m = Constants.measuredIn(c, from)
            val tol = 3e-16 * abs(m.value) / m.stdDev + 1e-12 * abs(want)
            check(abs(Constants.changeInSigma(c, from, year) - want) <= tol, "change_in_sigma " + row["key"])
        }
    }
    println("replay: $checks checks. No float replay: the library has only double forms.")
}

private fun f32(root: File) {
    val f = ConstantsF32
    val c = Constants.fromKey("speed_of_light")
    check(f.speedOfLightF32() == 299792458.0f, "speedOfLightF32")
    check(f.speedOfLightF32() == Constants.speedOfLight().toFloat(), "speedOfLightF32 is the plain value rounded")
    val m = f.measuredInF32(Constants.fromKey("planck"), 2018)
    val p = Constants.measuredIn(Constants.fromKey("planck"), 2018)
    check(m.value == p.value.toFloat() && m.stdDev == p.stdDev.toFloat(), "measuredInF32")
    check(f.valueInF32(c, 2018) == Constants.valueIn(c, 2018).toFloat(), "valueInF32")
    check(f.changeInSigmaF32(Constants.fromKey("planck"), 2014, 2018) == Constants.changeInSigma(Constants.fromKey("planck"), 2014, 2018).toFloat(), "changeInSigmaF32")
    check(thrown { f.valueInF32(0, 2000) }?.argument() == "year", "valueInF32 year without adjustment")
    check(thrown { f.valueInF32(0, 65536) }?.argument() == "year", "valueInF32 year 65536")
    check(thrown { f.valueInF32(-1, 2018) } != null, "valueInF32 bad constant")
    // Every F32 function of the header is in the class.
    for (n in headerNames(root).filter { it.endsWith("_f32") }) {
        check(ConstantsF32::class.java.methods.any { it.name == camel(n) }, "ConstantsF32 lacks ${camel(n)}")
    }
    println("f32: ok")
}

private fun errors() {
    val e = thrown { Constants.valueIn(0, 2018) }
    check(e != null && e.kind() == ErrorKind.INVALID_INPUT && e.argument() == "year", "valueIn 2018")
    check(e!!.reason() == "the library has no adjustment of this year, see `years()`", "reason text of the page")
    check(thrown { Constants.value(-1) }?.kind() == ErrorKind.INVALID_INPUT, "value(-1)")
    check(thrown { Constants.valueIn(0, 65536) }?.argument() == "year", "year 65536")
    check(thrown { Constants.changeInSigma(0, 2022, 2014) }?.argument() == "from_year", "from_year")
    check(thrown { Constants.changeInSigma(0, 2014, 2018) }?.argument() == "to_year", "to_year")
    check(thrown { Constants.find("no such constant") }?.argument() == "text", "find")
    check(thrown { Constants.fromKey("Planck") } != null, "from_key case")
    check(Constants.value(Constants.fromKey("speed_of_light")) == 299792458.0, "works after errors")
    check(Constants.search().size == Constants.list().size, "search default matches all")
    check(Constants.speedOfLightU() == Measured(299792458.0, 0.0), "data class equality")
    check(Constants.measured(constant = Constants.fromKey("electron_mass")).value > 0.0, "named argument")
    println("errors: ok")
}

private fun page(root: File) {
    val text = File(root, "kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->"), "page still says in preparation")
    for (h in listOf("## Install", "## Example", "## Errors", "## Functions", "## Release notes")) check(text.contains("\n$h"), "page lacks $h")
    val names = headerNames(root).map { camel(it) }
    val skipped = File(root, "kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() && !it.startsWith("#") }.map { it.substringBefore('\t') }
    check(text.contains("\n## Number types"), "page lacks ## Number types")
    for (n in names) check(text.contains("`$n(") || n.endsWith("F32") || n in skipped.map { camel(it) }, "page lacks $n")
    for (bad in listOf("Maven Central", "Packagist", "NuGet")) check(!text.contains(bad), "page names $bad")
    println("page: ok")
}

fun main(args: Array<String>) {
    val root = root()
    when (args.firstOrNull()) {
        "coverage" -> coverage(root)
        "replay" -> replay()
        "errors" -> errors()
        "f32" -> f32(root)
        "random" -> randomInput()
        "page" -> page(root)
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
