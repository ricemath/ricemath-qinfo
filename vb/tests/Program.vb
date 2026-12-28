Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text
Imports RiceMath.Qinfo

''' <summary>Visual Basic test program: it returns a non-zero exit code when a check fails.</summary>
Module Program
    Private ReadOnly Failures As New StringBuilder()

    Function Main(args As String()) As Integer
        If args.Length <> 2 Then
            Console.Error.WriteLine("usage: values.tsv README.md")
            Return 2
        End If
        Replay(args(0))
        Rejected()
        PageNames(args(1))
        If Failures.Length > 0 Then
            Console.Error.WriteLine(Failures.ToString())
            Return 1
        End If
        Console.WriteLine("ok Visual Basic tests")
        Return 0
    End Function

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            Failures.Append(message).Append(vbLf)
        End If
    End Sub

    Private Function Number(s As String) As Double
        Select Case s.ToLowerInvariant()
            Case "nan"
                Return Double.NaN
            Case "inf", "+inf", "infinity"
                Return Double.PositiveInfinity
            Case "-inf", "-infinity"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Nums(s As String) As Double()
        If s = "-" Then
            Return New Double() {}
        End If
        Return s.Split(";"c).Select(AddressOf Number).ToArray()
    End Function

    Private Function Worst(y As Double(), o As Double()) As Double
        Dim w As Double = 0
        If y.Length < o.Length Then
            Return Double.PositiveInfinity
        End If
        For k As Integer = 0 To y.Length - 1
            Dim want As Double = If(k < o.Length, o(k), 0.0)
            Dim diff As Double = Math.Abs(y(k) - want)
            w = If(Double.IsNaN(diff), Double.PositiveInfinity, Math.Max(w, diff))
        Next
        Return w
    End Function

    ' One function of each form is replayed: numbers only and Single (purity), array (bloch_vector),
    ' structure (hermitian_eigen), counted array (qubit_channel_kraus).
    Private Sub Replay(path As String)
        Dim eps As Double = Math.Pow(2, -52)
        Dim epsSingle As Double = Math.Pow(2, -23)
        Dim rows As Integer = 0
        Dim errors As Integer = 0
        For Each line As String In File.ReadAllLines(path)
            If line.Length = 0 OrElse line.StartsWith("#"c) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If
            Dim c As String() = line.Split(vbTab(0))
            Dim name As String = c(0)
            If name <> "purity" AndAlso name <> "bloch_vector" AndAlso name <> "hermitian_eigen" AndAlso name <> "qubit_channel_kraus" Then
                Continue For
            End If
            Dim at As String = $"{name} {c(1)} {c(2)}"
            Dim d As Integer = If(c(3) = "-", 0, Integer.Parse(c(3).Split(";"c)(0), CultureInfo.InvariantCulture))
            Dim a As Double() = Nums(c(4))
            Dim want As String = c(5)
            Dim o As Double() = Nums(c(6))
            Dim bound As Double = If(want = "-", Number(c(8)) * eps * Number(c(7)), 0.0)
            Try
                Dim y As Double()
                Select Case name
                    Case "purity"
                        y = New Double() {Qinfo.Purity(d, a)}
                        If want = "-" Then
                            Dim single32 As Single() = a.Select(Function(v) CSng(v)).ToArray()
                            Dim ys As Double = Qinfo.Purity(d, single32)
                            Check(Math.Abs(ys - o(0)) <= 8 * epsSingle * Number(c(7)), $"{at}: Single result {ys} too far from {o(0)}")
                        End If
                    Case "bloch_vector"
                        y = Qinfo.BlochVector(a)
                    Case "hermitian_eigen"
                        Dim e As Eigen(Of Double) = Qinfo.HermitianEigen(d, a)
                        y = e.Values
                    Case Else
                        Dim k As Counted(Of Double) = Qinfo.QubitChannelKraus(CType([Enum].Parse(GetType(QubitChannel), c(1), True), QubitChannel), a(0))
                        y = k.Out
                End Select
                rows += 1
                Check(want = "-", $"{at}: expected error {want}")
                If want = "-" Then
                    Dim w As Double = Worst(y, o)
                    Check(w <= bound, $"{at}: error {w} above {bound}")
                End If
            Catch ex As QinfoException
                rows += 1
                errors += 1
                Check(want.StartsWith("InvalidInput:", StringComparison.Ordinal) AndAlso ex.Kind = ErrorKind.InvalidInput AndAlso ex.Field = want.Substring("InvalidInput:".Length), $"{at}: expected {want}, got {ex.Message}")
            End Try
        Next
        Check(rows >= 100, $"only {rows} rows were replayed")
        Console.WriteLine($"  replay: {rows} rows, {errors} error rows")
    End Sub

    ' A rejected input: the exception has the kind and the field.
    Private Sub Rejected()
        Try
            Qinfo.Purity(2, New Double(1) {})
            Check(False, "purity of a short matrix did not fail")
        Catch ex As QinfoException
            Check(ex.Kind = ErrorKind.InvalidInput, $"kind was {ex.Kind}")
            Check(ex.Field = "rho", $"field was {ex.Field}")
        End Try
    End Sub

    ' Each function name of the page must be a method of the assembly.
    Private Sub PageNames(path As String)
        Dim methods As New HashSet(Of String)(GetType(Qinfo).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each line As String In File.ReadAllLines(path)
            If line.StartsWith("### ", StringComparison.Ordinal) AndAlso Not line.StartsWith("### Example", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(4).Trim("`"c, " "c)
                count += 1
                Check(methods.Contains(name), $"page names {name}, which is not in the assembly")
            End If
        Next
        Check(count >= 50, $"only {count} function names on the page")
    End Sub
End Module
