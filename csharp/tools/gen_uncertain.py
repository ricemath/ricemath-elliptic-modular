"""Writes csharp/src/Uncertain.Generated.cs and Native.Uncertain.Generated.cs from capi/include/ricemath_elliptic_uncertain.h.

Run from the repository root: python3 -I csharp/tools/gen_uncertain.py
"""

import ast
import re
from pathlib import Path

HEADER = Path("capi/include/ricemath_elliptic_uncertain.h").read_text(encoding="utf-8").split("\n")


def _reuse(fn: str):
    """Load one function from gen_native.py without running that script."""
    src = Path("csharp/tools/gen_native.py").read_text(encoding="utf-8")
    node = next(n for n in ast.parse(src).body if isinstance(n, ast.FunctionDef) and n.name == fn)
    scope: dict = {}
    exec(compile(ast.Module([node], []), "gen_native.py", "exec"), scope)  # noqa: S102
    return scope[fn]


pas = _reuse("pas")


def doc(s: str) -> str:
    """Return the text escaped for an XML comment."""
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


funcs = {}
pending = None
for ln in HEADER:
    m = re.match(r"/\* (.*?)\. _propagate:", ln)
    if m:
        pending = m.group(1)
        continue
    m = re.match(r"int32_t rm_elliptic_(\w+)_u\((.*)\);$", ln)
    if m and not m.group(1).endswith("_f32"):
        name, args = m.groups()
        ins = re.findall(r"rm_measured (\w+)", args)
        outs = 3 if "sn_cn_dn_measured" in args else 1
        funcs[name] = (pending, ins, outs)

nat = [
    "using System.Runtime.InteropServices;", "", "namespace RiceMath.EllipticModular;", "",
    "internal static partial class Native", "{",
]
pub = [
    "using System;", "using System.Runtime.InteropServices;", "",
    "namespace RiceMath.EllipticModular;", "",
    "public static partial class Elliptic", "{",
]
for name, (desc, ins, outs) in funcs.items():
    P = pas(name)
    nat += [
        f'    [LibraryImport(Library, EntryPoint = "rm_elliptic_{name}_propagate")]',
        (
            f"    internal static partial int {P}Propagate(in double value, in double stdDev, in double corr, "
            "ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);"
        ),
        "",
    ]
    n = len(ins)
    names = ", ".join(f'"{i}"' for i in ins)
    pub += [
        f"    /// <summary>{doc(desc)}, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>",
        '    /// <param name="value">The values of the inputs.</param>',
        '    /// <param name="stdDev">The standard deviations of the inputs.</param>',
        '    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>',
        '    /// <returns>One result for each output, each with its gradient.</returns>',
        '    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>',
        f"    public static Uncertain[] {P}Propagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)",
        "    {",
        f"        UncertainSupport.CheckLengths(value, stdDev, corr, {n});",
        f"        Span<double> outValue = stackalloc double[{outs}];",
        f"        Span<double> outStdDev = stackalloc double[{outs}];",
        f"        Span<int> outNote = stackalloc int[{outs}];",
        f"        Span<double> outGrad = stackalloc double[{outs * n}];",
        "        NativeDetail detail = default;",
        f"        int code = Native.{P}Propagate(",
        "            in MemoryMarshal.GetReference(value),",
        "            in MemoryMarshal.GetReference(stdDev),",
        "            in UncertainSupport.Optional(corr),",
        "            ref MemoryMarshal.GetReference(outValue),",
        "            ref MemoryMarshal.GetReference(outStdDev),",
        "            ref MemoryMarshal.GetReference(outNote),",
        "            ref MemoryMarshal.GetReference(outGrad),",
        "            ref detail);",
        "        if (code != 0)",
        "        {",
        "            throw EllipticException.FromNative(code, in detail);",
        "        }",
        "",
        f"        return UncertainSupport.Build(new[] {{ {names} }}, outValue, outStdDev, outNote, outGrad);",
        "    }",
        "",
    ]
    params = ", ".join(f"Measured {i}" for i in ins)
    vals = ", ".join(f"{i}.Value" for i in ins)
    sds = ", ".join(f"{i}.StdDev" for i in ins)
    ret = "SnCnDnUncertain" if outs == 3 else "Uncertain"
    pub += [
        f"    /// <summary>{doc(desc)}, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>",
    ]
    pub += [f'    /// <param name="{i}">The measured input {i}.</param>' for i in ins]
    pub += [
        "    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>",
        '    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>',
        f"    public static {ret} {P}({params})",
        "    {",
        f"        Uncertain[] r = {P}Propagate([{vals}], [{sds}]);",
        "        return " + ("new SnCnDnUncertain(r[0], r[1], r[2]);" if outs == 3 else "r[0];"),
        "    }",
        "",
    ]
nat.append("}")
pub.append("}")
Path("csharp/src/Native.Uncertain.Generated.cs").write_text("\n".join(nat) + "\n", encoding="utf-8")
Path("csharp/src/Uncertain.Generated.cs").write_text("\n".join(pub) + "\n", encoding="utf-8")
print(len(funcs), "functions")
