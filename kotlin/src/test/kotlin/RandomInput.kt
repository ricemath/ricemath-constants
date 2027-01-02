import com.ricemath.constants.kotlin.Constants
import com.ricemath.constants.kotlin.ConstantsF32
import com.ricemath.constants.kotlin.Measured
import com.ricemath.constants.kotlin.MeasuredF32
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import kotlin.math.abs
import kotlin.math.max
import kotlin.system.exitProcess

/** The relative limit between an uncertain form and the plain function. */
private const val UNCERTAIN_RELATIVE_LIMIT = 1e-4

private var failures = 0
private var seed = "unknown"

private fun fail(function: String, inputs: List<String>, actual: String, expected: String) {
    failures++
    if (failures <= 20) {
        System.err.println("FAIL seed $seed $function inputs $inputs kotlin $actual expected $expected")
        System.err.println("repeat with RICEMATH_RANDOM_SEED=$seed")
    }
}

/** The Kotlin name of a function of the table: camel case, `_f32` gives F32 and `_u` gives U. */
private fun nameOf(snake: String): String {
    var base = snake
    var suffix = ""
    if (base.endsWith("_f32")) {
        base = base.dropLast(4)
        suffix = "F32"
    } else if (base.endsWith("_u")) {
        base = base.dropLast(2)
        suffix = "U"
    }
    val parts = base.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) } + suffix
}

private fun find(name: String, count: Int): Pair<Any, Method>? {
    for (owner in listOf<Any>(Constants, ConstantsF32)) {
        val m = owner.javaClass.methods.firstOrNull { it.name == name && it.parameterCount == count }
        if (m != null) return Pair(owner, m)
    }
    return null
}

private fun call(target: Pair<Any, Method>, inputs: List<String>): Any? {
    val args = inputs.map { it.substring(2).toInt() }.toTypedArray()
    return try {
        target.second.invoke(target.first, *args)
    } catch (e: InvocationTargetException) {
        e.cause.toString()
    }
}

private fun number(cell: String): Double =
    if (cell.startsWith("d:")) java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(cell.substring(2), 16))
    else java.lang.Float.intBitsToFloat(java.lang.Long.parseUnsignedLong(cell.substring(2), 16).toInt()).toDouble()

private fun same(a: Double, b: Double) = java.lang.Double.doubleToRawLongBits(a) == java.lang.Double.doubleToRawLongBits(b)

private fun sameF(a: Float, b: Float) = java.lang.Float.floatToRawIntBits(a) == java.lang.Float.floatToRawIntBits(b)

private fun near(a: Double, b: Double) = abs(a - b) <= UNCERTAIN_RELATIVE_LIMIT * max(abs(a), abs(b))

/** Checks one case; false when this package has no function of this name. */
private fun check(function: String, inputs: List<String>, cell: String): Boolean {
    val target = find(nameOf(function), inputs.size) ?: return false
    val got = call(target, inputs)
    val plain = if (function.endsWith("_f32") || function.endsWith("_u")) {
        find(nameOf(function.replace(Regex("_(f32|u)$"), "")), inputs.size)?.let { call(it, inputs) }
    } else null
    val ok = when (got) {
        is Float -> cell.startsWith("f:") && sameF(got, number(cell).toFloat()) &&
            (plain !is Double || sameF(got, plain.toFloat()))
        is Double -> cell.startsWith("d:") && same(got, number(cell))
        is Boolean -> cell == "i:" + (if (got) 1 else 0)
        is Int -> cell == "i:$got"
        is Measured -> {
            val p = cell.substring(2).split(",")
            same(got.value, number(p[0])) && same(got.stdDev, number(p[1])) && (plain !is Double || near(got.value, plain))
        }
        is MeasuredF32 -> {
            val p = cell.substring(2).split(",")
            sameF(got.value, number(p[0]).toFloat()) && sameF(got.stdDev, number(p[1]).toFloat()) &&
                (plain !is Measured || (sameF(got.value, plain.value.toFloat()) && sameF(got.stdDev, plain.stdDev.toFloat())))
        }
        else -> false
    }
    if (!ok) fail(function, inputs, "$got" + (if (plain == null) "" else " plain $plain"), cell)
    return true
}

/** The random-input test: reads the table named by RICEMATH_RANDOM_TABLE, see the page. */
fun randomInput() {
    val table = System.getenv("RICEMATH_RANDOM_TABLE")
    val required = System.getenv("RICEMATH_RANDOM_REQUIRED") == "1"
    if (table.isNullOrEmpty()) {
        if (required) {
            System.err.println("random input test: RICEMATH_RANDOM_TABLE is not set")
            exitProcess(1)
        }
        println("random input test: no RICEMATH_RANDOM_TABLE, skipped")
        return
    }
    val file = File(table)
    if (!file.isFile) {
        System.err.println("random input test: the table $table is missing")
        exitProcess(1)
    }
    var cases = 0
    for (line in file.readLines()) {
        if (line.startsWith("# seed ")) {
            seed = line.substring(7).trim()
            continue
        }
        if (line.isEmpty() || line.startsWith("#")) continue
        val fields = line.split("\t").toMutableList()
        val function = fields.removeAt(0)
        val cell = fields.removeAt(fields.size - 1)
        if (check(function, fields, cell)) cases++
    }
    if (cases == 0 && required) {
        System.err.println("random input test: the table has no case for kotlin/")
        exitProcess(1)
    }
    println("random input test: seed $seed, $cases cases, $failures failures")
    if (failures > 0) {
        System.err.println("repeat with RICEMATH_RANDOM_SEED=$seed")
        exitProcess(1)
    }
}
