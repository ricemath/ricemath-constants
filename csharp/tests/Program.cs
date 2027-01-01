using System.Globalization;
using System.Text.RegularExpressions;
using RiceMath.Constants;

namespace RiceMath.Constants.Tests;

// Console tests. Exit code 0 when all pass, 1 otherwise. Environment: RICEMATH_CONSTANTS_LIB (the C library)
// and RUST_RESULTS (the file that `cargo run -p ricemath-constants-wasm --example rust_results` prints).
internal static class Program
{
    private static int failures;
    private static int checks;

    private static string Root()
    {
        var dir = new DirectoryInfo(AppContext.BaseDirectory);
        while (dir != null && !File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_constants.h")))
        {
            dir = dir.Parent;
        }
        return dir?.FullName ?? throw new InvalidOperationException("repository root not found");
    }

    private static void Check(bool ok, string what)
    {
        checks++;
        if (!ok)
        {
            failures++;
            if (failures <= 20)
            {
                Console.Error.WriteLine("FAIL: " + what);
            }
        }
    }

    private static string Bits(double v) => BitConverter.DoubleToInt64Bits(v).ToString("x16", CultureInfo.InvariantCulture);

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    // Each omitted C call has an explicit reason on the user page.
    private static readonly Dictionary<string, string> NotBound = new()
    {
        ["change_in_sigma_batch"] = "C# has no buffer binding for this call; use a loop over `Codata.ChangeInSigma`.",
        ["value_in_batch"] = "C# has no buffer binding for this call; use a loop over `Codata.ValueIn`.",
        ["relative_uncertainty_batch"] = "C# has no buffer binding for this call; use a loop over `Codata.RelativeUncertainty`.",
        ["uncertainty_batch"] = "C# has no buffer binding for this call; use a loop over `Codata.Uncertainty`.",
        ["value_batch"] = "C# has no buffer binding for this call; use a loop over `Codata.Value`.",
        ["speed_of_light_f32"] = "The forms of this language come with its own task.",
        ["planck_f32"] = "The forms of this language come with its own task.",
        ["reduced_planck_f32"] = "The forms of this language come with its own task.",
        ["elementary_charge_f32"] = "The forms of this language come with its own task.",
        ["boltzmann_f32"] = "The forms of this language come with its own task.",
        ["avogadro_f32"] = "The forms of this language come with its own task.",
        ["gas_constant_f32"] = "The forms of this language come with its own task.",
        ["gravitation_f32"] = "The forms of this language come with its own task.",
        ["electron_mass_f32"] = "The forms of this language come with its own task.",
        ["proton_mass_f32"] = "The forms of this language come with its own task.",
        ["neutron_mass_f32"] = "The forms of this language come with its own task.",
        ["atomic_mass_constant_f32"] = "The forms of this language come with its own task.",
        ["fine_structure_f32"] = "The forms of this language come with its own task.",
        ["vacuum_permittivity_f32"] = "The forms of this language come with its own task.",
        ["vacuum_permeability_f32"] = "The forms of this language come with its own task.",
        ["stefan_boltzmann_f32"] = "The forms of this language come with its own task.",
        ["rydberg_f32"] = "The forms of this language come with its own task.",
        ["bohr_radius_f32"] = "The forms of this language come with its own task.",
        ["bohr_magneton_f32"] = "The forms of this language come with its own task.",
        ["faraday_f32"] = "The forms of this language come with its own task.",
        ["value_in_f32"] = "The forms of this language come with its own task.",
        ["measured_in_f32"] = "The forms of this language come with its own task.",
        ["change_in_sigma_f32"] = "The forms of this language come with its own task.",
    };

    private static void Coverage(string root)
    {
        var header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_constants.h"));
        var readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var methods = typeof(Codata).GetMethods().Select(m => m.Name).ToHashSet();
        var names = Regex.Matches(header, @"^int32_t rm_constants_(\w+)\(", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToList();
        Check(names.Count >= 50, "header has functions");
        foreach (var n in names)
        {
            Check(methods.Contains(Pascal(n)) || NotBound.ContainsKey(n), "no C# method for rm_constants_" + n);
            Check(readme.Contains("`" + Pascal(n) + "(", StringComparison.Ordinal) || NotBound.ContainsKey(n), "README lacks " + Pascal(n));
        }
        foreach (var (n, reason) in NotBound)
        {
            Check(names.Contains(n), "omitted function is absent from the C header: " + n);
            Check(readme.Contains(n, StringComparison.Ordinal), "README lacks the reason for " + n);
            Check(readme.Contains(reason, StringComparison.Ordinal), "README lacks the stated reason for " + n);
        }
    }

    private static void Replay(string path)
    {
        var rows = File.ReadAllLines(path).Where(l => l.Length > 0).Select(l => l.Split('\t')).ToList();
        foreach (var r in rows)
        {
            switch (r[0])
            {
                case "constant":
                    {
                        var i = uint.Parse(r[1], CultureInfo.InvariantCulture);
                        var m = Codata.Measured(i);
                        Check(Bits(m.Value) == r[3] && Bits(m.StdDev) == r[4], "measured " + r[2]);
                        Check(Bits(Codata.Value(i)) == r[3], "value " + r[2]);
                        Check(Bits(Codata.Uncertainty(i)) == r[4], "uncertainty " + r[2]);
                        Check(Bits(Codata.RelativeUncertainty(i)) == r[5], "relative " + r[2]);
                        Check(Codata.IsExact(i) == (r[6] == "1"), "exact " + r[2]);
                        Check(Codata.Unit(i) == r[7], "unit " + r[2]);
                        Check(Codata.Name(i) == r[8], "name " + r[2]);
                        Check(Codata.Key(i) == r[2], "key " + r[2]);
                        Check(Codata.FromKey(r[2]) == i, "from_key " + r[2]);
                        Check(Codata.Find(r[2]) == i, "find " + r[2]);
                        break;
                    }
                case "year":
                    {
                        var i = uint.Parse(r[1], CultureInfo.InvariantCulture);
                        var y = ushort.Parse(r[2], CultureInfo.InvariantCulture);
                        if (r[3] == "err")
                        {
                            Check(Throws(() => Codata.ValueIn(i, y)) != null, "year err " + r[1]);
                            Check(Throws(() => Codata.MeasuredIn(i, y)) != null, "year err " + r[1]);
                            Check(Throws(() => Codata.IsExactIn(i, y)) != null, "year err " + r[1]);
                        }
                        else
                        {
                            var m = Codata.MeasuredIn(i, y);
                            Check(Bits(m.Value) == r[3] && Bits(m.StdDev) == r[4], $"measured_in {r[1]} {r[2]}");
                            Check(Bits(Codata.ValueIn(i, y)) == r[3], $"value_in {r[1]} {r[2]}");
                            Check(Codata.IsExactIn(i, y) == (r[5] == "1"), $"is_exact_in {r[1]} {r[2]}");
                        }
                        break;
                    }
                case "sigma":
                    {
                        var i = uint.Parse(r[1], CultureInfo.InvariantCulture);
                        var a = ushort.Parse(r[2], CultureInfo.InvariantCulture);
                        var b = ushort.Parse(r[3], CultureInfo.InvariantCulture);
                        if (r[4] == "err")
                        {
                            Check(Throws(() => Codata.ChangeInSigma(i, a, b)) != null, "sigma err");
                        }
                        else
                        {
                            Check(Bits(Codata.ChangeInSigma(i, a, b)) == r[4], $"sigma {r[1]} {r[2]} {r[3]}");
                        }
                        break;
                    }
                case "named":
                    {
                        var t = typeof(Codata);
                        var plain = (double)t.GetMethod(Pascal(r[1]))!.Invoke(null, null)!;
                        var u = (Measurement)t.GetMethod(Pascal(r[1]) + "U")!.Invoke(null, null)!;
                        Check(Bits(plain) == r[2], r[1]);
                        Check(Bits(u.Value) == r[2] && Bits(u.StdDev) == r[3], r[1] + "_u");
                        break;
                    }
                case "year_main":
                    Check(Codata.CodataYear() == int.Parse(r[1], CultureInfo.InvariantCulture), "codata_year");
                    break;
                case "years":
                    Check(string.Join(",", Codata.Years()) == r[1].Trim('[', ']').Replace(" ", ""), "years");
                    break;
            }
        }
        Check(rows.Count > 1000, "enough rows replayed");
    }

    private static List<Dictionary<string, string>> Table(string root, string name)
    {
        var lines = File.ReadAllLines(Path.Combine(root, "tests/data", name));
        var head = lines[0].Split('\t');
        return lines.Skip(1).Where(l => l.Length > 0).Select(l => head.Zip(l.Split('\t')).ToDictionary(p => p.First, p => p.Second)).ToList();
    }

    private static double D(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static void Fixtures(string root)
    {
        foreach (var row in Table(root, "named_constants.tsv"))
        {
            var want = D(row["expected"]);
            var got = (double)typeof(Codata).GetMethod(Pascal(row["function"]))!.Invoke(null, null)!;
            Check(Math.Abs(got - want) <= 1e-15 * Math.Abs(want), row["function"]);
            Check(Codata.Measured(Codata.FromKey(row["key"])).StdDev == D(row["uncertainty"]), "uncertainty " + row["key"]);
        }
        foreach (var row in Table(root, "earlier_years.tsv"))
        {
            var want = D(row["expected"]);
            var year = ushort.Parse(row["year"], CultureInfo.InvariantCulture);
            var c = Codata.FromKey(row["key"]);
            if (row["kind"] == "value")
            {
                Check(Math.Abs(Codata.ValueIn(c, year) - want) <= 1e-15 * Math.Abs(want), "value_in " + row["key"]);
            }
            else
            {
                var from = ushort.Parse(row["from_year"], CultureInfo.InvariantCulture);
                var m = Codata.MeasuredIn(c, from);
                var tol = (3e-16 * Math.Abs(m.Value) / m.StdDev) + (1e-12 * Math.Abs(want));
                Check(Math.Abs(Codata.ChangeInSigma(c, from, year) - want) <= tol, "change_in_sigma " + row["key"]);
            }
        }
        foreach (var row in Table(root, "codata_relations.tsv"))
        {
            Check(Codata.Key(Codata.FromKey(row["key"])) == row["key"], "relation " + row["key"]);
        }
    }

    private static ConstantsException? Throws(Action a)
    {
        try
        {
            a();
        }
        catch (ConstantsException e)
        {
            return e;
        }
        return null;
    }

    private static void Rejected(Action a, string argument, string what)
    {
        var e = Throws(a);
        Check(e != null, what + " throws");
        if (e != null)
        {
            Check(e.Argument == argument, $"{what}: argument '{e.Argument}' != '{argument}'");
            Check(e.Reason.Length > 0, what + ": reason");
            Check(Enum.IsDefined(e.Kind), what + ": kind");
            Check(e.Message.Contains(argument, StringComparison.Ordinal), what + ": message");
        }
    }

    private static void Errors()
    {
        Rejected(() => Codata.Value(100000), "c", "value(100000)");
        Check(Throws(() => Codata.Value(uint.MaxValue))?.Kind == ErrorKind.InvalidInput, "kind InvalidInput");
        Rejected(() => Codata.ValueIn(0, 2018), "year", "value_in 2018");
        Check(Throws(() => Codata.ValueIn(0, 2018))?.Reason == "the library has no adjustment of this year, see `years()`", "reason text of the README");
        Check(Codata.Measured(Codata.FromKey("electron_mass")).Value.ToString("E10", System.Globalization.CultureInfo.InvariantCulture) == "9.1093837139E-031", "README example");
        Rejected(() => Codata.ValueIn(0, 65000), "year", "value_in 65000");
        Rejected(() => Codata.ChangeInSigma(0, 2022, 2014), "from_year", "sigma from");
        Rejected(() => Codata.ChangeInSigma(0, 2014, 2018), "to_year", "sigma to");
        Rejected(() => Codata.Find("no such constant"), "text", "find");
        Rejected(() => Codata.FromKey("Planck"), "text", "from_key case");
        Rejected(() => Codata.Find(new string('x', 300)), "text", "find long");
        for (var n = 0; n < 2000; n++)
        {
            Check(Throws(() => Codata.Find("nope")) != null, "find nope");
            Codata.Name((uint)(n % 200));
        }
        Check(Codata.Value(Codata.FromKey("speed_of_light")) == 299792458.0, "works after errors");
        Check(Codata.Search("").Length == Codata.List().Length, "search empty matches all");
        Check(Codata.Search("planck").Contains(Codata.FromKey("planck")), "search planck");
        Check(Codata.SpeedOfLightU() == new Measurement(299792458.0, 0.0), "record struct equality");
    }

    private static void Threads()
    {
        var all = Codata.List();
        var failed = 0;
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            for (var round = 0; round < 50; round++)
            {
                foreach (var i in all)
                {
                    var m = Codata.Measured(i);
                    if (m.Value != Codata.Value(i) || Codata.Key(Codata.FromKey(Codata.Key(i))) != Codata.Key(i))
                    {
                        Interlocked.Increment(ref failed);
                    }
                }
                if (Throws(() => Codata.Find("nope")) == null)
                {
                    Interlocked.Increment(ref failed);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(failed == 0, "4 threads: " + failed + " mismatches");
    }

    private static int Main(string[] args)
    {
        var root = Root();
        if (args is ["--coverage-only"])
        {
            Coverage(root);
            Console.WriteLine($"{checks} coverage checks, {failures} failures");
            return failures == 0 ? 0 : 1;
        }
        var steps = new (string, Action)[]
        {
            ("coverage", () => Coverage(root)),
            ("fixtures", () => Fixtures(root)),
            ("errors", Errors),
            ("threads", Threads),
        };
        foreach (var (name, step) in steps)
        {
            try
            {
                step();
            }
            catch (Exception e)
            {
                failures++;
                Console.Error.WriteLine($"FAIL: {name} crashed: {e}");
            }
        }
        var rust = Environment.GetEnvironmentVariable("RUST_RESULTS");
        if (string.IsNullOrEmpty(rust))
        {
            failures++;
            Console.Error.WriteLine("FAIL: RUST_RESULTS is not set (tools/gate.sh sets it)");
        }
        else
        {
            try
            {
                Replay(rust);
            }
            catch (Exception e)
            {
                failures++;
                Console.Error.WriteLine($"FAIL: replay crashed: {e}");
            }
        }
        Console.WriteLine($"{checks} checks, {failures} failures");
        return failures == 0 ? 0 : 1;
    }
}
