"""Writes csharp/src/Types.cs, Native.Generated.cs and Elliptic.cs from the C header.

The header is capi/include/ricemath_elliptic.h.
Run from the repository root: python3 -I csharp/tools/gen_native.py
"""

import re
from pathlib import Path

HEADER = Path("capi/include/ricemath_elliptic.h").read_text(encoding="utf-8").split("\n")


def pas(s: str) -> str:
    """Return the PascalCase form of a snake_case name."""
    return "".join(p[:1].upper() + p[1:] for p in s.split("_"))


PRIM = {
    "double": "double", "float": "float", "int32_t": "int", "int64_t": "long",
    "uint8_t": "byte", "uint32_t": "uint", "uint64_t": "ulong", "size_t": "nuint",
    "void": "void",
}


def camel(s: str) -> str:
    """Return the camelCase form of a snake_case name."""
    h, *t = s.split("_")
    return h + "".join(x[:1].upper() + x[1:] for x in t)


def ty(c: str) -> str:
    """Return the C# type name of a C type name."""
    c = c.strip()
    if c in PRIM:
        return PRIM[c]
    assert c.startswith("rm_elliptic_"), c
    return pas(c[len("rm_elliptic_"):])


def doc(s: str) -> str:
    """Return the text escaped for an XML comment, with backticks as c tags."""
    s = s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    return re.sub(r"`([^`]*)`", r"<c>\1</c>", s)


structs = []
funcs = []
pending = None
for ln in HEADER:
    m = re.match(r"typedef struct \{(.*)\} (\w+);", ln)
    if m:
        if m.group(2) != "rm_elliptic_error_detail":
            fs = [f.strip().rsplit(" ", 1) for f in m.group(1).split(";") if f.strip()]
            structs.append((ty(m.group(2)), [(ty(a), pas(b)) for a, b in fs]))
        continue
    m = re.match(r"/\* (.*) \*/$", ln)
    if m:
        pending = m.group(1)
        continue
    m = re.match(r"^(const char \*|\w+) ?(rm_elliptic_\w+)\((.*)\);$", ln)
    if m:
        ret, name, args = m.groups()
        ps = [] if args == "void" else [a.strip() for a in args.split(",")]
        ps = [re.sub(r"(\w+)$", lambda m: m.group(1) if m.group(1) in ("detail", "out") else camel(m.group(1)), a) for a in ps]
        funcs.append((ret.strip(), name, ps, pending))

out = ["namespace RiceMath.EllipticModular;", ""]
for n, fs in structs:
    fields = ", ".join(f"{a} {b}" for a, b in fs)
    out.append("/// <summary>The C struct of the same name.</summary>")
    out.append(f"public readonly record struct {n}({fields});")
    out.append("")
Path("csharp/src/Types.cs").write_text("\n".join(out), encoding="utf-8")

nat = [
    "using System;", "using System.Runtime.InteropServices;", "", "namespace RiceMath.EllipticModular;", "",
    "internal static partial class Native", "{",
    '    internal const string Library = "ricemath_elliptic_modular_capi";', "",
]
pub = [
    "using System;", "using System.Runtime.InteropServices;", "", "namespace RiceMath.EllipticModular;", "",
    (
        "/// <summary>The functions of the library. Each call is thread safe and keeps no state."
        "</summary>"
    ),
    "public static class Elliptic", "{",
]
last_desc = ""
for ret, name, ps, pend in funcs:
    short = name[len("rm_elliptic_"):]
    P = pas(short)
    entry = f'    [LibraryImport(Library, EntryPoint = "{name}")]'
    has_detail = any(q.endswith("*detail") for q in ps)
    if ret == "int32_t" and short not in ("error_kind",) and not has_detail:
        args, ca = [], []
        for q in ps:
            t, n = q.rsplit(" ", 1)
            args.append(f"{ty(t)} {n}")
            ca.append(n)
        nat += [entry, f'    internal static partial int {P}({", ".join(args)});', ""]
        if pend:
            last_desc = pend
        pub += [
            f"    /// <summary>{doc(last_desc)}</summary>",
            "    /// <returns>True when the C function returns a value other than 0.</returns>",
            f'    public static bool {P}({", ".join(args)}) => Native.{P}({", ".join(ca)}) != 0;',
            "",
        ]
    elif ret == "int32_t" and short != "error_kind":
        args, pa, ca, checks = [], [], [], []
        outt = None
        spans = []
        prim = r"(const )?(u?int(8|32|64)_t|double|float) \*"
        for i, p in enumerate(ps):
            is_buf = i + 1 < len(ps) and ps[i + 1].startswith("size_t ")
            if p.endswith("*out") and not (is_buf and re.match(prim + "out$", p)):
                outt = ty(p[:-4])
                args.append(f"out {outt} result")
                ca.append(f"out {outt} result")
            elif p.endswith("*detail"):
                args.append("ref NativeDetail detail")
                ca.append("ref detail")
            elif is_buf or (re.match(prim + r"\w+$", p) and not p.endswith("*out")):
                mm = re.match(r"(const )?(\w+) \*(\w+)$", p)
                assert mm is not None, p
                kind = "ReadOnlySpan" if mm.group(1) else "Span"
                nm = "output" if mm.group(3) == "out" else mm.group(3)
                sp = f"{kind}<{ty(mm.group(2))}> {nm}"
                spans.append((nm, bool(mm.group(1))))
                args.append(sp)
                pa.append(sp)
                ca.append(nm)
            elif p.startswith("size_t "):
                nm = p.split(" ")[1]
                args.append(f"nuint {nm}")
                if nm == "n":
                    src = spans[0][0]
                    for other, _ in spans[1:]:
                        if not other.startswith("out"):
                            checks += [
                                f"        if ({other}.Length < {src}.Length)",
                                "        {",
                                f'            throw new ArgumentException("{other} is shorter than {src}.");',
                                "        }",
                                "",
                            ]
                else:
                    src = "output" if nm == "outLen" else nm[: -len("Len")]
                ca.append(f"(nuint){src}.Length")
            elif p.startswith("const"):
                mm = re.match(r"const (\w+) \*(\w+)", p)
                assert mm is not None, p
                args.append(f"in {ty(mm.group(1))} {mm.group(2)}")
                pa.append(f"{ty(mm.group(1))} {mm.group(2)}")
                ca.append("in " + mm.group(2))
            else:
                t, n = p.rsplit(" ", 1)
                args.append(f"{ty(t)} {n}")
                pa.append(f"{ty(t)} {n}")
                ca.append(n)
        nat += [entry, f'    internal static partial int {P}({", ".join(args)});', ""]
        if pend:
            last_desc = pend
        pub_name = pas(short.removesuffix("_f32"))
        pub += [
            f"    /// <summary>{doc(last_desc)}</summary>",
            (
                '    /// <exception cref="EllipticException">The library rejected the input.'
                "</exception>"
            ),
            f'    public static {outt or "void"} {pub_name}({", ".join(pa)})',
            "    {",
            *checks,
            "        NativeDetail detail = default;",
            f'        int code = Native.{P}({", ".join(ca)});',
            "        if (code != 0)",
            "        {",
            "            throw EllipticException.FromNative(code, in detail);",
            "        }",
            *(["", "        return result;"] if outt else []),
            "    }",
            "",
        ]
    elif short == "error_kind":
        nat += [entry, "    internal static partial int ErrorKind(int code);", ""]
    elif short == "error_kind_name":
        nat += [entry, "    internal static partial nint ErrorKindName(int code);", ""]
    elif short == "version":
        nat += [entry, "    internal static partial nint Version();", ""]
        pub += [
            "    /// <summary>The version text of the C library.</summary>",
            "    /// <returns>The version text.</returns>",
            (
                "    public static string Version() => "
                "Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;"
            ),
            "",
        ]
    else:
        rt = ty(ret)
        sig = ", ".join(f"{ty(q.rsplit(' ', 1)[0])} {q.rsplit(' ', 1)[1]}" for q in ps)
        callargs = ", ".join(q.rsplit(" ", 1)[1] for q in ps)
        nat += [entry, f"    internal static partial {rt} {P}({sig});", ""]
        pt = "ulong" if rt == "nuint" else rt
        cast = "(ulong)" if rt == "nuint" else ""
        const_name = short.replace("_", " ")
        pub += [
            f"    /// <summary>The constant {const_name} of the C library.</summary>",
            "    /// <returns>The value.</returns>",
            f"    public static {pt} {P}({sig}) => {cast}Native.{P}({callargs});",
            "",
        ]
nat.append("}")
pub.append("}")
Path("csharp/src/Native.Generated.cs").write_text("\n".join(nat) + "\n", encoding="utf-8")
Path("csharp/src/Elliptic.cs").write_text("\n".join(pub) + "\n", encoding="utf-8")
print(len(funcs), "functions")
