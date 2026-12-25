package com.ricemath.constants;

import com.ricemath.constants.Native.Call;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;

/**
 * The recommended values of the fundamental physical constants (CODATA).
 * A constant is an {@code int} index in the order of the table; {@link #list()} gives the indexes.
 * All methods are thread safe and throw {@link ConstantsException} when the library rejects an input.
 */
public final class Codata {
    private Codata() { }

    private static int year(int year, String argument) {
        if (year < 0 || year > 65535) {
            throw new ConstantsException(ErrorKind.INVALID_INPUT, argument, "a year is a whole number from 0 to 65535");
        }
        return year;
    }

    private static double number(String function, Object... args) {
        try (Call c = new Call(function)) {
            for (Object a : args) {
                c.arg(a);
            }
            MemorySegment out = c.out(8);
            c.arg(out);
            c.check();
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    private static Measurement pair(String function, Object... args) {
        try (Call c = new Call(function)) {
            for (Object a : args) {
                c.arg(a);
            }
            MemorySegment out = c.out(16);
            c.arg(out).arg(out.asSlice(8));
            c.check();
            return new Measurement(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    private static boolean flag(String function, Object... args) {
        try (Call c = new Call(function)) {
            for (Object a : args) {
                c.arg(a);
            }
            MemorySegment out = c.out(4);
            c.arg(out);
            c.check();
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    private static String text(String function, int constant) {
        long size = 256;
        for (int attempt = 0; attempt < 2; attempt++) {
            try (Call c = new Call(function)) {
                MemorySegment buf = c.out(size);
                MemorySegment needed = c.out(8);
                c.arg(constant).arg(buf).arg(size).arg(needed);
                int status = c.run();
                long n = needed.get(ValueLayout.JAVA_LONG, 0);
                if (status == 0) {
                    byte[] b = new byte[(int) n - 1];
                    MemorySegment.copy(buf, ValueLayout.JAVA_BYTE, 0, b, 0, b.length);
                    return new String(b, StandardCharsets.UTF_8);
                }
                if (c.kind() != 2 || attempt == 1) {
                    throw c.error();
                }
                size = n;
            }
        }
        throw new IllegalStateException("unreachable");
    }

    private static int findIndex(String function, String text) {
        try (Call c = new Call(function)) {
            MemorySegment t = c.text(text);
            long length = text.getBytes(StandardCharsets.UTF_8).length;
            MemorySegment out = c.out(4);
            c.arg(t).arg(length).arg(out);
            c.check();
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /** Count of the items that a list function gives: call with no buffer, read the count. */
    private static long count(String function) {
        try (Call c = new Call(function)) {
            MemorySegment n = c.out(8);
            c.arg(MemorySegment.NULL).arg(0L).arg(n);
            int status = c.run();
            if (status != 0 && c.kind() != 2) {
                throw c.error();
            }
            return n.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * The value of constant {@code c}, in its unit (see {@link #unit(int)}).
     *
     * @param c the index of the constant
     * @return the value
     */
    public static double value(int c) {
        return number("rm_constants_value", c);
    }

    /**
     * The standard uncertainty of {@code c}, in its unit. It is 0 for an exact constant.
     *
     * @param c the index of the constant
     * @return the standard uncertainty
     */
    public static double uncertainty(int c) {
        return number("rm_constants_uncertainty", c);
    }

    /**
     * The relative standard uncertainty of {@code c}. It has no unit.
     *
     * @param c the index of the constant
     * @return the relative standard uncertainty
     */
    public static double relativeUncertainty(int c) {
        return number("rm_constants_relative_uncertainty", c);
    }

    /**
     * True when {@code c} is exact.
     *
     * @param c the index of the constant
     * @return true for an exact constant
     */
    public static boolean isExact(int c) {
        return flag("rm_constants_is_exact", c);
    }

    /**
     * The value and the standard uncertainty of {@code c}, in its unit.
     *
     * @param c the index of the constant
     * @return the value and the standard uncertainty
     */
    public static Measurement measured(int c) {
        return pair("rm_constants_measured", c);
    }

    /**
     * The unit of {@code c} as text, for example {@code m s-1}. A number with no unit gives {@code 1}.
     *
     * @param c the index of the constant
     * @return the unit
     */
    public static String unit(int c) {
        return text("rm_constants_unit", c);
    }

    /**
     * The name of {@code c} in plain words.
     *
     * @param c the index of the constant
     * @return the name
     */
    public static String name(int c) {
        return text("rm_constants_name", c);
    }

    /**
     * The key of {@code c} in snake case.
     *
     * @param c the index of the constant
     * @return the key
     */
    public static String key(int c) {
        return text("rm_constants_key", c);
    }

    /**
     * The index of the constant that matches a key, symbol or name (case is ignored).
     *
     * @param text the key, symbol or name
     * @return the index
     */
    public static int find(String text) {
        return findIndex("rm_constants_find", text);
    }

    /**
     * The index of the constant with this exact key (case-sensitive).
     *
     * @param key the key
     * @return the index
     */
    public static int fromKey(String key) {
        return findIndex("rm_constants_from_key", key);
    }

    /**
     * The indexes of the constants that match {@code text}. An empty text matches all.
     *
     * @param text the text to look for
     * @return the indexes
     */
    public static int[] search(String text) {
        int total = list().length;
        try (Call c = new Call("rm_constants_search")) {
            MemorySegment t = c.text(text);
            long length = text.getBytes(StandardCharsets.UTF_8).length;
            MemorySegment out = c.out(4L * Math.max(1, total));
            MemorySegment n = c.out(8);
            c.arg(t).arg(length).arg(out).arg((long) total).arg(n);
            c.check();
            return out.asSlice(0, 4L * n.get(ValueLayout.JAVA_LONG, 0)).toArray(ValueLayout.JAVA_INT);
        }
    }

    /**
     * The indexes of all constants, in the order of the table.
     *
     * @return the indexes
     */
    public static int[] list() {
        long total = count("rm_constants_list");
        try (Call c = new Call("rm_constants_list")) {
            MemorySegment out = c.out(4L * Math.max(1, total));
            MemorySegment n = c.out(8);
            c.arg(out).arg(total).arg(n);
            c.check();
            return out.asSlice(0, 4L * n.get(ValueLayout.JAVA_LONG, 0)).toArray(ValueLayout.JAVA_INT);
        }
    }

    /**
     * The year of the CODATA adjustment of the main table.
     *
     * @return the year
     */
    public static int codataYear() {
        try (Call c = new Call("rm_constants_codata_year")) {
            MemorySegment out = c.out(2);
            c.arg(out);
            c.check();
            return Short.toUnsignedInt(out.get(ValueLayout.JAVA_SHORT, 0));
        }
    }

    /**
     * The years of the adjustments that the library has, from the oldest.
     *
     * @return the years
     */
    public static int[] years() {
        long total = count("rm_constants_years");
        try (Call c = new Call("rm_constants_years")) {
            MemorySegment out = c.out(2L * Math.max(1, total));
            MemorySegment n = c.out(8);
            c.arg(out).arg(total).arg(n);
            c.check();
            int[] years = new int[(int) n.get(ValueLayout.JAVA_LONG, 0)];
            for (int i = 0; i < years.length; i++) {
                years[i] = Short.toUnsignedInt(out.getAtIndex(ValueLayout.JAVA_SHORT, i));
            }
            return years;
        }
    }

    /**
     * The value of {@code c} in the adjustment of {@code year}, in its unit.
     *
     * @param c the index of the constant
     * @param year the year of the adjustment
     * @return the value
     */
    public static double valueIn(int c, int year) {
        return number("rm_constants_value_in", c, (short) year(year, "year"));
    }

    /**
     * The value and standard uncertainty of {@code c} in the adjustment of {@code year}.
     *
     * @param c the index of the constant
     * @param year the year of the adjustment
     * @return the value and the standard uncertainty
     */
    public static Measurement measuredIn(int c, int year) {
        return pair("rm_constants_measured_in", c, (short) year(year, "year"));
    }

    /**
     * True when {@code c} is exact in the adjustment of {@code year}.
     *
     * @param c the index of the constant
     * @param year the year of the adjustment
     * @return true for an exact constant
     */
    public static boolean isExactIn(int c, int year) {
        return flag("rm_constants_is_exact_in", c, (short) year(year, "year"));
    }

    /**
     * The change of {@code c} between two adjustments, in units of the earlier standard uncertainty.
     *
     * @param c the index of the constant
     * @param fromYear the earlier year
     * @param toYear the later year
     * @return the change in standard uncertainties
     */
    public static double changeInSigma(int c, int fromYear, int toYear) {
        return number("rm_constants_change_in_sigma", c, (short) year(fromYear, "from_year"), (short) year(toYear, "to_year"));
    }

    /**
     * The value of the constant {@code speed_of_light}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double speedOfLight() {
        return number("rm_constants_speed_of_light");
    }

    /**
     * The value and standard uncertainty of the constant {@code speed_of_light}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement speedOfLightU() {
        return pair("rm_constants_speed_of_light_u");
    }

    /**
     * The value of the constant {@code planck}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double planck() {
        return number("rm_constants_planck");
    }

    /**
     * The value and standard uncertainty of the constant {@code planck}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement planckU() {
        return pair("rm_constants_planck_u");
    }

    /**
     * The value of the constant {@code reduced_planck}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double reducedPlanck() {
        return number("rm_constants_reduced_planck");
    }

    /**
     * The value and standard uncertainty of the constant {@code reduced_planck}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement reducedPlanckU() {
        return pair("rm_constants_reduced_planck_u");
    }

    /**
     * The value of the constant {@code elementary_charge}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double elementaryCharge() {
        return number("rm_constants_elementary_charge");
    }

    /**
     * The value and standard uncertainty of the constant {@code elementary_charge}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement elementaryChargeU() {
        return pair("rm_constants_elementary_charge_u");
    }

    /**
     * The value of the constant {@code boltzmann}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double boltzmann() {
        return number("rm_constants_boltzmann");
    }

    /**
     * The value and standard uncertainty of the constant {@code boltzmann}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement boltzmannU() {
        return pair("rm_constants_boltzmann_u");
    }

    /**
     * The value of the constant {@code avogadro}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double avogadro() {
        return number("rm_constants_avogadro");
    }

    /**
     * The value and standard uncertainty of the constant {@code avogadro}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement avogadroU() {
        return pair("rm_constants_avogadro_u");
    }

    /**
     * The value of the constant {@code gas_constant}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double gasConstant() {
        return number("rm_constants_gas_constant");
    }

    /**
     * The value and standard uncertainty of the constant {@code gas_constant}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement gasConstantU() {
        return pair("rm_constants_gas_constant_u");
    }

    /**
     * The value of the constant {@code gravitation}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double gravitation() {
        return number("rm_constants_gravitation");
    }

    /**
     * The value and standard uncertainty of the constant {@code gravitation}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement gravitationU() {
        return pair("rm_constants_gravitation_u");
    }

    /**
     * The value of the constant {@code electron_mass}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double electronMass() {
        return number("rm_constants_electron_mass");
    }

    /**
     * The value and standard uncertainty of the constant {@code electron_mass}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement electronMassU() {
        return pair("rm_constants_electron_mass_u");
    }

    /**
     * The value of the constant {@code proton_mass}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double protonMass() {
        return number("rm_constants_proton_mass");
    }

    /**
     * The value and standard uncertainty of the constant {@code proton_mass}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement protonMassU() {
        return pair("rm_constants_proton_mass_u");
    }

    /**
     * The value of the constant {@code neutron_mass}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double neutronMass() {
        return number("rm_constants_neutron_mass");
    }

    /**
     * The value and standard uncertainty of the constant {@code neutron_mass}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement neutronMassU() {
        return pair("rm_constants_neutron_mass_u");
    }

    /**
     * The value of the constant {@code atomic_mass_constant}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double atomicMassConstant() {
        return number("rm_constants_atomic_mass_constant");
    }

    /**
     * The value and standard uncertainty of the constant {@code atomic_mass_constant}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement atomicMassConstantU() {
        return pair("rm_constants_atomic_mass_constant_u");
    }

    /**
     * The value of the constant {@code fine_structure}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double fineStructure() {
        return number("rm_constants_fine_structure");
    }

    /**
     * The value and standard uncertainty of the constant {@code fine_structure}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement fineStructureU() {
        return pair("rm_constants_fine_structure_u");
    }

    /**
     * The value of the constant {@code vacuum_permittivity}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double vacuumPermittivity() {
        return number("rm_constants_vacuum_permittivity");
    }

    /**
     * The value and standard uncertainty of the constant {@code vacuum_permittivity}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement vacuumPermittivityU() {
        return pair("rm_constants_vacuum_permittivity_u");
    }

    /**
     * The value of the constant {@code vacuum_permeability}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double vacuumPermeability() {
        return number("rm_constants_vacuum_permeability");
    }

    /**
     * The value and standard uncertainty of the constant {@code vacuum_permeability}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement vacuumPermeabilityU() {
        return pair("rm_constants_vacuum_permeability_u");
    }

    /**
     * The value of the constant {@code stefan_boltzmann}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double stefanBoltzmann() {
        return number("rm_constants_stefan_boltzmann");
    }

    /**
     * The value and standard uncertainty of the constant {@code stefan_boltzmann}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement stefanBoltzmannU() {
        return pair("rm_constants_stefan_boltzmann_u");
    }

    /**
     * The value of the constant {@code rydberg}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double rydberg() {
        return number("rm_constants_rydberg");
    }

    /**
     * The value and standard uncertainty of the constant {@code rydberg}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement rydbergU() {
        return pair("rm_constants_rydberg_u");
    }

    /**
     * The value of the constant {@code bohr_radius}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double bohrRadius() {
        return number("rm_constants_bohr_radius");
    }

    /**
     * The value and standard uncertainty of the constant {@code bohr_radius}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement bohrRadiusU() {
        return pair("rm_constants_bohr_radius_u");
    }

    /**
     * The value of the constant {@code bohr_magneton}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double bohrMagneton() {
        return number("rm_constants_bohr_magneton");
    }

    /**
     * The value and standard uncertainty of the constant {@code bohr_magneton}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement bohrMagnetonU() {
        return pair("rm_constants_bohr_magneton_u");
    }

    /**
     * The value of the constant {@code faraday}, as {@link #value(int)} gives it.
     *
     * @return the value
     */
    public static double faraday() {
        return number("rm_constants_faraday");
    }

    /**
     * The value and standard uncertainty of the constant {@code faraday}.
     *
     * @return the value and the standard uncertainty
     */
    public static Measurement faradayU() {
        return pair("rm_constants_faraday_u");
    }
}
