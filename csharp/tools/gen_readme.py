"""Writes csharp/README.md. The function sections copy the plain words of docs/pages/functions.md.

Run from the repository root: python3 -I csharp/tools/gen_readme.py
Use --batch-only to update only the batch deferral table of the maintained page.
"""

import pathlib
import re
import sys

sys.path.insert(0, "tools")
import check_pages as cp

BATCH_NAMES = ("ellipe_batch", "ellipk_batch", "nome_batch", "parameter_from_nome_batch")
BATCH_REASON = "the other languages get the batch calls with a later task"
BATCH_SECTION = (
    "C# methods evaluate one set of numbers per call. The C batch functions take caller-owned "
    "double buffers, lengths and a first-error index. Their C# methods are deferred:\n\n"
    "| Method | Reason |\n| --- | --- |\n"
    + "\n".join(
        "| `"
        + "".join(part.capitalize() for part in name.split("_"))
        + "` | "
        + BATCH_REASON
        + " |"
        for name in BATCH_NAMES
    )
)

# Update the batch section alone on a page whose other sections are maintained separately.
if sys.argv[1:] == ["--batch-only"]:
    page = pathlib.Path("csharp/README.md")
    text = page.read_text(encoding="utf-8")
    text, count = re.subn(
        r"(?:The C header has no function that takes a slice|"
        r"C# methods evaluate one set of numbers)"
        r".*?(?=\n\n## F# example)",
        lambda _: BATCH_SECTION,
        text,
        count=1,
        flags=re.DOTALL,
    )
    if count != 1:
        sys.exit("csharp/README.md: batch section not found")
    page.write_text(text, encoding="utf-8")
    sys.exit(0)

ROOT = pathlib.Path()
HEADER = (ROOT / "capi/include/ricemath_elliptic.h").read_text(encoding="utf-8").split("\n")
FUNCS = (ROOT / cp.FUNCTIONS).read_text(encoding="utf-8").split("\n")
URL = "https://github.com/ricemath/ricemath-elliptic-modular/tree/main/csharp"


def pascal_name(name: str) -> str:
    """Return the name with each underscore part capitalised and the underscores removed."""
    result = ""
    for part in name.split("_"):
        result += part[:1].upper() + part[1:]
    return result


# C function names (f64 form) and the header comment of each
names, comments, pend = [], {}, None
for ln in HEADER:
    m = re.match(r"/\* (.*) \*/$", ln)
    if m:
        pend = m.group(1)
        continue
    m = re.match(r"^[\w ]+\*? ?rm_elliptic_(\w+)\(", ln)
    if m and not m.group(1).endswith("_f32"):
        names.append(m.group(1))
        if pend and not m.group(1).startswith(("theta_q", "reduce_max", "error_", "version")):
            comments[m.group(1)] = pend

# sections of functions.md by normalised name
secs = {}
i = 0
while i < len(FUNCS):
    if FUNCS[i].startswith("### "):
        key = cp.norm(re.split(r"[(\s]", FUNCS[i][4:].replace("`", "").strip())[0])
        j = i + 1
        body = []
        while j < len(FUNCS) and not FUNCS[j].startswith("#"):
            body.append(FUNCS[j])
            j += 1
        secs[key] = "\n".join(body).strip()
        i = j
    else:
        i += 1

root_fn = cp.root_functions(ROOT)
c_keys = {cp.norm(n) for n in names}
missing = [f for f in root_fn if cp.norm(f) not in c_keys]

SPECIAL = {
    "theta_q_max": (
        "The largest modulus of the nome q that the theta functions accept (a plain number)."
    ),
    "reduce_max_steps": "The step limit of `ReduceTau`, as a count.",
    "version": "The version text of the C library.",
}

out = []
w = out.append
w("# RiceMath.EllipticModular, for C# and .NET")
w("")
w(
    cp.LANGUAGES.replace(
        "[C# and .NET (under construction)](" + cp.BASE + cp.UC + "csharp)",
        "[C# and .NET](" + cp.BASE + "csharp/README.md)",
    )
)
w("")
w(
    "This library calculates a group of special math functions. They are called elliptic "
    "functions, theta functions and modular functions."
)
w(
    "The assembly `RiceMath.EllipticModular` calls the C library of this repository. "
    "It targets `net10.0` and has no other package."
)
w(
    "You give the library a number. It gives back the value, or an `EllipticException` "
    "when the input is not valid."
)
w("")
w("## Install")
w("")
w("Use .NET 10 or later. Add the package. It holds the C library, so you install nothing else:")
w("")
w("```sh")
w("dotnet add package RiceMath.EllipticModular")
w("```")
w("")
w(
    "The package has the C library in `runtimes/<rid>/native/` for `linux-x64`, "
    "`linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`."
)
w(
    "There is no library for `win-arm64`: the repository does not build the C library for "
    "that platform. On it, build the C library yourself and set the variable below."
)
w("")
w("To build from a checkout of the repository instead:")
w("")
w("```sh")
w("cargo build --release -p ricemath-elliptic-modular-capi")
w("dotnet build csharp/src/RiceMath.EllipticModular.csproj")
w("```")
w("")
w("The assembly finds the C library in this order:")
w("")
w("1. The file named by the environment variable `RICEMATH_ELLIPTIC_MODULAR_LIB`.")
w("2. The library of the package, in `runtimes/<rid>/native/` next to your program.")
w(
    "3. The system search, for the file `libricemath_elliptic_modular_capi.so` (Linux), "
    "`libricemath_elliptic_modular_capi.dylib` (macOS) or "
    "`ricemath_elliptic_modular_capi.dll` (Windows)."
)
w("")
w(
    "When none works, the call throws a `DllNotFoundException`. Its message names the "
    "variable and the file name that it expects."
)
w("")
w("## Quick start")
w("")
w("```csharp")
w("using System;")
w("using RiceMath.EllipticModular;")
w("")
w("double k = Elliptic.Ellipk(0.5);")
w("Console.WriteLine(k);")
w("SnCnDn r = Elliptic.JacobiSnCnDn(0.5, 0.3);")
w('Console.WriteLine($"{r.Sn} {r.Cn} {r.Dn}");')
w("Console.WriteLine(Elliptic.Version());")
w("```")
w("")
w("The program prints:")
w("")
w("```text")
w("1.8540746773013717")
w("0.4742156227118206 0.8804087364264624 0.9656789647459512")
w("0.1.2")
w("```")
w("")
w("The first line is K(0.5), the complete elliptic integral of the first kind at m = 0.5.")
w("")
w("## Precision")
w("")
w(
    "A method that takes `double` values works in double precision. A method that takes "
    "`float` values works in single precision and returns the `F32` type of the result. "
    "A call with an `int` literal picks the single precision form: write `1.0` for double "
    "precision."
)
w(
    "A complex number is the type `Complex` or `ComplexF32`. A result with more than one "
    "part is a `readonly record struct`, for example `SnCnDn`, `Theta` or `Reduced`."
)
w("")
w("## Errors")
w("")
w(
    "A call that the library rejects throws one class, `EllipticException`. It has these "
    "properties: `Kind` (an `ErrorKind`), `Position` (the zero-based C argument, or null), "
    "`Field` (the name of the input), `Reason`, and, when the library sets them, "
    "`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. A status code of the "
    "C library never reaches your code as a number. The process goes on after an error."
)
w("")
w("```csharp")
w("try")
w("{")
w("    Elliptic.Ellipk(2.0);")
w("}")
w("catch (EllipticException e)")
w("{")
w('    Console.WriteLine($"{e.Kind} {e.Field} {e.Position}: {e.Reason}");')
w("}")
w("```")
w("")
w("This prints:")
w("")
w("```text")
w("InvalidInput m 0: outside the domain of the function")
w("```")
w("")
w("The C library has two functions that have no public C# method:")
w("")
w(
    "- `rm_elliptic_error_kind` turns a status code into the error kind. The assembly calls "
    "it inside and gives you the enum `ErrorKind`."
)
w(
    "- `rm_elliptic_error_kind_name` gives a text for the kind. The enum has the names, so "
    "no text lookup is needed."
)
w("")
w(BATCH_SECTION)
w("")
w("## F# example")
w("")
w("```fsharp")
w("open RiceMath.EllipticModular")
w("")
w("let k = Elliptic.Ellipk 0.5")
w('printfn "%s" (k.ToString("R"))')
w("")
w("try")
w("    Elliptic.Ellipk 2.0 |> ignore")
w("with :? EllipticException as e ->")
w('    printfn "%A %s" e.Kind e.Field')
w("```")
w("")
w("This prints `1.8540746773013717` and then `InvalidInput m`.")
w("")
w("## Visual Basic example")
w("")
w("```vb")
w("Imports System")
w("Imports RiceMath.EllipticModular")
w("")
w("Module Example")
w("    Sub Main()")
w('        Console.WriteLine(Elliptic.Ellipk(0.5R).ToString("R"))')
w("        Try")
w("            Elliptic.Ellipk(2.0R)")
w("        Catch e As EllipticException")
w('            Console.WriteLine(e.Kind.ToString() & " " & e.Field)')
w("        End Try")
w("    End Sub")
w("End Module")
w("```")
w("")
w(
    "This prints `1.8540746773013717` and then `InvalidInput m`. Write `0.5R` so that "
    "Visual Basic picks the double precision method."
)
w("")
w("## Units and inputs")
w("")
w(
    "- `m` is the parameter m = k squared (no unit). `q` is the nome. `tau` is a point in "
    "the upper half plane. An angle `phi` is in radians."
)
w(
    "- The valid range of each input is in the XML documentation of the method and on the "
    "function page of the C library, `docs/c-api.md`."
)
w("")
w("## Functions")
w("")
w(
    "Each section names the double precision method. The single precision method has the "
    "same name and `float` arguments."
)
w("")
for n in names:
    if n.startswith("error_kind") or n in BATCH_NAMES:
        continue
    key = cp.norm(n)
    w("### " + pascal_name(n))
    if key in secs:
        w(secs[key])
    else:
        w(SPECIAL.get(n) or comments.get(n, "") or "")
    w("")
if missing:
    w("Not in this language: " + ", ".join(missing))
    w("")
w("## Numbers with an uncertainty")
w("")
w(
    "Plain calls do not change: the same methods, types, errors and result bits. "
    "A second method with the same name takes a `Measured` for each real argument "
    "and returns an `Uncertain`. Plain call:"
)
w("")
w("```csharp")
w("double k = Elliptic.Ellipk(0.5);")
w("```")
w("")
w("Uncertain call (`Measured.Exact(x)` is an exact input):")
w("")
w("```csharp")
w("Uncertain k = Elliptic.Ellipk(new Measured(0.5, 0.01));")
w('Console.WriteLine(k.Value + " +/- " + k.StdDev);')
w("```")
w("")
w(
    "A value within 2 standard deviations of the end of its range gives the full result and a "
    "warning, which `ToString` shows: `3.6956373629898738 +/- "
    "0.49446321787642633 (warning: near_limit: m)`. "
    "A result that is unavailable has `IsAvailable` false, and reading `Value` throws an "
    "`EllipticException` with the reason. The method with the ending `Propagate` takes "
    "spans and a correlation matrix. The scope is in docs/uncertainty-scope.md "
    "(real inputs only)."
)
w("")
w("## Release notes")
w("")
w(
    "- 0.1.2: the first release of the C# assembly. It has a method for each function of the "
    "C library, a single exception class and the loader above."
)
w("")
w("More: " + URL)
w("")
w(cp.FOOTER)
(ROOT / "csharp/README.md").write_text("\n".join(out) + "\n", encoding="utf-8")
print(len(names), "functions;", "not in C:", missing)
