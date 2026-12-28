Imports RiceMath.Qinfo

Module Program
    Sub Main()
        Dim mixed As Double() = {0.5, 0, 0, 0, 0, 0, 0.5, 0}
        Console.WriteLine(Qinfo.Purity(2, mixed).ToString("F4", Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine(Qinfo.VonNeumannEntropy(2, mixed).ToString("F4", Globalization.CultureInfo.InvariantCulture))
        Try
            Qinfo.Purity(2, New Double(1) {})
        Catch e As QinfoException
            Console.WriteLine($"{e.Kind} {e.Field}")
        End Try
    End Sub
End Module
