"""Write the Swift wrapper files and the function table of swift/README.md.

The tool reads the two C headers of the C library and writes one Swift function for each C
function. The page text comes from docs/pages/functions.md.

Run from the repository root: ``python3 -I tools/gen_swift.py`` writes the files;
``python3 -I tools/gen_swift.py --check`` fails when a file differs from the generated text.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    ROOT / "capi/include/ricemath_elliptic.h",
    ROOT / "capi/include/ricemath_elliptic_uncertain.h",
)
SOURCES = ROOT / "swift/Sources/RiceMathEllipticModular"
README = ROOT / "swift/README.md"
FUNCTIONS = ROOT / "docs/pages/functions.md"
LIB_RS = ROOT / "src/lib.rs"
OMIT = ROOT / "swift/not-in-this-package.tsv"
BEGIN = "<!-- swift-functions:begin -->"
END = "<!-- swift-functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
PREFIX = "rm_elliptic_"
IDENT = r"[A-Za-z_][A-Za-z0-9_]*"
LABELS = ("**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**")
SCALARS = {
    "double": "Double",
    "float": "Float",
    "int64_t": "Int64",
    "uint64_t": "UInt64",
    "int32_t": "Int32",
    "uint8_t": "UInt8",
}
# Hand-written in Support.swift or written by a template below.
HAND = {
    "theta_q_max",
    "reduce_max_steps",
    "error_kind",
    "error_kind_name",
    "version",
    "note_text",
    "curve_point_count_work_len",
    "curve_is_prime",
}
WORK = {"curve_point_count", "curve_point_count_bsgs"}
ARRAYS = {"l_coefficients", "l_series", "l_value_at_1"}
PROPAGATE_TYPE = (
    "(UnsafePointer<Double>?, UnsafePointer<Double>?, UnsafePointer<Double>?, "
    "UnsafeMutablePointer<Double>?, UnsafeMutablePointer<Double>?, "
    "UnsafeMutablePointer<Int32>?, UnsafeMutablePointer<Double>?, "
    "UnsafeMutablePointer<rm_elliptic_error_detail>?) -> Int32"
)
# Each entry: Swift name, C name, fields (Swift name, C name, type).
STRUCTS = (
    ("Complex", "rm_elliptic_complex", (("re", "re", "Double"), ("im", "im", "Double"))),
    (
        "ComplexF32",
        "rm_elliptic_complex_f32",
        (("re", "re", "Float"), ("im", "im", "Float")),
    ),
    (
        "SnCnDn",
        "rm_elliptic_sn_cn_dn",
        (("sn", "sn", "Double"), ("cn", "cn", "Double"), ("dn", "dn", "Double")),
    ),
    (
        "SnCnDnF32",
        "rm_elliptic_sn_cn_dn_f32",
        (("sn", "sn", "Float"), ("cn", "cn", "Float"), ("dn", "dn", "Float")),
    ),
    (
        "SnCnDnComplex",
        "rm_elliptic_sn_cn_dn_complex",
        (("sn", "sn", "Complex"), ("cn", "cn", "Complex"), ("dn", "dn", "Complex")),
    ),
    (
        "SnCnDnComplexF32",
        "rm_elliptic_sn_cn_dn_complex_f32",
        (("sn", "sn", "ComplexF32"), ("cn", "cn", "ComplexF32"), ("dn", "dn", "ComplexF32")),
    ),
    (
        "Theta",
        "rm_elliptic_theta",
        tuple((f"theta{i}", f"theta{i}", "Complex") for i in range(1, 5)),
    ),
    (
        "ThetaF32",
        "rm_elliptic_theta_f32",
        tuple((f"theta{i}", f"theta{i}", "ComplexF32") for i in range(1, 5)),
    ),
    (
        "Reduced",
        "rm_elliptic_reduced",
        (
            ("tau", "tau", "Complex"),
            ("a", "a", "Int64"),
            ("b", "b", "Int64"),
            ("c", "c", "Int64"),
            ("d", "d", "Int64"),
            ("etaRoot", "eta_root", "UInt8"),
        ),
    ),
    (
        "ReducedF32",
        "rm_elliptic_reduced_f32",
        (
            ("tau", "tau", "ComplexF32"),
            ("a", "a", "Int64"),
            ("b", "b", "Int64"),
            ("c", "c", "Int64"),
            ("d", "d", "Int64"),
            ("etaRoot", "eta_root", "UInt8"),
        ),
    ),
    ("I128", "rm_elliptic_i128", (("lo", "lo", "UInt64"), ("hi", "hi", "Int64"))),
    (
        "Fraction",
        "rm_elliptic_fraction",
        (("num", "num", "I128"), ("den", "den", "I128")),
    ),
    (
        "Point",
        "rm_elliptic_point",
        (("infinity", "infinity", "Int32"), ("x", "x", "UInt64"), ("y", "y", "UInt64")),
    ),
    (
        "LValue",
        "rm_elliptic_l_value",
        (("value", "value", "Double"), ("tailBound", "tail_bound", "Double")),
    ),
    ("Measured", "rm_measured", (("value", "value", "Double"), ("stdDev", "std_dev", "Double"))),
    (
        "MeasuredF32",
        "rm_measured_f32",
        (("value", "value", "Float"), ("stdDev", "std_dev", "Float")),
    ),
    (
        "MeasuredOut",
        "rm_measured_out",
        (
            ("value", "value", "Double"),
            ("stdDev", "std_dev", "Double"),
            ("note", "note", "Int32"),
        ),
    ),
    (
        "MeasuredOutF32",
        "rm_measured_out_f32",
        (
            ("value", "value", "Float"),
            ("stdDev", "std_dev", "Float"),
            ("note", "note", "Int32"),
        ),
    ),
    (
        "SnCnDnMeasured",
        "rm_elliptic_sn_cn_dn_measured",
        (
            ("sn", "sn", "MeasuredOut"),
            ("cn", "cn", "MeasuredOut"),
            ("dn", "dn", "MeasuredOut"),
        ),
    ),
    (
        "SnCnDnMeasuredF32",
        "rm_elliptic_sn_cn_dn_measured_f32",
        (
            ("sn", "sn", "MeasuredOutF32"),
            ("cn", "cn", "MeasuredOutF32"),
            ("dn", "dn", "MeasuredOutF32"),
        ),
    ),
)
BY_C = {c: (name, fields) for name, c, fields in STRUCTS}
STRUCT_NAMES = {name for name, _c, _f in STRUCTS}


class Param(NamedTuple):
    """One parameter of a C function."""

    name: str
    ctype: str


class Func(NamedTuple):
    """One C function with its header comment."""

    cname: str
    ret: str
    params: tuple[Param, ...]
    doc: str


def camel(name: str) -> str:
    """Return a lower camel case name for a snake case name."""
    head, *rest = name.split("_")
    return head + "".join(w[:1].upper() + w[1:] for w in rest)


def base_name(cname: str) -> str:
    """Return the C name without prefix, precision tag and uncertain tag."""
    return cname.removeprefix(PREFIX).removesuffix("_u").removesuffix("_f32")


def parse_params(text: str) -> tuple[Param, ...]:
    """Split the parameter text of a C declaration."""
    out = []
    for raw in text.split(","):
        item = raw.strip()
        if not item or item == "void":
            continue
        match = re.match(r"(.*?)(\w+)$", item)
        if match is None:
            message = f"cannot read parameter {item!r}"
            raise SystemExit(message)
        out.append(Param(match.group(2), match.group(1).strip()))
    return tuple(out)


def parse_headers() -> list[Func]:
    """Return the functions of the two headers, in order."""
    funcs = []
    for header in HEADERS:
        doc = ""
        for line in header.read_text(encoding="utf-8").splitlines():
            comment = re.match(r"/\* (.*) \*/$", line)
            if comment:
                doc = comment.group(1)
                continue
            decl = re.match(rf"([a-z_0-9 ]+?\**) ?\*?({PREFIX}\w+)\((.*)\);$", line)
            if decl and "typedef" not in line:
                ret = decl.group(1).strip()
                funcs.append(Func(decl.group(2), ret, parse_params(decl.group(3)), doc))
    return funcs


def swift_type(ctype: str) -> str:
    """Return the Swift type of a C value type."""
    if ctype in SCALARS:
        return SCALARS[ctype]
    return BY_C[ctype][0]


def struct_file() -> str:
    """Return the text of the file with the result structs."""
    out = [BANNER, "import CRiceMathEllipticModular\n"]
    for name, cname, fields in STRUCTS:
        out.append(f"/// The C type `{cname}`.")
        out.append(f"public struct {name}: Sendable, Equatable {{")
        out += [f"    public var {sw}: {ty}" for sw, _c, ty in fields]
        args = ", ".join(f"{sw}: {ty}" for sw, _c, ty in fields)
        out.append(f"    public init({args}) {{")
        out += [f"        self.{sw} = {sw}" for sw, _c, _ty in fields]
        out.append("    }")
        out.append(f"    init(_ raw: {cname}) {{")
        for sw, cn, ty in fields:
            value = f"{ty}(raw.{cn})" if ty in STRUCT_NAMES else f"raw.{cn}"
            out.append(f"        self.{sw} = {value}")
        out.append("    }")
        out.append(f"    var cValue: {cname} {{")
        pairs = []
        for sw, cn, ty in fields:
            pairs.append(f"{cn}: {sw}.cValue" if ty in STRUCT_NAMES else f"{cn}: {sw}")
        out.append(f"        {cname}({', '.join(pairs)})")
        out.append("    }")
        out.append("}\n")
    return "\n".join(out)


def is_regular(func: Func) -> bool:
    """Tell whether the generic template covers the function."""
    base = base_name(func.cname)
    if base in HAND or base in WORK or base in ARRAYS or base.endswith("_propagate"):
        return False
    return func.ret == "int32_t" and len(func.params) >= 2


def input_text(param: Param) -> str:
    """Return the Swift parameter text of an input."""
    if param.ctype.startswith("const "):
        return f"{camel(param.name)}: {swift_type(param.ctype.split()[1])}"
    return f"{camel(param.name)}: {swift_type(param.ctype)}"


def call_arg(param: Param) -> str:
    """Return the C call argument for an input."""
    name = camel(param.name)
    if param.ctype.startswith("const "):
        return f"&{name}C"
    if param.ctype in SCALARS:
        return name
    return f"{name}.cValue"


def swift_name(func: Func) -> str:
    """Return the Swift name of a function."""
    return camel(base_name(func.cname))


def regular_function(func: Func) -> list[str]:
    """Return the lines of one wrapper function."""
    inputs = func.params[:-2]
    out_type = func.params[-2].ctype.removesuffix("*").strip()
    result = swift_type(out_type)
    args = ", ".join(input_text(p) for p in inputs)
    lines = [
        f"/// The C function `{func.cname}`.",
        f"public func {swift_name(func)}({args}) throws -> {result} {{",
    ]
    consts = [p for p in inputs if p.ctype.startswith("const ")]
    lines += [f"    var {camel(p.name)}C = {camel(p.name)}.cValue" for p in consts]
    if out_type in SCALARS:
        lines.append(f"    var out: {result} = 0")
    else:
        lines.append(f"    var out = {out_type}()")
    lines.append("    var detail = rm_elliptic_error_detail()")
    call = ", ".join([*(call_arg(p) for p in inputs), "&out", "&detail"])
    lines.append(f"    let code = {func.cname}({call})")
    lines.append("    try checkCode(code, detail)")
    lines.append("    return out" if out_type in SCALARS else f"    return {result}(out)")
    lines.append("}\n")
    return lines


def work_function(func: Func) -> list[str]:
    """Return the lines of a point count wrapper that makes its own work buffer."""
    name = swift_name(func)
    return [
        f"/// The C function `{func.cname}`. The package makes the work buffer.",
        f"public func {name}(a: Int64, b: Int64, p: UInt64) throws -> UInt64 {{",
        "    var work = [UInt64](repeating: 0, count: max(1, curvePointCountWorkLen(p: p)))",
        "    var out: UInt64 = 0",
        "    var detail = rm_elliptic_error_detail()",
        f"    let code = {func.cname}(a, b, p, &work, work.count, &out, &detail)",
        "    try checkCode(code, detail)",
        "    return out",
        "}\n",
    ]


def array_function(func: Func) -> list[str]:
    """Return the lines of a wrapper of a function that takes arrays."""
    base = base_name(func.cname)
    head = [f"/// The C function `{func.cname}`."]
    tail = ["    try checkCode(code, detail)", "    return out", "}\n"]
    detail = ["    var detail = rm_elliptic_error_detail()"]
    if base == "l_coefficients":
        body = [
            "public func lCoefficients(ap: [Int64], bad: [UInt8]) throws -> [Int64] {",
            "    var out = [Int64](repeating: 0, count: ap.count)",
            *detail,
            "    let code = rm_elliptic_l_coefficients(",
            "        ap, bad, ap.count, &out, out.count, &detail)",
        ]
        return head + body + tail
    if base == "l_series":
        body = [
            "public func lSeries(coeffs: [Int64], s: Double) throws -> LValue {",
            "    var out = rm_elliptic_l_value()",
            *detail,
            "    let code = rm_elliptic_l_series(coeffs, coeffs.count, s, &out, &detail)",
        ]
        tail[1] = "    return LValue(out)"
        return head + body + tail
    body = [
        "public func lValueAt1(",
        "    coeffs: [Int64], conductor: UInt64, rootNumber: Int32) throws -> LValue {",
        "    var out = rm_elliptic_l_value()",
        *detail,
        "    let code = rm_elliptic_l_value_at_1(",
        "        coeffs, coeffs.count, conductor, rootNumber, &out, &detail)",
    ]
    tail[1] = "    return LValue(out)"
    return head + body + tail


def propagate_function(func: Func) -> list[str]:
    """Return the lines of a wrapper of a propagate function."""
    base = base_name(func.cname).removesuffix("_propagate")
    outputs = 3 if "sn_cn_dn" in base else 1
    return [
        f"/// The C function `{func.cname}`: arrays in and out.",
        f"public func {camel(base)}Propagate(values: [Double], stdDevs: [Double],",
        "    correlation: [Double]? = nil, wantGradient: Bool = false) throws -> Propagated {",
        f"    try propagateCall(outputs: {outputs}, values: values, stdDevs: stdDevs,",
        "        correlation: correlation, wantGradient: wantGradient,",
        f"        call: {{ {func.cname}($0, $1, $2, $3, $4, $5, $6, $7) }})",
        "}\n",
    ]


def functions_file(funcs: list[Func]) -> str:
    """Return the text of the file with the wrapper functions."""
    out = [BANNER, "import CRiceMathEllipticModular\n"]
    for func in funcs:
        base = base_name(func.cname)
        if base in HAND:
            continue
        if base in WORK:
            out += work_function(func)
        elif base in ARRAYS:
            out += array_function(func)
        elif base.endswith("_propagate"):
            out += propagate_function(func)
        elif is_regular(func):
            out += regular_function(func)
        else:
            message = f"no template for {func.cname}"
            raise SystemExit(message)
    return "\n".join(out)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def function_sections() -> dict[str, list[str]]:
    """Map the normalised name of each ### header of functions.md to its body lines."""
    lines = FUNCTIONS.read_text(encoding="utf-8").splitlines()
    found: dict[str, list[str]] = {}
    for i, line in enumerate(lines):
        if not line.startswith("### "):
            continue
        head = re.split(r"[(\s]", line[4:].replace("`", "").strip())[0]
        body = []
        for later in lines[i + 1 :]:
            if later.startswith("#"):
                break
            body.append(later)
        found[norm(re.split(r"\.|::", head)[-1])] = body
    return found


def part(body: list[str], label: str) -> list[str]:
    """Return the lines of one labelled part of a section, without the label."""
    for i, line in enumerate(body):
        if line.startswith(label):
            out = [line[len(label) :].strip()]
            for later in body[i + 1 :]:
                if not later.strip() or later.startswith("**"):
                    break
                out.append(later.rstrip())
            return [x for x in out if x]
    return []


def table_cells(body: list[str], func: Func) -> tuple[str, str]:
    """Return the inputs and the result of a function for the table."""
    inputs = [
        ln[2:].split("):", 1)[0].split(": ", 1)[0] + ")" if "):" in ln else ln[2:].split(":")[0]
        for ln in part(body, "**Inputs:**")
        if ln.startswith("- ")
    ]
    result = " ".join(part(body, "**Result:**"))
    if not inputs:
        inputs = [f"`{camel(p.name)}`" for p in func.params[:-2]]
    first = result.split(". ")[0].rstrip(".")
    return "; ".join(inputs).replace("|", "/"), first.replace("|", "/")


def root_functions() -> list[str]:
    """Return the lower-case names that src/lib.rs re-exports."""
    text = LIB_RS.read_text(encoding="utf-8")
    names = set()
    for block in re.findall(r"^pub use [^;]*;", text, re.MULTILINE):
        words = re.findall(IDENT, re.sub(IDENT + "::", "", block.split("use", 1)[1]))
        names |= {w for w in words if w[0].islower()}
    return sorted(names)


def unique_functions(funcs: list[Func]) -> dict[str, Func]:
    """Return the first function of each Swift name that the page lists."""
    seen: dict[str, Func] = {}
    for func in funcs:
        seen.setdefault(swift_name(func), func)
    return seen


def section_lines(name: str, body: list[str], func: Func) -> list[str]:
    """Return the page section of one function."""
    words = part(body, LABELS[0]) or [func.doc]
    out = [f"### {name}", ("**In plain words:** " if body else "") + " ".join(words)]
    for label in LABELS[1:]:
        lines = part(body, label)
        if lines:
            out += ["", label + (" " + lines[0] if label != "**Inputs:**" else "")]
            out += lines[1:] if label != "**Inputs:**" else lines
    out.append("")
    return out


def page_block(funcs: list[Func]) -> str:
    """Return the generated part of the page between the two markers."""
    sections = function_sections()
    by_name = unique_functions([f for f in funcs if base_name(f.cname) not in HAND])
    out = [BEGIN, "", "## Functions", ""]
    out += [
        "Each section names the `Double` function. The `Float` function and the function with",
        "`Measured` arguments have the same name and the same line in the table.",
        "A call with arrays has the ending `Propagate`; it takes the array form of the C library.",
        "",
        "| Function | Inputs (with units) | Result (with unit) |",
        "| --- | --- | --- |",
    ]
    for name, func in by_name.items():
        body = sections.get(norm(name), [])
        inputs, result = table_cells(body, func)
        out.append(f"| `{name}` | {inputs} | {result} |")
    out.append("")
    for name, func in by_name.items():
        out += section_lines(name, sections.get(norm(name), []), func)
    keys = {norm(n) for n in by_name}
    left = [r for r in root_functions() if norm(r) not in keys]
    if left:
        out += ["Not in this language: " + ", ".join(left) + ".", ""]
    out.append(END)
    return "\n".join(out)


def page_text(current: str, funcs: list[Func]) -> str:
    """Return the page with the block between the markers replaced."""
    start = current.find(BEGIN)
    stop = current.find(END)
    if start < 0 or stop < 0:
        message = f"{README} has no {BEGIN} and {END} lines"
        raise SystemExit(message)
    return current[:start] + page_block(funcs) + current[stop + len(END) :]


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in argv
    funcs = parse_headers()
    if not funcs:
        message = "no function found in the headers"
        raise SystemExit(message)
    wanted = {
        SOURCES / "Types.swift": struct_file(),
        SOURCES / "Functions.swift": functions_file(funcs),
        README: page_text(README.read_text(encoding="utf-8"), funcs),
    }
    bad = []
    for path, text in wanted.items():
        have = path.read_text(encoding="utf-8") if path.exists() else None
        if have == text:
            continue
        if check:
            bad.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if bad:
        sys.stderr.write("gen_swift: differs from the generated text: " + ", ".join(bad) + "\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
