Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Text.RegularExpressions
Imports RiceMath.EllipticModular

' Visual Basic calls the C# assembly. This program checks one function of each form
' against the tables that the C# tests replay, at the tolerance of the C# test.
Module Program
    Private ReadOnly Failures As New List(Of String)

    Private Function Num(s As String) As Double
        Select Case s.ToLowerInvariant()
            Case "nan"
                Return Double.NaN
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Opt(s As String) As Double
        Return If(s = "-", 0.0R, Num(s))
    End Function

    Private Function Hypot(x As Double, y As Double) As Double
        Dim m As Double = Math.Max(Math.Abs(x), Math.Abs(y))
        If m = 0.0R OrElse Double.IsNaN(m) OrElse Double.IsInfinity(m) Then
            Return m
        End If
        Return m * Math.Sqrt(Math.Pow(x / m, 2) + Math.Pow(y / m, 2))
    End Function

    Private Function FixtureDir() As String
        Dim d As String = Environment.GetEnvironmentVariable("RICEMATH_FIXTURES")
        Return If(String.IsNullOrEmpty(d), "tests/fixtures", d)
    End Function

    Private Function Rows(file As String) As List(Of String())
        Dim result As New List(Of String())
        Dim header As Boolean = True
        For Each line As String In File.ReadAllLines(file)
            If line.Length = 0 OrElse line.StartsWith("#", StringComparison.Ordinal) Then
                Continue For
            End If
            If header Then
                header = False
                Continue For
            End If
            result.Add(line.Split(ControlChars.Tab))
        Next
        Return result
    End Function

    ' One function of each form: numbers only (Ellipk), Single (Ellipk), structure (JacobiSnCnDn),
    ' complex record (Theta3). Returns Nothing for a function that is not replayed here.
    Private Function Call64(f As String, a As Double, ai As Double, b As Double, bi As Double) As Double()
        Select Case f
            Case "ellipk"
                Return {Elliptic.Ellipk(a), 0.0R}
            Case "jacobi_sn"
                Return {Elliptic.JacobiSnCnDn(a, b).Sn, 0.0R}
            Case "jacobi_cn"
                Return {Elliptic.JacobiSnCnDn(a, b).Cn, 0.0R}
            Case "jacobi_dn"
                Return {Elliptic.JacobiSnCnDn(a, b).Dn, 0.0R}
            Case "theta3"
                Dim t As Complex = Elliptic.Theta3(New Complex(a, ai), New Complex(b, bi))
                Return {t.Re, t.Im}
            Case Else
                Return Nothing
        End Select
    End Function

    Private Function Call32(f As String, a As Double, b As Double) As Double()
        If f = "ellipk" Then
            Return {CDbl(Elliptic.Ellipk(CSng(a))), 0.0R}
        End If
        If f = "jacobi_sn" Then
            Return {CDbl(Elliptic.JacobiSnCnDn(CSng(a), CSng(b)).Sn), 0.0R}
        End If
        Return Nothing
    End Function

    Private Function Replay(file As String, f32 As Boolean) As Integer
        Dim eps As Double = Math.ScaleB(1.0R, If(f32, -23, -52))
        Dim count As Integer = 0
        For Each r As String() In Rows(file)
            Dim y As Double()
            Dim label As String = Path.GetFileName(file) & ": " & String.Join(" ", r)
            Try
                If f32 Then
                    y = Call32(r(0), Opt(r(1)), Opt(r(3)))
                Else
                    y = Call64(r(0), Opt(r(1)), Opt(r(2)), Opt(r(3)), Opt(r(4)))
                End If
                If y Is Nothing Then
                    Continue For
                End If
                count += 1
                If r(10) <> "-" Then
                    Failures.Add(label & " should fail with " & r(10))
                    Continue For
                End If
                Dim dist As Double = Hypot(y(0) - Num(r(5)), y(1) - Opt(r(6)))
                If Not (dist <= Num(r(8)) * eps * Num(r(7))) Then
                    Failures.Add(label & " got " & y(0).ToString("R", CultureInfo.InvariantCulture))
                End If
            Catch e As EllipticException
                count += 1
                If r(10) = "-" OrElse Not r(10).StartsWith(e.Kind.ToString(), StringComparison.Ordinal) Then
                    Failures.Add(label & " threw " & e.Message)
                End If
            End Try
        Next
        Return count
    End Function

    Private Sub TestReplay()
        Dim dir As String = FixtureDir()
        Dim n As Integer = Replay(Path.Combine(dir, "values.tsv"), False)
        Dim n32 As Integer = Replay(Path.Combine(dir, "values_f32.tsv"), True)
        If n < 20 OrElse n32 < 5 Then
            Failures.Add("too few rows replayed: " & n.ToString(CultureInfo.InvariantCulture) & " " & n32.ToString(CultureInfo.InvariantCulture))
        End If
        Console.WriteLine("vb replay rows: " & n.ToString(CultureInfo.InvariantCulture) & " double, " & n32.ToString(CultureInfo.InvariantCulture) & " single")
    End Sub

    ' Measured number with a standard deviation: the reference table of the C# tests.
    Private Sub TestMeasured()
        Dim sd As Double() = {0.002R, 0.004R, 0.006R, 0.008R}
        Dim count As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine("tests", "data", "uncertain_reference.tsv"))
            If line.Length = 0 OrElse line(0) = "#"c Then
                Continue For
            End If
            Dim c As String() = line.Split(ControlChars.Tab)
            If c(0) <> "ellipk" AndAlso c(0) <> "jacobi_sn" Then
                Continue For
            End If
            Dim v As New List(Of Double)
            Dim x As Double
            Do While v.Count < 4 AndAlso Double.TryParse(c(1 + v.Count), NumberStyles.Float, CultureInfo.InvariantCulture, x)
                v.Add(x)
            Loop
            Dim want As Double = 0.0R
            For i As Integer = 0 To v.Count - 1
                Dim g As Double = Double.Parse(c(5 + i), CultureInfo.InvariantCulture)
                want += g * sd(i) * g * sd(i)
            Next
            want = Math.Sqrt(want)
            Dim r As Uncertain
            Dim plain As Double
            If c(0) = "ellipk" Then
                r = Elliptic.Ellipk(New Measured(v(0), sd(0)))
                plain = Elliptic.Ellipk(v(0))
            Else
                r = Elliptic.JacobiSn(New Measured(v(0), sd(0)), New Measured(v(1), sd(1)))
                plain = Elliptic.JacobiSn(v(0), v(1))
            End If
            count += 1
            If BitConverter.DoubleToInt64Bits(r.Value) <> BitConverter.DoubleToInt64Bits(plain) Then
                Failures.Add("measured: " & c(0) & " value differs from the plain value")
            End If
            If Not (Math.Abs(r.StdDev - want) <= 1.0E-9 * want) Then
                Failures.Add("measured: " & c(0) & " std_dev " & r.StdDev.ToString("R", CultureInfo.InvariantCulture) & " reference " & want.ToString("R", CultureInfo.InvariantCulture))
            End If
            If r.Gradient.Count <> v.Count Then
                Failures.Add("measured: " & c(0) & " gradient length")
            End If
        Next
        If count < 2 Then
            Failures.Add("measured: too few rows " & count.ToString(CultureInfo.InvariantCulture))
        End If
        Dim k As Uncertain = Elliptic.Ellipk(New Measured(0.5R, 0.01R))
        If Not k.ToString().StartsWith("1.8540746773013717 +/- ", StringComparison.Ordinal) Then
            Failures.Add("measured: ToString gave " & k.ToString())
        End If
    End Sub

    ' Array form: the Propagate method takes the values, the standard deviations and the correlation.
    Private Sub TestArray()
        Dim res As Uncertain() = Elliptic.EllipkPropagate({0.5R}, {0.01R})
        Dim one As Uncertain = Elliptic.Ellipk(New Measured(0.5R, 0.01R))
        If res.Length <> 1 OrElse Not (Math.Abs(res(0).StdDev - one.StdDev) <= 1.0E-12) Then
            Failures.Add("array: EllipkPropagate differs from the Measured call")
        End If
    End Sub

    Private Sub TestError()
        Dim e As EllipticException = Nothing
        Try
            Elliptic.Ellipk(Double.NaN)
        Catch ex As EllipticException
            e = ex
        End Try
        If e Is Nothing OrElse e.Kind <> ErrorKind.InvalidInput OrElse e.Field <> "m" OrElse e.Reason.Length = 0 Then
            Failures.Add("error: Ellipk(NaN) did not give InvalidInput with the field m")
        End If
        Try
            Elliptic.Ellipk(2.0R)
            Failures.Add("error: Ellipk(2) did not throw")
        Catch ex As EllipticException
            If ex.Kind <> ErrorKind.InvalidInput OrElse ex.Field <> "m" Then
                Failures.Add("error: Ellipk(2) gave " & ex.Message)
            End If
        End Try
        ' The process goes on after an error.
        If Math.Abs(Elliptic.Ellipk(0.0R) - Math.PI / 2) > 1.0E-15 Then
            Failures.Add("error: Ellipk(0) is wrong after an error")
        End If
    End Sub

    ' Each function name of the page exists in the assembly.
    Private Sub TestPage()
        Dim page As String = Path.Combine("vb", "README.md")
        Dim names As New HashSet(Of String)
        For Each m As Match In Regex.Matches(File.ReadAllText(page), "^### (\w+)", RegexOptions.Multiline)
            names.Add(m.Groups(1).Value.Replace("_", "").ToLowerInvariant())
        Next
        Dim have As New HashSet(Of String)
        For Each mi As Reflection.MethodInfo In GetType(Elliptic).GetMethods()
            have.Add(mi.Name.ToLowerInvariant())
        Next
        For Each n As String In names
            If Not have.Contains(n) Then
                Failures.Add("page: the assembly has no function " & n)
            End If
        Next
        If names.Count < 30 Then
            Failures.Add("page: only " & names.Count.ToString(CultureInfo.InvariantCulture) & " functions")
        End If
    End Sub

    Function Main() As Integer
        TestReplay()
        TestMeasured()
        TestArray()
        TestError()
        TestPage()
        If Failures.Count > 0 Then
            For Each f As String In Failures.Take(30)
                Console.Error.WriteLine(f)
            Next
            Console.Error.WriteLine("FAILED: " & Failures.Count.ToString(CultureInfo.InvariantCulture) & " checks")
            Return 1
        End If
        Console.WriteLine("vb tests ok")
        Return 0
    End Function
End Module
