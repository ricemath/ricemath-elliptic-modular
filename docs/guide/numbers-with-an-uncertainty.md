# Use numbers with an uncertainty

A measured number has a value and a standard deviation. A method of this library can take such numbers and return a result with its own standard deviation. A plain call does not change.

## Choose a language

This page has one section for each language that has the feature. The functions in scope are listed in [the scope page](../uncertainty-scope.md). Only real inputs are in scope: the functions that take a Complex number are not.

## C# and .NET

The plain call comes first. It takes `double` or `float` and returns the same type:

```csharp
double k = Elliptic.Ellipk(0.5);
```

The uncertain call has the same name. Each real argument is one `Measured(value, stdDev)`, in the order of the plain method. Use `Measured.Exact(x)` for an exact input:

```csharp
Uncertain k = Elliptic.Ellipk(new Measured(0.5, 0.01));
Console.WriteLine(k); // value +/- standard deviation
```

| Plain call | Uncertain call |
|---|---|
| `Elliptic.JacobiSn(0.3, 0.5)` | `Elliptic.JacobiSn(new Measured(0.3, 0.002), Measured.Exact(0.5))` |

The value of the result has the same bits as the plain result. The standard deviation uses the partial derivatives of the function and, when you give none, independent inputs. The lower-level method `JacobiSnPropagate` takes spans of values and standard deviations and a correlation matrix.

When the value of an input is within 2 standard deviations of the end of its range, the result is complete and `Warnings` names that input. When a result jumps across a seam, `IsAvailable` is false and `Value` throws an `EllipticException` with the reason. A standard deviation that is negative, infinite or NaN throws an exception of kind `BadStdDev`.
