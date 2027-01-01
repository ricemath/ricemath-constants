package com.ricemath.constants.tests;

import com.ricemath.constants.Codata;
import com.ricemath.constants.CodataF32;
import com.ricemath.constants.MeasurementF32;
import com.ricemath.constants.ConstantsException;
import com.ricemath.constants.ErrorKind;
import com.ricemath.constants.Measurement;
import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Plain Java tests. Exit code 0 when all pass, 1 otherwise. Environment: RICEMATH_CONSTANTS_LIB or the
 * property ricemath.constants.lib (the C library) and RUST_RESULTS (the file that
 * `cargo run -p ricemath-constants-wasm --example rust_results` prints).
 */
public final class Main {
    private static int failures;
    private static int checks;

    private Main() { }

    private static synchronized void check(boolean ok, String what) {
        checks++;
        if (!ok) {
            failures++;
            if (failures <= 20) {
                System.err.println("FAIL: " + what);
            }
        }
    }

    private static Path root() {
        Path dir = Path.of("").toAbsolutePath();
        while (dir != null && !Files.exists(dir.resolve("capi/include/ricemath_constants.h"))) {
            dir = dir.getParent();
        }
        if (dir == null) {
            throw new IllegalStateException("repository root not found");
        }
        return dir;
    }

    private static String bits(double v) {
        return String.format("%016x", Double.doubleToRawLongBits(v));
    }

    private static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    /** Each omitted C call has an explicit reason on the user page. */
    private static final Map<String, String> NOT_BOUND = new HashMap<>();
    static {
        NOT_BOUND.put("change_in_sigma_batch", "Java has no buffer binding for this call; use a loop over `Codata.changeInSigma`.");
        NOT_BOUND.put("value_in_batch", "Java has no buffer binding for this call; use a loop over `Codata.valueIn`.");
        NOT_BOUND.put("relative_uncertainty_batch", "Java has no buffer binding for this call; use a loop over `Codata.relativeUncertainty`.");
        NOT_BOUND.put("uncertainty_batch", "Java has no buffer binding for this call; use a loop over `Codata.uncertainty`.");
        NOT_BOUND.put("value_batch", "Java has no buffer binding for this call; use a loop over `Codata.value`.");
    }

    private static void coverage(Path root) throws IOException {
        String header = Files.readString(root.resolve("capi/include/ricemath_constants.h"));
        String readme = Files.readString(root.resolve("java/README.md"));
        Set<String> methods = new HashSet<>();
        for (Method m : Codata.class.getMethods()) {
            methods.add(m.getName());
        }
        for (Method m : CodataF32.class.getMethods()) {
            methods.add(m.getName());
        }
        check(readme.contains("## Number types"), "README has no Number types section");
        Matcher m = Pattern.compile("^int32_t rm_constants_(\\w+)\\(", Pattern.MULTILINE).matcher(header);
        int n = 0;
        while (m.find()) {
            String name = m.group(1);
            n++;
            boolean listed = NOT_BOUND.containsKey(name);
            check(methods.contains(camel(name)) || listed, "no Java method for rm_constants_" + name);
            check(readme.contains("`" + camel(name) + "(") || listed || name.endsWith("_f32"),
                "README lacks " + camel(name));
        }
        check(n >= 50, "header has functions");
        for (Map.Entry<String, String> entry : NOT_BOUND.entrySet()) {
            String name = entry.getKey();
            check(header.contains("int32_t rm_constants_" + name + "("),
                "omitted function is absent from the C header: " + name);
            check(readme.contains(name), "README lacks the reason for " + name);
            check(readme.contains(entry.getValue()), "README lacks the stated reason for " + name);
        }
    }

    /** The first constant that is not exact in 2010 and 2014 (a change in sigma needs an uncertainty). */
    private static int measuredConstant() {
        for (int c = 0; ; c++) {
            try {
                if (!Codata.isExactIn(c, 2010) && !Codata.isExactIn(c, 2014)) {
                    return c;
                }
            } catch (ConstantsException e) {
                continue; // the constant is not in both adjustments
            }
        }
    }

    /** Each single-precision form is the plain result rounded one time (the example: constant 1, years 2010 and 2014). */
    private static void singleForms() throws ReflectiveOperationException {
        int forms = 0;
        for (Method m : CodataF32.class.getMethods()) {
            String name = m.getName();
            if (!name.endsWith("F32") || m.getDeclaringClass() != CodataF32.class) {
                continue;
            }
            String plainName = name.substring(0, name.length() - 3);
            Object[] args = new Object[m.getParameterCount()];
            for (int i = 0; i < args.length; i++) {
                args[i] = i == 0 ? measuredConstant() : (i == 1 ? 2010 : 2014);
            }
            Object form = m.invoke(null, args);
            Object plain = Codata.class.getMethod(plainName, m.getParameterTypes()).invoke(null, args);
            forms++;
            if (form instanceof Float f) {
                check(f == (float) (double) (Double) plain, name + " is the plain result rounded one time");
            } else if (form instanceof MeasurementF32 u) {
                Measurement d = (Measurement) plain;
                check(u.value() == (float) d.value() && u.stdDev() == (float) d.stdDev(), name + " rounds the pair");
            } else {
                check(false, name + " has an unknown result type");
            }
        }
        check(forms == 23, "the header has 23 single-precision forms, java has " + forms);
        rejected(() -> CodataF32.valueInF32(1, 70000), "year", "a year above 65535");
    }

    private static ConstantsException throwing(Runnable r) {
        try {
            r.run();
        } catch (ConstantsException e) {
            return e;
        }
        return null;
    }

    private static Object call(String name) throws ReflectiveOperationException {
        return Codata.class.getMethod(name).invoke(null);
    }

    private static void replay(String path) throws IOException, ReflectiveOperationException {
        List<String[]> rows = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of(path))) {
            if (!line.isEmpty()) {
                rows.add(line.split("\t"));
            }
        }
        for (String[] r : rows) {
            switch (r[0]) {
                case "constant" -> {
                    int i = Integer.parseInt(r[1]);
                    Measurement m = Codata.measured(i);
                    check(bits(m.value()).equals(r[3]) && bits(m.stdDev()).equals(r[4]), "measured " + r[2]);
                    check(bits(Codata.value(i)).equals(r[3]), "value " + r[2]);
                    check(bits(Codata.uncertainty(i)).equals(r[4]), "uncertainty " + r[2]);
                    check(bits(Codata.relativeUncertainty(i)).equals(r[5]), "relative " + r[2]);
                    check(Codata.isExact(i) == r[6].equals("1"), "exact " + r[2]);
                    check(Codata.unit(i).equals(r[7]), "unit " + r[2]);
                    check(Codata.name(i).equals(r[8]), "name " + r[2]);
                    check(Codata.key(i).equals(r[2]), "key " + r[2]);
                    check(Codata.fromKey(r[2]) == i, "from_key " + r[2]);
                    check(Codata.find(r[2]) == i, "find " + r[2]);
                }
                case "year" -> {
                    int i = Integer.parseInt(r[1]);
                    int y = Integer.parseInt(r[2]);
                    if (r[3].equals("err")) {
                        check(throwing(() -> Codata.valueIn(i, y)) != null, "year err " + r[1]);
                        check(throwing(() -> Codata.measuredIn(i, y)) != null, "year err " + r[1]);
                        check(throwing(() -> Codata.isExactIn(i, y)) != null, "year err " + r[1]);
                    } else {
                        Measurement m = Codata.measuredIn(i, y);
                        check(bits(m.value()).equals(r[3]) && bits(m.stdDev()).equals(r[4]), "measured_in " + r[1] + " " + r[2]);
                        check(bits(Codata.valueIn(i, y)).equals(r[3]), "value_in " + r[1] + " " + r[2]);
                        check(Codata.isExactIn(i, y) == r[5].equals("1"), "is_exact_in " + r[1] + " " + r[2]);
                    }
                }
                case "sigma" -> {
                    int i = Integer.parseInt(r[1]);
                    int a = Integer.parseInt(r[2]);
                    int b = Integer.parseInt(r[3]);
                    if (r[4].equals("err")) {
                        check(throwing(() -> Codata.changeInSigma(i, a, b)) != null, "sigma err");
                    } else {
                        check(bits(Codata.changeInSigma(i, a, b)).equals(r[4]), "sigma " + r[1] + " " + r[2] + " " + r[3]);
                    }
                }
                case "named" -> {
                    double plain = (Double) call(camel(r[1]));
                    Measurement u = (Measurement) call(camel(r[1]) + "U");
                    check(bits(plain).equals(r[2]), r[1]);
                    check(bits(u.value()).equals(r[2]) && bits(u.stdDev()).equals(r[3]), r[1] + "_u");
                }
                case "year_main" -> check(Codata.codataYear() == Integer.parseInt(r[1]), "codata_year");
                case "years" -> check(Arrays.toString(Codata.years()).replace(" ", "").equals(r[1].replace(" ", "")), "years");
                default -> { }
            }
        }
        check(rows.size() > 1000, "enough rows replayed");
    }

    private static List<Map<String, String>> table(Path root, String name) throws IOException {
        List<String> lines = Files.readAllLines(root.resolve("tests/data").resolve(name));
        String[] head = lines.get(0).split("\t");
        List<Map<String, String>> out = new ArrayList<>();
        for (String line : lines.subList(1, lines.size())) {
            if (line.isEmpty()) {
                continue;
            }
            String[] f = line.split("\t");
            Map<String, String> row = new HashMap<>();
            for (int i = 0; i < head.length; i++) {
                row.put(head[i], f[i]);
            }
            out.add(row);
        }
        return out;
    }

    private static void fixtures(Path root) throws IOException, ReflectiveOperationException {
        for (Map<String, String> row : table(root, "named_constants.tsv")) {
            double want = Double.parseDouble(row.get("expected"));
            double got = (Double) call(camel(row.get("function")));
            check(Math.abs(got - want) <= 1e-15 * Math.abs(want), row.get("function"));
            check(Codata.measured(Codata.fromKey(row.get("key"))).stdDev() == Double.parseDouble(row.get("uncertainty")),
                "uncertainty " + row.get("key"));
        }
        for (Map<String, String> row : table(root, "earlier_years.tsv")) {
            double want = Double.parseDouble(row.get("expected"));
            int year = Integer.parseInt(row.get("year"));
            int c = Codata.fromKey(row.get("key"));
            if (row.get("kind").equals("value")) {
                check(Math.abs(Codata.valueIn(c, year) - want) <= 1e-15 * Math.abs(want), "value_in " + row.get("key"));
            } else {
                int from = Integer.parseInt(row.get("from_year"));
                Measurement m = Codata.measuredIn(c, from);
                double tol = 3e-16 * Math.abs(m.value()) / m.stdDev() + 1e-12 * Math.abs(want);
                check(Math.abs(Codata.changeInSigma(c, from, year) - want) <= tol, "change_in_sigma " + row.get("key"));
            }
        }
        for (Map<String, String> row : table(root, "codata_relations.tsv")) {
            check(Codata.key(Codata.fromKey(row.get("key"))).equals(row.get("key")), "relation " + row.get("key"));
        }
    }

    private static void rejected(Runnable r, String argument, String what) {
        ConstantsException e = throwing(r);
        check(e != null, what + " throws");
        if (e != null) {
            check(e.argument().equals(argument), what + ": argument '" + e.argument() + "' != '" + argument + "'");
            check(!e.reason().isEmpty(), what + ": reason");
            check(e.getMessage().contains(argument), what + ": message");
        }
    }

    private static void errors() {
        rejected(() -> Codata.value(100000), "c", "value(100000)");
        ConstantsException big = throwing(() -> Codata.value(-1));
        check(big != null && big.kind() == ErrorKind.INVALID_INPUT, "kind INVALID_INPUT");
        rejected(() -> Codata.valueIn(0, 2018), "year", "value_in 2018");
        ConstantsException y = throwing(() -> Codata.valueIn(0, 2018));
        check(y != null && y.reason().equals("the library has no adjustment of this year, see `years()`"), "reason text of the README");
        check(String.format("%.10E", Codata.measured(Codata.fromKey("electron_mass")).value()).equals("9.1093837139E-31"), "README example");
        rejected(() -> Codata.valueIn(0, 65000), "year", "value_in 65000");
        rejected(() -> Codata.valueIn(0, 65536), "year", "value_in 65536");
        rejected(() -> Codata.valueIn(0, -1), "year", "value_in -1");
        rejected(() -> Codata.changeInSigma(0, 2022, 2014), "from_year", "sigma from");
        rejected(() -> Codata.changeInSigma(0, 2014, 2018), "to_year", "sigma to");
        rejected(() -> Codata.find("no such constant"), "text", "find");
        rejected(() -> Codata.fromKey("Planck"), "text", "from_key case");
        rejected(() -> Codata.find("x".repeat(300)), "text", "find long");
        for (int n = 0; n < 2000; n++) {
            check(throwing(() -> Codata.find("nope")) != null, "find nope");
            Codata.name(n % 200 % Codata.list().length);
        }
        check(Codata.value(Codata.fromKey("speed_of_light")) == 299792458.0, "works after errors");
        check(Codata.search("").length == Codata.list().length, "search empty matches all");
        check(Arrays.stream(Codata.search("planck")).anyMatch(i -> i == Codata.fromKey("planck")), "search planck");
        check(Codata.speedOfLightU().equals(new Measurement(299792458.0, 0.0)), "record equality");
        check(Codata.name(Codata.fromKey("electron_mass")).length() > 0, "name");
        String longest = "";
        for (int i : Codata.list()) {
            if (Codata.name(i).length() > longest.length()) {
                longest = Codata.name(i);
            }
        }
        check(longest.length() > 0, "names");
    }

    private static void threads() throws InterruptedException {
        int[] all = Codata.list();
        AtomicInteger failed = new AtomicInteger();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            threads.add(new Thread(() -> {
                for (int round = 0; round < 20; round++) {
                    for (int i : all) {
                        Measurement m = Codata.measured(i);
                        if (m.value() != Codata.value(i) || Codata.fromKey(Codata.key(i)) != i) {
                            failed.incrementAndGet();
                        }
                    }
                    if (throwing(() -> Codata.find("nope")) == null) {
                        failed.incrementAndGet();
                    }
                }
            }));
        }
        for (Thread t : threads) {
            t.start();
        }
        for (Thread t : threads) {
            t.join();
        }
        check(failed.get() == 0, "4 threads: " + failed.get() + " mismatches");
    }

    private interface Step {
        void run() throws Exception;
    }

    /**
     * Runs all tests.
     *
     * @param args optional --coverage-only to check the C header and user page
     * @throws IOException if a coverage input cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path root = root();
        if (Arrays.equals(args, new String[] {"--coverage-only"})) {
            coverage(root);
            System.out.println(checks + " coverage checks, " + failures + " failures");
            System.exit(failures == 0 ? 0 : 1);
            return;
        }
        String[] names = {"coverage", "single", "fixtures", "errors", "threads", "replay"};
        Step[] steps = {
            () -> coverage(root),
            Main::singleForms,
            () -> fixtures(root),
            Main::errors,
            Main::threads,
            () -> {
                String rust = System.getenv("RUST_RESULTS");
                if (rust == null || rust.isEmpty()) {
                    check(false, "RUST_RESULTS is not set (tools/gate.sh sets it)");
                } else {
                    replay(rust);
                }
            },
        };
        for (int i = 0; i < steps.length; i++) {
            try {
                steps[i].run();
            } catch (Exception e) {
                failures++;
                System.err.println("FAIL: " + names[i] + " crashed: " + e);
                e.printStackTrace();
            }
        }
        System.out.println(checks + " checks, " + failures + " failures");
        System.exit(failures == 0 ? 0 : 1);
    }
}
