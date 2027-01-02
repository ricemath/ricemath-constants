using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Constants;

namespace RiceMath.Constants.Tests;

// Tests of the number forms: stored values, and the random-input table of the gate.
internal static class NumberForms
{
    // Limits of the random-input test (the same names as in tools/random_check.py).
    private const double NativeRelLimit = 1e-4; // a `native` single-precision form; the forms of this header are all `rounded`
    private const string TableVariable = "RICEMATH_RANDOM_TABLE";
    private const string RequiredVariable = "RICEMATH_RANDOM_REQUIRED";
    private const string SeedVariable = "RICEMATH_RANDOM_SEED";

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    private static string Hex(double v) => BitConverter.DoubleToInt64Bits(v).ToString("x16", CultureInfo.InvariantCulture);

    private static string Hex(float v) => BitConverter.SingleToInt32Bits(v).ToString("x8", CultureInfo.InvariantCulture);

    private static MethodInfo? Find(string name, int arguments) =>
        typeof(Codata).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .FirstOrDefault(m => m.Name == Pascal(name) && m.GetParameters().Length == arguments);

    private static object? Call(MethodInfo method, object?[] args)
    {
        try
        {
            return method.Invoke(null, args);
        }
        catch (TargetInvocationException e) when (e.InnerException != null)
        {
            throw e.InnerException;
        }
    }

    // The table cell of a result of this package.
    private static string Cell(object? value) => value switch
    {
        double d => "d:" + Hex(d),
        float f => "f:" + Hex(f),
        bool b => "i:" + (b ? "1" : "0"),
        Measurement m => "u:d:" + Hex(m.Value) + ",d:" + Hex(m.StdDev),
        MeasurementF32 m => "u:d:" + Hex((double)m.Value) + ",d:" + Hex((double)m.StdDev),
        null => "none",
        _ => "i:" + Convert.ToString(value, CultureInfo.InvariantCulture),
    };

    private static object Input(string cell, Type type)
    {
        var text = cell[2..];
        return cell[0] switch
        {
            'i' => Convert.ChangeType(long.Parse(text, CultureInfo.InvariantCulture), type, CultureInfo.InvariantCulture),
            'd' => BitConverter.Int64BitsToDouble(long.Parse(text, NumberStyles.HexNumber, CultureInfo.InvariantCulture)),
            'f' => BitConverter.Int32BitsToSingle(int.Parse(text, NumberStyles.HexNumber, CultureInfo.InvariantCulture)),
            _ => throw new FormatException("unknown cell " + cell),
        };
    }

    // The plain result rounded once to single precision, in the type of the form.
    private static object? Rounded(object? plain) => plain switch
    {
        double d => (float)d,
        Measurement m => new MeasurementF32((float)m.Value, (float)m.StdDev),
        _ => plain,
    };

    private static double Relative(double a, double b) => a == b ? 0 : Math.Abs(a - b) / Math.Max(Math.Abs(a), Math.Abs(b));

    // A `native` form agrees within NativeRelLimit; a `rounded` form agrees in every bit.
    internal static bool SamePlain(object? form, object? rounded, bool native)
    {
        if (!native)
        {
            return Cell(form) == Cell(rounded);
        }
        return (form, rounded) switch
        {
            (float a, float b) => Relative(a, b) <= NativeRelLimit,
            (MeasurementF32 a, MeasurementF32 b) => Relative(a.Value, b.Value) <= NativeRelLimit && Relative(a.StdDev, b.StdDev) <= NativeRelLimit,
            _ => Cell(form) == Cell(rounded),
        };
    }

    private static bool Native(string name, string root)
    {
        var dir = Path.Combine(root, "docs", "number-forms");
        return Directory.Exists(dir) && Directory.GetFiles(dir, "*.tsv").SelectMany(File.ReadLines)
            .Select(l => l.Split('\t')).Any(c => c.Length > 3 && c[0] == name.Replace("_f32", "", StringComparison.Ordinal) && c[3] == "native");
    }

    // One call of each `_f32` form of the header, compared with the plain function rounded once.
    internal static void Stored(string root, Action<bool, string> check)
    {
        var header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_constants.h"));
        var planck = Codata.FromKey("planck");
        foreach (Match m in Regex.Matches(header, @"^int32_t rm_constants_(\w+_f32)\(", RegexOptions.Multiline))
        {
            var name = m.Groups[1].Value;
            var plainName = name.Replace("_f32", "", StringComparison.Ordinal);
            var form = typeof(Codata).GetMethods().First(x => x.Name == Pascal(name));
            var plain = typeof(Codata).GetMethods().First(x => x.Name == Pascal(plainName));
            var kinds = form.GetParameters().Select(p => p.ParameterType).ToArray();
            object?[] args = kinds.Length switch
            {
                0 => [],
                2 => [planck, (ushort)2014],
                _ => [planck, (ushort)2010, (ushort)2014],
            };
            check(form.ReturnType == typeof(float) || form.ReturnType == typeof(MeasurementF32), "form result type " + name);
            check(SamePlain(Call(form, args), Rounded(Call(plain, args)), false), "stored value of " + name);
        }
        // The examples of the page.
        check(Codata.SpeedOfLightF32().ToString("F0", CultureInfo.InvariantCulture) == "299792448", "README example of SpeedOfLightF32");
        check(Codata.MeasuredInF32(planck, 2014).Value.ToString("E6", CultureInfo.InvariantCulture) == "6.626070E-034", "README example of MeasuredInF32");
        // A year that the library does not have is an error of the form, as of the plain function.
        check(Throws(() => Codata.ValueInF32(planck, 1900)), "value_in_f32 with an unknown year");
        check(Throws(() => Codata.MeasuredInF32(planck, 1900)), "measured_in_f32 with an unknown year");
        check(Throws(() => Codata.ChangeInSigmaF32(planck, 1900, 2014)), "change_in_sigma_f32 with an unknown year");
        check(Throws(() => Codata.ValueInF32(uint.MaxValue, 2014)), "value_in_f32 with an unknown constant");
        // Single precision holds every value of the table: no result is infinite or zero by range.
        foreach (var c in Codata.List())
        {
            var v = Codata.ValueInF32(c, Codata.CodataYear());
            check(float.IsFinite(v), "value_in_f32 is finite for constant " + c);
        }
    }

    private static bool Throws(Action action)
    {
        try
        {
            action();
            return false;
        }
        catch (ConstantsException)
        {
            return true;
        }
    }

    // The random-input test. Returns the number of failures.
    internal static int Random(string root, Action<string> report)
    {
        var table = Environment.GetEnvironmentVariable(TableVariable);
        var required = Environment.GetEnvironmentVariable(RequiredVariable) == "1";
        if (string.IsNullOrEmpty(table))
        {
            if (required)
            {
                report($"random-input test: {TableVariable} is not set");
                return 1;
            }
            Console.WriteLine($"random-input test: skipped, {TableVariable} is not set");
            return 0;
        }
        if (!File.Exists(table))
        {
            report("random-input test: the table does not exist: " + table);
            return 1;
        }
        var lines = File.ReadAllLines(table);
        var seed = lines.Length > 0 && lines[0].StartsWith("# seed ", StringComparison.Ordinal) ? lines[0][7..].Trim() : "";
        if (seed.Length == 0)
        {
            report("random-input test: the first line of the table is not `# seed N`");
            return 1;
        }
        var failures = 0;
        var cases = 0;
        var functions = new HashSet<string>();
        void Fail(string name, string inputs, string rust, string got, string why)
        {
            failures++;
            if (failures <= 20)
            {
                report($"random-input test: seed {seed}, {name}({inputs}): {why}; rust {rust}; csharp {got}\nrepeat with {SeedVariable}={seed}");
            }
        }
        foreach (var line in lines.Skip(1).Where(l => l.Length > 0 && l[0] != '#'))
        {
            var cells = line.Split('\t');
            var name = cells[0];
            var inputs = cells[1..^1];
            var rust = cells[^1];
            var method = Find(name, inputs.Length);
            if (method == null)
            {
                continue; // this package has no such function; the page says why
            }
            cases++;
            functions.Add(name);
            var text = string.Join(", ", inputs);
            var kinds = method.GetParameters();
            object?[] args;
            string got;
            object? result;
            try
            {
                args = inputs.Select((c, i) => Input(c, kinds[i].ParameterType)).ToArray();
                result = Call(method, args);
                got = Cell(result);
            }
            catch (Exception e)
            {
                Fail(name, text, rust, e.GetType().Name + ": " + e.Message, "the call failed");
                continue;
            }
            if (got != rust)
            {
                Fail(name, text, rust, got, "not the bits of the Rust result");
                continue;
            }
            var native = name.EndsWith("_f32", StringComparison.Ordinal) && Native(name, root);
            if (name.EndsWith("_f32", StringComparison.Ordinal))
            {
                var plain = Find(name.Replace("_f32", "", StringComparison.Ordinal), inputs.Length);
                if (plain == null)
                {
                    Fail(name, text, rust, got, "no plain function");
                }
                else if (!SamePlain(result, Rounded(Call(plain, args)), native))
                {
                    Fail(name, text, rust, got, "not the plain result rounded one time");
                }
            }
            else if (name.EndsWith("_u", StringComparison.Ordinal) && result is Measurement u)
            {
                var plain = Find(name[..^2], inputs.Length);
                if (plain == null || Cell(Call(plain, args)) != Cell(u.Value) || !(u.StdDev >= 0 && double.IsFinite(u.StdDev)))
                {
                    Fail(name, text, rust, got, "not the plain value, or a bad standard uncertainty");
                }
            }
        }
        if (cases == 0 && required)
        {
            report($"random-input test: seed {seed}: the table has no case for csharp/");
            return failures + 1;
        }
        Console.WriteLine($"random-input test: seed {seed}, {cases} cases, {functions.Count} functions, {failures} failures");
        return failures;
    }
}
