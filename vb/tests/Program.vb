Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Psychro

' Usage: RiceMath.Psychro.Vb.Tests <replay table> <uncertain table> <page>
' Exit code 0 when every test passes, 1 when one fails.
Module Program
    Private ReadOnly Failures As New List(Of String)

    Function Main(args As String()) As Integer
        If args.Length <> 3 Then
            Console.Error.WriteLine("usage: RiceMath.Psychro.Vb.Tests <replay table> <uncertain table> <page>")
            Return 2
        End If
        Run("replay of the table", Sub() Replay(args(0)))
        Run("array form", AddressOf ArrayForm)
        Run("measured numbers", Sub() MeasuredReplay(args(1)))
        Run("error contract", AddressOf ErrorContract)
        Run("function names of the page", Sub() PageNames(args(2)))
        For Each f As String In Failures
            Console.Error.WriteLine("FAIL: " & f)
        Next
        If Failures.Count = 0 Then
            Console.WriteLine("Visual Basic tests: ok")
            Return 0
        End If
        Console.WriteLine("Visual Basic tests: " & Failures.Count.ToString(CultureInfo.InvariantCulture) & " failure(s)")
        Return 1
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
        Catch e As Exception
            Failures.Add(name & ": " & e.GetType().Name & ": " & e.Message)
        End Try
    End Sub

    Private Function Num(t As String) As Double
        Select Case t.ToLowerInvariant()
            Case "inf", "+inf", "infinity"
                Return Double.PositiveInfinity
            Case "-inf", "-infinity"
                Return Double.NegativeInfinity
            Case "nan", "+nan", "-nan"
                Return Double.NaN
            Case Else
                Return Double.Parse(t, CultureInfo.InvariantCulture)
        End Select
    End Function

    ' The outputs of one replay row, in the order of the table.
    Private Function Outputs(fn As String, x As Double()) As Double()
        Select Case fn
            Case "sat_vap_pres"
                Return {Psychro.SatVapPresSi(x(0))}
            Case "hum_ratio_from_rel_hum"
                Return {Psychro.HumRatioFromRelHumSi(x(0), x(1), x(2))}
            Case "calc_from_rel_hum"
                Dim r As CalcFromRelHumResult = Psychro.CalcFromRelHumSi(x(0), x(1), x(2))
                Return {r.HumRatio, r.TWetBulb, r.TDewPoint, r.VapPres, r.MoistAirEnthalpy, r.MoistAirVolume, r.DegreeOfSaturation}
            Case Else
                Return Nothing
        End Select
    End Function

    Private Function OutputsSingle(fn As String, x As Double()) As Double()
        If fn = "sat_vap_pres" Then
            Dim s As Single = Psychro.SatVapPresSi(CSng(x(0)))
            Return {CDbl(s)}
        End If
        Return Nothing
    End Function

    ' Given the replay table, when each form runs, then the result is inside the tolerance of the row.
    Private Sub Replay(table As String)
        Dim values As Integer = 0
        Dim errors As Integer = 0
        Dim singles As Integer = 0
        Dim records As Integer = 0
        For Each line As String In File.ReadLines(table)
            Dim t As String() = line.Trim().Split(CType(Nothing, Char()), StringSplitOptions.RemoveEmptyEntries)
            If t.Length < 5 OrElse (t(0) <> "V" AndAlso t(0) <> "E") OrElse t(3) <> "si" Then
                Continue For
            End If
            Dim f32 As Boolean = t(4) = "f32"
            Dim nin As Integer = If(t(2) = "sat_vap_pres", 1, 3)
            If t(2) <> "sat_vap_pres" AndAlso t(2) <> "hum_ratio_from_rel_hum" AndAlso t(2) <> "calc_from_rel_hum" Then
                Continue For
            End If
            If f32 AndAlso t(2) <> "sat_vap_pres" Then
                Continue For
            End If
            Dim x(nin - 1) As Double
            For i As Integer = 0 To nin - 1
                x(i) = Num(t(5 + i))
            Next
            Dim got As Double() = Nothing
            Try
                got = If(f32, OutputsSingle(t(2), x), Outputs(t(2), x))
            Catch e As PsychroException
                If t(0) = "V" Then
                    Failures.Add("replay " & t(1) & ": unexpected error " & e.Message)
                End If
                errors += 1
                Continue For
            End Try
            If t(0) = "E" Then
                Failures.Add("replay " & t(1) & ": expected an error, got a value")
                Continue For
            End If
            Dim tol As Double = Num(t(5 + nin))
            Dim n As Integer = Integer.Parse(t(6 + nin), CultureInfo.InvariantCulture)
            For j As Integer = 0 To n - 1
                Dim k As Integer = Integer.Parse(t(7 + nin + 4 * j), CultureInfo.InvariantCulture)
                Dim want As Double = Num(t(8 + nin + 4 * j))
                Dim a As Double = Num(t(9 + nin + 4 * j))
                Dim s As Double = Num(t(10 + nin + 4 * j))
                Dim den As Double = a * Math.Abs(want) + s
                If f32 Then
                    want = CDbl(CSng(want))
                End If
                Dim d As Double = Math.Abs(got(k) - want)
                Dim e As Double = If(den > 0, d / den, d)
                If Not (e <= tol) AndAlso Not (Double.IsNaN(want) AndAlso Double.IsNaN(got(k))) AndAlso got(k) <> want Then
                    Failures.Add("replay " & t(1) & " output " & k.ToString(CultureInfo.InvariantCulture) & ": got " &
                                 got(k).ToString("R", CultureInfo.InvariantCulture) & " want " & want.ToString("R", CultureInfo.InvariantCulture))
                End If
            Next
            values += 1
            If f32 Then singles += 1
            If nin = 3 AndAlso t(2) = "calc_from_rel_hum" Then records += 1
        Next
        If values < 10 OrElse errors < 1 OrElse singles < 1 OrElse records < 1 Then
            Failures.Add("replay: too few rows (" & values.ToString(CultureInfo.InvariantCulture) & " values, " &
                         errors.ToString(CultureInfo.InvariantCulture) & " errors, " &
                         singles.ToString(CultureInfo.InvariantCulture) & " single, " &
                         records.ToString(CultureInfo.InvariantCulture) & " records)")
        End If
        Console.WriteLine("replay: " & values.ToString(CultureInfo.InvariantCulture) & " value rows, " & errors.ToString(CultureInfo.InvariantCulture) & " error rows")
    End Sub

    ' Given arrays of inputs, when Bulk runs, then each value has the bits of the plain call.
    Private Sub ArrayForm()
        Dim n As Integer = 20
        Dim tdb(n - 1) As Double
        Dim w(n - 1) As Double
        Dim p(n - 1) As Double
        For i As Integer = 0 To n - 1
            tdb(i) = i
            w(i) = 0.002 + 0.00001 * i
            p(i) = 101325.0
        Next
        Dim r As BulkStatistics.Result = BulkStatistics.Bulk("moist_air_density", "si", New Double()() {tdb, w, p})
        Check(r.Code = 0 AndAlso r.Values.Length = n, "bulk code and length")
        For i As Integer = 0 To n - 1
            Dim one As Double = Psychro.MoistAirDensitySi(tdb(i), w(i), p(i))
            Check(BitConverter.DoubleToInt64Bits(one) = BitConverter.DoubleToInt64Bits(r.Values(i)), "bulk value " & i.ToString(CultureInfo.InvariantCulture))
        Next
    End Sub

    ' Given the reference table, when Measured inputs run, then value and gradient agree with it.
    Private Sub MeasuredReplay(table As String)
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(table)
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Trim().Length = 0 Then
                Continue For
            End If
            Dim t As String() = line.Split(ControlChars.Tab)
            If t(0) <> "si" OrElse (t(1) <> "sat_vap_pres" AndAlso t(1) <> "hum_ratio_from_rel_hum") Then
                Continue For
            End If
            Dim x As Double() = Array.ConvertAll(t(3).Split(","c), Function(s As String) Double.Parse(s, CultureInfo.InvariantCulture))
            Dim g As Double() = Array.ConvertAll(t(4).Split(","c), Function(s As String) Double.Parse(s, CultureInfo.InvariantCulture))
            Dim u(x.Length - 1) As Double
            For i As Integer = 0 To x.Length - 1
                u(i) = 0.00001 * Math.Max(Math.Abs(x(i)), 1.0)
            Next
            Dim r As MeasuredResult
            Dim plain As Double
            If t(1) = "sat_vap_pres" Then
                r = Psychro.SatVapPresSi(New Measured(x(0), u(0)))
                plain = Psychro.SatVapPresSi(x(0))
            Else
                r = Psychro.HumRatioFromRelHumSi(New Measured(x(0), u(0)), New Measured(x(1), u(1)), New Measured(x(2), u(2)))
                plain = Psychro.HumRatioFromRelHumSi(x(0), x(1), x(2))
            End If
            If Not r.IsAvailable Then
                Continue For
            End If
            rows += 1
            Check(BitConverter.DoubleToInt64Bits(r.Value) = BitConverter.DoubleToInt64Bits(plain), "measured value is the plain value")
            Dim got As Double() = r.Gradient
            Dim variance As Double = 0
            For i As Integer = 0 To g.Length - 1
                Check(Math.Abs(got(i) - g(i)) <= 0.000001 * Math.Abs(g(i)) + 0.000000000001, "gradient " & i.ToString(CultureInfo.InvariantCulture))
                variance += got(i) * got(i) * u(i) * u(i)
            Next
            If r.Warnings.Count = 0 Then
                Check(Math.Abs(r.StdDev - Math.Sqrt(variance)) <= 0.000000001 * Math.Sqrt(variance) + 1.0E-300, "std dev from the gradient")
            End If
        Next
        Check(rows >= 2, "measured rows checked: " & rows.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Given a rejected input, when Visual Basic calls the function, then the exception has the kind and the field.
    Private Sub ErrorContract()
        Dim e As PsychroException = Nothing
        Try
            Psychro.HumRatioFromRelHumSi(20.0, 2.0, 101325.0)
        Catch ex As PsychroException
            e = ex
        End Try
        If e Is Nothing Then
            Failures.Add("error contract: no exception was thrown")
            Return
        End If
        Check(e.Kind = PsychroErrorKind.OutOfRange, "kind of out-of-range input")
        Check(e.InputName = "rel_hum" AndAlso e.InputIndex = 1, "input name and index")
        Check(e.Function = "hum_ratio_from_rel_hum_si", "function name")
        Check(e.Message = "out_of_range in hum_ratio_from_rel_hum_si: input rel_hum (number 1)", "message: " & e.Message)
    End Sub

    ' Given the page, when each function header is read, then the assembly has a method of that name.
    Private Sub PageNames(page As String)
        Dim asm As Assembly = GetType(Psychro).Assembly
        Dim names As New HashSet(Of String)
        For Each ty As Type In asm.GetExportedTypes()
            For Each m As MethodInfo In ty.GetMethods(BindingFlags.Public Or BindingFlags.Static)
                names.Add(m.Name)
            Next
        Next
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(File.ReadAllText(page), "^### `(\w+)`", RegexOptions.Multiline)
            Dim n As String = m.Groups(1).Value
            count += 1
            If Not (names.Contains(n) OrElse names.Contains(n & "Si") OrElse names.Contains(n & "Ip")) Then
                Failures.Add("page: no method " & n)
            End If
        Next
        Check(count >= 40, "page function headers: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            Failures.Add("check: " & what)
        End If
    End Sub
End Module
