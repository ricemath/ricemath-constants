Imports System
Imports System.Globalization
Imports RiceMath.Constants

Module Example
    Sub Main()
        Console.WriteLine(Codata.SpeedOfLight().ToString(CultureInfo.InvariantCulture))
        Dim index As UInteger = Codata.FromKey("electron_mass")
        Dim m As Measurement = Codata.Measured(index)
        Console.WriteLine(m.Value.ToString("E10", CultureInfo.InvariantCulture) & " +/- " & m.StdDev.ToString("E1", CultureInfo.InvariantCulture))
        Console.WriteLine(Codata.Unit(index))
    End Sub
End Module
