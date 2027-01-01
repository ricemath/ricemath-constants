using System.Text;

namespace RiceMath.Constants;

/// <summary>A value and its standard uncertainty, both in the unit of the constant.</summary>
public readonly record struct Measurement(double Value, double StdDev);

/// <summary>The recommended values of the fundamental physical constants (CODATA).
/// A constant is a <see cref="uint"/> index in the order of the table; <see cref="List"/> gives the indexes.
/// All methods are thread safe and throw <see cref="ConstantsException"/> when the library rejects an input.</summary>
public static partial class Codata
{
    static Codata() => Loader.Init();

    private static ConstantsException Fail(in Detail d)
    {
        Span<byte> a = stackalloc byte[32];
        Span<byte> r = stackalloc byte[96];
        ((ReadOnlySpan<byte>)d.Argument).CopyTo(a);
        ((ReadOnlySpan<byte>)d.Reason).CopyTo(r);
        static string Text(ReadOnlySpan<byte> s)
        {
            var n = s.IndexOf((byte)0);
            return Encoding.UTF8.GetString(n < 0 ? s : s[..n]);
        }
        var kind = Enum.IsDefined(typeof(ErrorKind), d.Kind) ? (ErrorKind)d.Kind : ErrorKind.Internal;
        return new ConstantsException(kind, Text(a), Text(r));
    }

    private static void Check(int status, in Detail d)
    {
        if (status != 0)
        {
            throw Fail(d);
        }
    }

    private static string Utf8(byte[] buf, nuint needed) => Encoding.UTF8.GetString(buf, 0, (int)needed - 1);

    private delegate int TextCall(byte[]? buf, nuint len, out nuint needed, ref Detail d);

    private static string Text(TextCall call)
    {
        var d = new Detail();
        var buf = new byte[256];
        var status = call(buf, (nuint)buf.Length, out var needed, ref d);
        if (status != 0 && d.Kind == (int)ErrorKind.Length)
        {
            buf = new byte[needed];
            d = new Detail();
            status = call(buf, (nuint)buf.Length, out needed, ref d);
        }
        Check(status, d);
        return Utf8(buf, needed);
    }

    private static uint[] Indexes(Func<uint[]?, nuint, (int, nuint, Detail)> call)
    {
        var (status, count, d) = call(null, 0);
        if (status != 0 && d.Kind != (int)ErrorKind.Length)
        {
            throw Fail(d);
        }
        var all = new uint[count];
        (status, count, d) = call(all, (nuint)all.Length);
        Check(status, d);
        return all[..(int)count];
    }

    /// <summary>The value of constant <paramref name="c"/>, in its unit (see <see cref="Unit"/>).</summary>
    public static double Value(uint c) { var d = new Detail(); Check(Native.Value(c, out var v, ref d), d); return v; }

    /// <summary>The standard uncertainty of <paramref name="c"/>, in its unit. It is 0 for an exact constant.</summary>
    public static double Uncertainty(uint c) { var d = new Detail(); Check(Native.Uncertainty(c, out var v, ref d), d); return v; }

    /// <summary>The relative standard uncertainty of <paramref name="c"/>. It has no unit.</summary>
    public static double RelativeUncertainty(uint c) { var d = new Detail(); Check(Native.RelativeUncertainty(c, out var v, ref d), d); return v; }

    /// <summary>True when <paramref name="c"/> is exact.</summary>
    public static bool IsExact(uint c) { var d = new Detail(); Check(Native.IsExact(c, out var v, ref d), d); return v != 0; }

    /// <summary>The value and the standard uncertainty of <paramref name="c"/>, in its unit.</summary>
    public static Measurement Measured(uint c) { var d = new Detail(); Check(Native.Measured(c, out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The unit of <paramref name="c"/> as text, for example <c>m s-1</c>. A number with no unit gives <c>1</c>.</summary>
    public static string Unit(uint c) => Text((byte[]? b, nuint n, out nuint need, ref Detail d) => Native.Unit(c, b, n, out need, ref d));

    /// <summary>The name of <paramref name="c"/> in plain words.</summary>
    public static string Name(uint c) => Text((byte[]? b, nuint n, out nuint need, ref Detail d) => Native.Name(c, b, n, out need, ref d));

    /// <summary>The key of <paramref name="c"/> in snake case.</summary>
    public static string Key(uint c) => Text((byte[]? b, nuint n, out nuint need, ref Detail d) => Native.Key(c, b, n, out need, ref d));

    /// <summary>The index of the constant that matches a key, symbol or name (case is ignored).</summary>
    public static uint Find(string text) { var t = Encoding.UTF8.GetBytes(text); var d = new Detail(); Check(Native.Find(t, (nuint)t.Length, out var v, ref d), d); return v; }

    /// <summary>The index of the constant with this exact key (case-sensitive).</summary>
    public static uint FromKey(string key) { var t = Encoding.UTF8.GetBytes(key); var d = new Detail(); Check(Native.FromKey(t, (nuint)t.Length, out var v, ref d), d); return v; }

    /// <summary>The indexes of the constants that match <paramref name="text"/>. An empty text matches all.</summary>
    public static uint[] Search(string text)
    {
        var t = Encoding.UTF8.GetBytes(text);
        var all = List();
        var d = new Detail();
        var buf = new uint[all.Length];
        Check(Native.Search(t, (nuint)t.Length, buf, (nuint)buf.Length, out var count, ref d), d);
        return buf[..(int)count];
    }

    /// <summary>The indexes of all constants, in the order of the table.</summary>
    public static uint[] List() => Indexes((buf, n) => { var d = new Detail(); var s = Native.List(buf, n, out var c, ref d); return (s, c, d); });

    /// <summary>The year of the CODATA adjustment of the main table.</summary>
    public static ushort CodataYear() { var d = new Detail(); Check(Native.CodataYear(out var v, ref d), d); return v; }

    /// <summary>The years of the adjustments that the library has, from the oldest.</summary>
    public static ushort[] Years()
    {
        var d = new Detail();
        var s = Native.Years(null, 0, out var count, ref d);
        if (s != 0 && d.Kind != (int)ErrorKind.Length) { throw Fail(d); }
        var buf = new ushort[count];
        d = new Detail();
        Check(Native.Years(buf, (nuint)buf.Length, out count, ref d), d);
        return buf[..(int)count];
    }

    /// <summary>The value of <paramref name="c"/> in the adjustment of <paramref name="year"/>, in its unit.</summary>
    public static double ValueIn(uint c, ushort year) { var d = new Detail(); Check(Native.ValueIn(c, year, out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of <paramref name="c"/> in the adjustment of <paramref name="year"/>.</summary>
    public static Measurement MeasuredIn(uint c, ushort year) { var d = new Detail(); Check(Native.MeasuredIn(c, year, out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>True when <paramref name="c"/> is exact in the adjustment of <paramref name="year"/>.</summary>
    public static bool IsExactIn(uint c, ushort year) { var d = new Detail(); Check(Native.IsExactIn(c, year, out var v, ref d), d); return v != 0; }

    /// <summary>The change of <paramref name="c"/> between two adjustments, in units of the earlier standard uncertainty.</summary>
    public static double ChangeInSigma(uint c, ushort fromYear, ushort toYear) { var d = new Detail(); Check(Native.ChangeInSigma(c, fromYear, toYear, out var v, ref d), d); return v; }

    /// <summary>The value of the constant <c>speed_of_light</c>, as <see cref="Value"/> gives it.</summary>
    public static double SpeedOfLight() { var d = new Detail(); Check(Native.SpeedOfLight(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>speed_of_light</c>.</summary>
    public static Measurement SpeedOfLightU() { var d = new Detail(); Check(Native.SpeedOfLightU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>planck</c>, as <see cref="Value"/> gives it.</summary>
    public static double Planck() { var d = new Detail(); Check(Native.Planck(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>planck</c>.</summary>
    public static Measurement PlanckU() { var d = new Detail(); Check(Native.PlanckU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>reduced_planck</c>, as <see cref="Value"/> gives it.</summary>
    public static double ReducedPlanck() { var d = new Detail(); Check(Native.ReducedPlanck(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>reduced_planck</c>.</summary>
    public static Measurement ReducedPlanckU() { var d = new Detail(); Check(Native.ReducedPlanckU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>elementary_charge</c>, as <see cref="Value"/> gives it.</summary>
    public static double ElementaryCharge() { var d = new Detail(); Check(Native.ElementaryCharge(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>elementary_charge</c>.</summary>
    public static Measurement ElementaryChargeU() { var d = new Detail(); Check(Native.ElementaryChargeU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>boltzmann</c>, as <see cref="Value"/> gives it.</summary>
    public static double Boltzmann() { var d = new Detail(); Check(Native.Boltzmann(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>boltzmann</c>.</summary>
    public static Measurement BoltzmannU() { var d = new Detail(); Check(Native.BoltzmannU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>avogadro</c>, as <see cref="Value"/> gives it.</summary>
    public static double Avogadro() { var d = new Detail(); Check(Native.Avogadro(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>avogadro</c>.</summary>
    public static Measurement AvogadroU() { var d = new Detail(); Check(Native.AvogadroU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>gas_constant</c>, as <see cref="Value"/> gives it.</summary>
    public static double GasConstant() { var d = new Detail(); Check(Native.GasConstant(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>gas_constant</c>.</summary>
    public static Measurement GasConstantU() { var d = new Detail(); Check(Native.GasConstantU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>gravitation</c>, as <see cref="Value"/> gives it.</summary>
    public static double Gravitation() { var d = new Detail(); Check(Native.Gravitation(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>gravitation</c>.</summary>
    public static Measurement GravitationU() { var d = new Detail(); Check(Native.GravitationU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>electron_mass</c>, as <see cref="Value"/> gives it.</summary>
    public static double ElectronMass() { var d = new Detail(); Check(Native.ElectronMass(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>electron_mass</c>.</summary>
    public static Measurement ElectronMassU() { var d = new Detail(); Check(Native.ElectronMassU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>proton_mass</c>, as <see cref="Value"/> gives it.</summary>
    public static double ProtonMass() { var d = new Detail(); Check(Native.ProtonMass(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>proton_mass</c>.</summary>
    public static Measurement ProtonMassU() { var d = new Detail(); Check(Native.ProtonMassU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>neutron_mass</c>, as <see cref="Value"/> gives it.</summary>
    public static double NeutronMass() { var d = new Detail(); Check(Native.NeutronMass(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>neutron_mass</c>.</summary>
    public static Measurement NeutronMassU() { var d = new Detail(); Check(Native.NeutronMassU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>atomic_mass_constant</c>, as <see cref="Value"/> gives it.</summary>
    public static double AtomicMassConstant() { var d = new Detail(); Check(Native.AtomicMassConstant(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>atomic_mass_constant</c>.</summary>
    public static Measurement AtomicMassConstantU() { var d = new Detail(); Check(Native.AtomicMassConstantU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>fine_structure</c>, as <see cref="Value"/> gives it.</summary>
    public static double FineStructure() { var d = new Detail(); Check(Native.FineStructure(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>fine_structure</c>.</summary>
    public static Measurement FineStructureU() { var d = new Detail(); Check(Native.FineStructureU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>vacuum_permittivity</c>, as <see cref="Value"/> gives it.</summary>
    public static double VacuumPermittivity() { var d = new Detail(); Check(Native.VacuumPermittivity(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>vacuum_permittivity</c>.</summary>
    public static Measurement VacuumPermittivityU() { var d = new Detail(); Check(Native.VacuumPermittivityU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>vacuum_permeability</c>, as <see cref="Value"/> gives it.</summary>
    public static double VacuumPermeability() { var d = new Detail(); Check(Native.VacuumPermeability(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>vacuum_permeability</c>.</summary>
    public static Measurement VacuumPermeabilityU() { var d = new Detail(); Check(Native.VacuumPermeabilityU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>stefan_boltzmann</c>, as <see cref="Value"/> gives it.</summary>
    public static double StefanBoltzmann() { var d = new Detail(); Check(Native.StefanBoltzmann(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>stefan_boltzmann</c>.</summary>
    public static Measurement StefanBoltzmannU() { var d = new Detail(); Check(Native.StefanBoltzmannU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>rydberg</c>, as <see cref="Value"/> gives it.</summary>
    public static double Rydberg() { var d = new Detail(); Check(Native.Rydberg(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>rydberg</c>.</summary>
    public static Measurement RydbergU() { var d = new Detail(); Check(Native.RydbergU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>bohr_radius</c>, as <see cref="Value"/> gives it.</summary>
    public static double BohrRadius() { var d = new Detail(); Check(Native.BohrRadius(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>bohr_radius</c>.</summary>
    public static Measurement BohrRadiusU() { var d = new Detail(); Check(Native.BohrRadiusU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>bohr_magneton</c>, as <see cref="Value"/> gives it.</summary>
    public static double BohrMagneton() { var d = new Detail(); Check(Native.BohrMagneton(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>bohr_magneton</c>.</summary>
    public static Measurement BohrMagnetonU() { var d = new Detail(); Check(Native.BohrMagnetonU(out var v, out var s, ref d), d); return new(v, s); }

    /// <summary>The value of the constant <c>faraday</c>, as <see cref="Value"/> gives it.</summary>
    public static double Faraday() { var d = new Detail(); Check(Native.Faraday(out var v, ref d), d); return v; }

    /// <summary>The value and standard uncertainty of the constant <c>faraday</c>.</summary>
    public static Measurement FaradayU() { var d = new Detail(); Check(Native.FaradayU(out var v, out var s, ref d), d); return new(v, s); }
}
