Imports System
Imports RiceMath.EllipticModular

Module Example
    Sub Main()
        Console.WriteLine(Elliptic.Ellipk(0.5R).ToString("R"))
        Try
            Elliptic.Ellipk(2.0R)
        Catch e As EllipticException
            Console.WriteLine(e.Kind.ToString() & " " & e.Field)
        End Try
    End Sub
End Module
