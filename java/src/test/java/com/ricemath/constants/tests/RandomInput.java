package com.ricemath.constants.tests;

import com.ricemath.constants.Codata;
import com.ricemath.constants.CodataF32;
import com.ricemath.constants.Measurement;
import com.ricemath.constants.MeasurementF32;
import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/**
 * Random-input test. The file named by RICEMATH_RANDOM_TABLE (written by tools/random_check.py)
 * has one case on each line: the function, its inputs and the result of the Rust library.
 * The test finds each function of the table by its name. Without the variable it prints one line and passes.
 * With RICEMATH_RANDOM_REQUIRED=1 a missing table or a table with no case for this package is a failure.
 */
public final class RandomInput {
    /** A result of a plain function, rounded one time, is the result of the _f32 form: no difference. */
    static final int F32_PLAIN_ULPS = 0;
    /** The relative limit between an uncertain form and the plain function. */
    static final double UNCERTAIN_RELATIVE_LIMIT = 1e-4;

    private static int failures;

    private RandomInput() { }

    private static String seed = "unknown";

    private static void fail(String function, List<String> inputs, String actual, String expected) {
        failures++;
        if (failures <= 20) {
            System.err.println("FAIL seed " + seed + " " + function + " inputs " + inputs
                + " java " + actual + " expected " + expected);
            System.err.println("repeat with RICEMATH_RANDOM_SEED=" + seed);
        }
    }

    private static String name(String snake) {
        String base = snake;
        String suffix = "";
        if (base.endsWith("_f32")) {
            base = base.substring(0, base.length() - 4);
            suffix = "F32";
        } else if (base.endsWith("_u")) {
            base = base.substring(0, base.length() - 2);
            suffix = "U";
        }
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char ch : base.toCharArray()) {
            if (ch == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(ch) : ch);
                up = false;
            }
        }
        return out + suffix;
    }

    private static Method find(String method, int count) {
        for (Class<?> type : new Class<?>[] {Codata.class, CodataF32.class}) {
            for (Method m : type.getMethods()) {
                if (m.getName().equals(method) && m.getParameterCount() == count
                    && java.lang.reflect.Modifier.isStatic(m.getModifiers())) {
                    return m;
                }
            }
        }
        return null;
    }

    private static Object call(Method m, List<String> inputs) throws IllegalAccessException {
        Object[] args = new Object[inputs.size()];
        for (int i = 0; i < args.length; i++) {
            args[i] = Integer.parseInt(inputs.get(i).substring(2));
        }
        try {
            return m.invoke(null, args);
        } catch (InvocationTargetException e) {
            return e.getCause().toString();
        }
    }

    /** The value of a cell as a double: d: and f: cells hold big-endian bits. */
    private static double number(String cell) {
        if (cell.startsWith("d:")) {
            return Double.longBitsToDouble(Long.parseUnsignedLong(cell.substring(2), 16));
        }
        return Float.intBitsToFloat((int) Long.parseUnsignedLong(cell.substring(2), 16));
    }

    private static boolean same(double a, double b) {
        return Double.doubleToRawLongBits(a) == Double.doubleToRawLongBits(b);
    }

    private static boolean near(double a, double b) {
        return Math.abs(a - b) <= UNCERTAIN_RELATIVE_LIMIT * Math.max(Math.abs(a), Math.abs(b));
    }

    /** Checks one case; returns false when the package has no function of this name. */
    private static boolean check(String function, List<String> inputs, String cell) throws IllegalAccessException {
        Method m = find(name(function), inputs.size());
        if (m == null) {
            return false;
        }
        Object got = call(m, inputs);
        Object plain = null;
        if (function.endsWith("_f32") || function.endsWith("_u")) {
            String base = function.replaceAll("_(f32|u)$", "");
            Method p = find(name(base), inputs.size());
            plain = p == null ? null : call(p, inputs);
        }
        String shown = String.valueOf(got);
        boolean ok;
        if (got instanceof Float f) {
            ok = cell.startsWith("f:") && Float.floatToRawIntBits(f) == (int) Long.parseUnsignedLong(cell.substring(2), 16);
            if (ok && plain instanceof Double d) {
                ok = Float.floatToRawIntBits(f) == Float.floatToRawIntBits((float) (double) d);
            }
        } else if (got instanceof Double d) {
            ok = cell.startsWith("d:") && same(d, number(cell));
        } else if (got instanceof Boolean b) {
            ok = cell.equals("i:" + (b ? 1 : 0));
        } else if (got instanceof Integer n) {
            ok = cell.equals("i:" + n);
        } else if (got instanceof Measurement u) {
            String[] parts = cell.substring(2).split(",");
            ok = same(u.value(), number(parts[0])) && same(u.stdDev(), number(parts[1]));
            if (ok && plain instanceof Double d) {
                ok = near(u.value(), d);
            }
        } else if (got instanceof MeasurementF32 u) {
            String[] parts = cell.substring(2).split(",");
            ok = same(u.value(), number(parts[0])) && same(u.stdDev(), number(parts[1]));
            if (ok && plain instanceof Measurement d) {
                ok = Float.floatToRawIntBits(u.value()) == Float.floatToRawIntBits((float) d.value())
                    && Float.floatToRawIntBits(u.stdDev()) == Float.floatToRawIntBits((float) d.stdDev());
            }
            shown = u.toString();
        } else {
            ok = false;
        }
        if (!ok) {
            fail(function, inputs, shown + (plain == null ? "" : " plain " + plain), cell);
        }
        return true;
    }

    /** Runs the test; the exit code is 0 when all cases agree. */
    public static void main(String[] args) throws IOException, IllegalAccessException {
        String table = System.getenv("RICEMATH_RANDOM_TABLE");
        boolean required = "1".equals(System.getenv("RICEMATH_RANDOM_REQUIRED"));
        if (table == null || table.isEmpty()) {
            if (required) {
                System.err.println("random input test: RICEMATH_RANDOM_TABLE is not set");
                System.exit(1);
            }
            System.out.println("random input test: no RICEMATH_RANDOM_TABLE, skipped");
            return;
        }
        Path path = Path.of(table);
        if (!Files.isRegularFile(path)) {
            System.err.println("random input test: the table " + table + " is missing");
            System.exit(1);
        }
        int cases = 0;
        for (String line : Files.readAllLines(path)) {
            if (line.startsWith("# seed ")) {
                seed = line.substring(7).trim();
                continue;
            }
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            List<String> fields = new ArrayList<>(List.of(line.split("\t")));
            String function = fields.remove(0);
            String cell = fields.remove(fields.size() - 1);
            if (check(function, fields, cell)) {
                cases++;
            }
        }
        if (cases == 0 && required) {
            System.err.println("random input test: the table has no case for java/");
            System.exit(1);
        }
        System.out.println("random input test: seed " + seed + ", " + cases + " cases, " + failures + " failures");
        if (failures > 0) {
            System.err.println("repeat with RICEMATH_RANDOM_SEED=" + seed);
            System.exit(1);
        }
    }
}
