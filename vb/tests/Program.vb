Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Text.RegularExpressions
Imports RiceMath.Constants

' Plain test program. Exit code 0 when all pass, 1 otherwise.
' Environment: RICEMATH_CONSTANTS_LIB (the C library) and RUST_RESULTS (the replay data).
Module Program
    Private failures As Integer
    Private checks As Integer

    Private Sub Check(ok As Boolean, what As String)
        checks += 1
        If Not ok Then
            failures += 1
            If failures <= 20 Then Console.Error.WriteLine("FAIL: " & what)
        End If
    End Sub

    Private Function Bits(v As Double) As String
        Return BitConverter.DoubleToInt64Bits(v).ToString("x16", CultureInfo.InvariantCulture)
    End Function

    Private Function Pascal(snake As String) As String
        Return String.Concat(snake.Split("_"c).Select(Function(w) Char.ToUpperInvariant(w(0)) & w.Substring(1)))
    End Function

    Private Function Root() As String
        Dim dir As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir.FullName, "vb", "README.md"))
            dir = dir.Parent
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return dir.FullName
    End Function

    ' Each function name on the page must exist in the assembly.
    Private Sub PageNames(rootDir As String)
        Dim page As String = File.ReadAllText(Path.Combine(rootDir, "vb", "README.md"))
        Dim methods As HashSet(Of String) = New HashSet(Of String)(GetType(Codata).GetMethods().Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each hit As Match In Regex.Matches(page, "^\| `(\w+)\(", RegexOptions.Multiline)
            count += 1
            Check(methods.Contains(hit.Groups(1).Value), "page names a function that the assembly lacks: " & hit.Groups(1).Value)
        Next
        Check(count >= 50, "the page has a table line for each function")
    End Sub

    Private Function Thrown(a As Action) As ConstantsException
        Try
            a()
        Catch e As ConstantsException
            Return e
        End Try
        Return Nothing
    End Function

    Private Sub Rejected()
        Dim e As ConstantsException = Thrown(Sub() Codata.ValueIn(0UI, 2018US))
        Check(e IsNot Nothing, "value_in 2018 throws")
        If e IsNot Nothing Then
            Check(e.Kind = ErrorKind.InvalidInput, "kind InvalidInput")
            Check(e.Argument = "year", "argument year")
            Check(e.Reason = "the library has no adjustment of this year, see `years()`", "reason")
        End If
        Check(Thrown(Sub() Codata.Find("no such constant")) IsNot Nothing, "find unknown throws")
        Check(Codata.Value(Codata.FromKey("speed_of_light")) = 299792458.0R, "works after errors")
    End Sub

    Private Sub Replay(path As String)
        Dim count As Integer = 0
        For Each line As String In File.ReadAllLines(path)
            If line.Length = 0 Then Continue For
            Dim r As String() = line.Split(ChrW(9))
            count += 1
            Select Case r(0)
                Case "constant"
                    ' numbers only, structure and measured number with a standard deviation
                    Dim i As UInteger = UInteger.Parse(r(1), CultureInfo.InvariantCulture)
                    Dim m As Measurement = Codata.Measured(i)
                    Check(Bits(m.Value) = r(3) AndAlso Bits(m.StdDev) = r(4), "measured " & r(2))
                    Check(Bits(Codata.Value(i)) = r(3), "value " & r(2))
                    Check(Bits(Codata.RelativeUncertainty(i)) = r(5), "relative " & r(2))
                    Check(Codata.Unit(i) = r(7), "unit " & r(2))
                    Check(Codata.Find(r(2)) = i, "find " & r(2))
                Case "year"
                    Dim i As UInteger = UInteger.Parse(r(1), CultureInfo.InvariantCulture)
                    Dim y As UShort = UShort.Parse(r(2), CultureInfo.InvariantCulture)
                    If r(3) = "err" Then
                        Check(Thrown(Sub() Codata.ValueIn(i, y)) IsNot Nothing, "year err " & r(1))
                    Else
                        Dim m As Measurement = Codata.MeasuredIn(i, y)
                        Check(Bits(m.Value) = r(3) AndAlso Bits(m.StdDev) = r(4), "measured_in " & r(1) & " " & r(2))
                    End If
                Case "years"
                    ' array form
                    Check(String.Join(",", Codata.Years()) = r(1).Trim("["c, "]"c).Replace(" ", ""), "years")
                Case "named"
                    Dim v As Double = CDbl(GetType(Codata).GetMethod(Pascal(r(1))).Invoke(Nothing, Nothing))
                    Check(Bits(v) = r(2), r(1))
            End Select
        Next
        Check(count > 1000, "enough rows replayed")
    End Sub

    Function Main() As Integer
        Dim steps As New List(Of Tuple(Of String, Action))
        Dim rootDir As String = Root()
        steps.Add(Tuple.Create("page", CType(Sub() PageNames(rootDir), Action)))
        steps.Add(Tuple.Create("rejected", CType(AddressOf Rejected, Action)))
        For Each s As Tuple(Of String, Action) In steps
            Try
                s.Item2.Invoke()
            Catch e As Exception
                failures += 1
                Console.Error.WriteLine("FAIL: " & s.Item1 & " crashed: " & e.ToString())
            End Try
        Next
        Dim rust As String = Environment.GetEnvironmentVariable("RUST_RESULTS")
        If String.IsNullOrEmpty(rust) Then
            failures += 1
            Console.Error.WriteLine("FAIL: RUST_RESULTS is not set")
        Else
            Try
                Replay(rust)
            Catch e As Exception
                failures += 1
                Console.Error.WriteLine("FAIL: replay crashed: " & e.ToString())
            End Try
        End If
        Console.WriteLine(checks.ToString(CultureInfo.InvariantCulture) & " checks, " & failures.ToString(CultureInfo.InvariantCulture) & " failures")
        Return If(failures = 0, 0, 1)
    End Function
End Module
