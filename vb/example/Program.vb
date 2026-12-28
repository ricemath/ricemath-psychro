Imports RiceMath.Psychro

Module Example
    Sub Main()
        Dim kelvin As Double = Psychro.TKelvinFromTCelsiusSi(25.0)
        Console.WriteLine(kelvin.ToString("F2", Globalization.CultureInfo.InvariantCulture) & " K")
    End Sub
End Module
