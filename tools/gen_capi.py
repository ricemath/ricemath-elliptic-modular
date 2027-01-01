"""Generate the C99 interface from the Rust C API, or check it with --check."""

from __future__ import annotations

import re
import subprocess
import sys
from fractions import Fraction
from functools import partial
from pathlib import Path
from typing import cast

ROOT = Path(__file__).resolve().parents[1]
FORMS_RS = ROOT / "capi/src/forms.rs"
FORMS_TSV = ROOT / "docs/number-forms.tsv"
HEADER = ROOT / "capi/include/ricemath_elliptic.h"
STRUCTS = {
    "RmEllipticSnCnDn": "rm_elliptic_sn_cn_dn",
    "RmEllipticComplex": "rm_elliptic_complex",
    "RmEllipticSnCnDnComplex": "rm_elliptic_sn_cn_dn_complex",
    "RmEllipticTheta": "rm_elliptic_theta",
    "RmEllipticReduced": "rm_elliptic_reduced",
    "RmEllipticErrorDetail": "rm_elliptic_error_detail",
    "RmEllipticI128": "rm_elliptic_i128",
    "RmEllipticFraction": "rm_elliptic_fraction",
    "RmRatio": "rm_ratio",
    "RmEllipticPoint": "rm_elliptic_point",
    "RmEllipticLValue": "rm_elliptic_l_value",
}
FIELDS = {
    "T": "{r} {a}", "RmEllipticComplex<T>": "rm_elliptic_complex{s} {a}",
    "i64": "int64_t {a}", "u8": "uint8_t {a}", "i32": "int32_t {a}",
    "u32": "uint32_t {a}", "u64": "uint64_t {a}", "f64": "double {a}",
    "RmEllipticI128": "rm_elliptic_i128 {a}",
    "[c_char; 32]": "char {a}[32]", "[c_char; 128]": "char {a}[128]",
}
KINDS = {
    "real": "{r} {a}", "complex": "rm_elliptic_complex{s} {a}",
    "triple": "rm_elliptic_sn_cn_dn{s} {a}",
    "complex_triple": "rm_elliptic_sn_cn_dn_complex{s} {a}",
    "theta_quad": "rm_elliptic_theta{s} {a}",
    "reduced": "rm_elliptic_reduced{s} {a}", "r": "const rm_elliptic_reduced{s} *{a}",
}
FIXED = {
    "rm_elliptic_theta_q_max": "double rm_elliptic_theta_q_max(void);",
    "rm_elliptic_reduce_max_steps": "size_t rm_elliptic_reduce_max_steps(void);",
    "rm_elliptic_error_kind": "int32_t rm_elliptic_error_kind(int32_t code);",
    "rm_elliptic_error_kind_name": "const char *rm_elliptic_error_kind_name(int32_t code);",
    "rm_elliptic_version": "const char *rm_elliptic_version(void);",
    "rm_elliptic_curve_point_count_work_len":
        "/* Work values that the point count needs for the prime p. */\n"
        "size_t rm_elliptic_curve_point_count_work_len(uint64_t p);",
    "rm_elliptic_curve_is_prime":
        "/* 1 when n is prime, else 0. */\nint32_t rm_elliptic_curve_is_prime(uint64_t n);",
    "rm_elliptic_l_coefficients":
        "/* L-series coefficients a(1) to a(n) from the traces ap; bad[i] is 0 or 1. */\n"
        "int32_t rm_elliptic_l_coefficients(const int64_t *ap, const uint8_t *bad, size_t n, "
        "int64_t *out, size_t out_len, rm_elliptic_error_detail *detail);",
    "rm_elliptic_l_series":
        "/* The sum of a_n n^-s with a bound of the rest. */\n"
        "int32_t rm_elliptic_l_series(const int64_t *coeffs, size_t n, double s, "
        "rm_elliptic_l_value *out, rm_elliptic_error_detail *detail);",
    "rm_elliptic_l_value_at_1":
        "/* The L-series value at 1 from the conductor and the root number. */\n"
        "int32_t rm_elliptic_l_value_at_1(const int64_t *coeffs, size_t n, uint64_t conductor, "
        "int32_t root_number, rm_elliptic_l_value *out, rm_elliptic_error_detail *detail);",
}
P = "int64_t a, int64_t b, uint64_t p"
D = "rm_elliptic_error_detail *detail"
PT = "rm_elliptic_point"
CURVE = {
    "discriminant": ("The discriminant of y^2 = x^3 + a x + b (exact).",
                     "int64_t a, int64_t b", "rm_elliptic_i128"),
    "j_invariant": ("The j-invariant as a double.", "int64_t a, int64_t b", "double"),
    "j_invariant_fraction": ("The j-invariant as a reduced fraction.",
                             "int64_t a, int64_t b", "rm_elliptic_fraction"),
    "is_on_curve": ("1 when the point is on the curve over F_p.",
                    f"{P}, {PT} pt", "int32_t"),
    "neg": ("The negative of a point.", f"{P}, {PT} pt", PT),
    "add": ("The sum of two points.", f"{P}, {PT} p1, {PT} p2", PT),
    "double": ("Twice a point.", f"{P}, {PT} pt", PT),
    "scalar_mul": ("The point k P.", f"{P}, {PT} pt, uint64_t k", PT),
    "point_count": ("The number of points over F_p; work has work_len values.",
                    f"{P}, uint64_t *work, size_t work_len", "uint64_t"),
    "point_count_legendre": ("The number of points over F_p by the Legendre sum.", P, "uint64_t"),
    "point_count_bsgs": ("The number of points over F_p by baby and giant steps.",
                         f"{P}, uint64_t *work, size_t work_len", "uint64_t"),
}
OTHER = {
    "frobenius_trace": (
        "The Frobenius trace p + 1 - count.",
        "uint64_t p, uint64_t count",
        "int64_t",
    ),
    "sato_tate_angle": (
        "The Sato-Tate angle acos(a_p / (2 sqrt p)).",
        "int64_t a_p, uint64_t p",
        "double",
    ),
    "euler_factor": ("The Euler factor at s; good is 0 or 1.",
                     "int64_t a_p, uint64_t p, int32_t good, double s", "double"),
}
COMMENT = """/*
 * Success is code 0. Errors are kind + 256 * (position + 1), or kind alone;
 * positions are zero-based C argument positions. Kinds: invalid_input (1),
 * unsupported (2), no_value (3), no_convergence (4), null_pointer (5),
 * panic (6), unknown_error (7).
 * Core names m, u, z, q and tau identify the C parameters of the same name.
 * A core q computed in a Weierstrass function has no argument position.
 * no_value and no_convergence have no position.
 * Null pointers give null_pointer at their position; the first in parameter
 * order counts. Null checks come first. Only code 0 writes *out,
 * except table calls as documented below.
 * detail is the last argument of each fallible function; null is allowed and
 * never gives null_pointer. On success its struct is all zero.
 * field is the core name; reason is the core reason (UTF-8, null-terminated).
 * set bits: 1 expected, 2 found, 4 index, 8 expected_value, 16 found_value;
 * a numeric field without its bit is zero.
 * Use one detail struct for each call in progress, with no overlap with
 * another argument. Non-null pointers must be valid and aligned for their use.
 * The elliptic parameter is m = k^2.
 * Theta uses q = exp(i pi tau); modular q-series use exp(2 pi i tau).
 * Theta with |q| above rm_elliptic_theta_q_max() gives unsupported at q.
 * There is no stored state; each call is thread safe.
 * Returned texts are static and must not be freed.
 */"""


OPTIONAL_HEADER_EXPORTS = {"rm_elliptic_note_text"}
OPTIONAL_HEADER_STRUCTS = {"RmMeasured", "RmMeasuredOut", "RmEllipticSnCnDnMeasured"}


def parsed(pattern: str, line: str) -> re.Match[str]:
    """Require a complete match, reporting the offending source line."""
    found = re.fullmatch(pattern, line, re.DOTALL)
    if found is None:
        sys.exit(f"cannot parse: {line}")
    return found


def lookup(table: dict[str, str], key: str, line: str) -> str:
    """Resolve a supported type or fail with its source context."""
    if key not in table:
        sys.exit(f"unknown {key}: {line}")
    return table[key]


def structures(source: str) -> list[str]:
    """Emit all repr(C) structs, checking field types and dependency order."""
    result: list[str] = []
    seen: set[str] = set()
    for block in re.finditer(r"#\[repr\(C\)\](.*?)\n}", source, re.DOTALL):
        body = parsed(r"\s*(?:#\[[^\n]+\]\s*)*pub struct (\w+)(<T>)? \{(.*)\n}",
                      block[1] + "\n}")
        name, generic, fields = body.groups()
        if name in OPTIONAL_HEADER_STRUCTS:
            continue  # declared by capi/include/ricemath_elliptic_uncertain.h
        cname = lookup(STRUCTS, name, body[0])
        members = [line.strip() for line in fields.splitlines()
                   if line.strip() and not line.strip().startswith("///")]
        for real, suffix in (("double", ""), ("float", "_f32")) if generic else (("double", ""),):
            declarations: list[str] = []
            for line in members:
                field, kind = parsed(r"pub (\w+): (.+),", line).groups()
                if kind == "RmEllipticComplex<T>" and "RmEllipticComplex" not in seen:
                    sys.exit(f"complex struct must precede: {line}")
                template = lookup(FIELDS, kind, line)
                declarations.append(template.format(r=real, s=suffix, a=field) + ";")
            result.append(f"typedef struct {{ {' '.join(declarations)} }} {cname}{suffix};")
        seen.add(name)
    return result


def exports(source: str) -> list[str]:
    """Parse every column-zero macro invocation and emit both precisions."""
    result: list[str] = []
    for line in source.splitlines():
        if not re.match(r"(direct|reduced_call)!\s*\{", line):
            continue
        shape, doc, name, narrow, args, out = parsed(
            r'(direct|reduced_call)! \{ "([^"\n]*)", (\w+), (\w+), '
            r'\w+(?:::\w+)*, \(([^()]*)\) -> (\w+) }', line).groups()
        if narrow != name + "_f32":
            sys.exit(f"incorrect f32 name: {line}")
        parameters = [parsed(r"(\w+): (\w+)", arg).groups() for arg in args.split(", ")]
        if shape == "reduced_call":
            parameters.insert(0, ("r", "r"))
        parameters.append(("*out", out))
        result.append(f"/* {doc} */")
        for real, suffix in (("double", ""), ("float", "_f32")):
            declarations = [lookup(KINDS, kind, line).format(r=real, s=suffix, a=arg)
                            for arg, kind in parameters]
            declarations.append("rm_elliptic_error_detail *detail")
            result.append(f"int32_t {name}{suffix}({', '.join(declarations)});")
    return result


def fixed_functions(source: str) -> list[str]:
    """Reject unknown standalone exports and missing detail parameters."""
    names: list[str] = []
    for found in re.finditer(r'pub (?:unsafe )?extern "C" fn ([\w$]+)(.*?) ->',
                             source, re.DOTALL):
        name, signature = found.groups()
        if name == "$name":
            if not re.search(r",\s*detail: \*mut RmEllipticErrorDetail,?\s*\)$", signature):
                sys.exit(f"detail must be last: {found[0]}")
        elif name in OPTIONAL_HEADER_EXPORTS:
            continue  # declared by capi/include/ricemath_elliptic_uncertain.h
        else:
            lookup(FIXED, name, found[0])
            names.append(name)
    if set(names) != FIXED.keys() or len(names) != len(FIXED):
        sys.exit(f"fixed exports differ: {names}")
    return [FIXED[name] for name in names]


def curve_functions(source: str) -> list[str]:
    """Emit the curve exports; each name must be exported in the Rust source."""
    result: list[str] = []
    table = {f"rm_elliptic_curve_{k}": v for k, v in CURVE.items()}
    table.update({f"rm_elliptic_{k}": v for k, v in OTHER.items()})
    for name, (doc, params, out) in table.items():
        if f"{name}," not in source and f"fn {name}(" not in source:
            sys.exit(f"missing export: {name}")
        result += [f"/* {doc} */", f"int32_t {name}({params}, {out} *out, {D});"]
    return result


def batch_functions(source: str) -> list[str]:
    """Emit each unary table export from its Rust macro invocation."""
    result = []
    for name in re.findall(r"^batch_call! \{ (\w+),", source, re.MULTILINE):
        result += [
            "/* Table call: writes every element, NaN for scalar errors; returns the first error.",
            " * first_error receives its index or SIZE_MAX on success.",
            " * Length/null errors write no output. Empty input/output may be null.",
            " * Nonempty buffers must be valid, aligned and disjoint.",
            " * first_error is required. detail is optional; neither may overlap another argument.",
            " */",
            (
                f"int32_t {name}(const double *input, size_t len, double *out, size_t out_len, "
                "size_t *first_error, rm_elliptic_error_detail *detail);"
            ),
        ]
    return result


RUST_OUT = {
    "real": "f64", "triple": "RmEllipticSnCnDn<f64>", "complex": "RmEllipticComplex<f64>",
    "complex_triple": "RmEllipticSnCnDnComplex<f64>",
}
C_OUT = {
    "real": "double", "triple": "rm_elliptic_sn_cn_dn", "complex": "rm_elliptic_complex",
    "complex_triple": "rm_elliptic_sn_cn_dn_complex", "l_value": "rm_elliptic_l_value",
    "float": "float",
}
# name, doc, parameters (name, kind), output kind, Rust path of the core call,
# and the text that turns the output into the C output. Forms of functions that
# the macros do not make.
EXTRA_FORMS = [
    ("euler_factor", "The Euler factor of the L-series at s; good is 0 or 1.",
     [("a_p", "i64"), ("p", "u64"), ("good", "flag"), ("s", "real")], "real",
     "curve::euler_factor"),
    ("sato_tate_angle", "The Sato-Tate angle acos(a_p / (2 sqrt p)).",
     [("a_p", "i64"), ("p", "u64")], "real", "curve::sato_tate_angle"),
    ("l_series", "The sum of a_n n^-s over n coefficients, with a bound of the rest.",
     [("coeffs", "list"), ("n", "size"), ("s", "real")], "l_value", "curve::l_series"),
]


def number_forms() -> dict[str, tuple[str, str, str]]:
    """Read the forms of each function from docs/number-forms.tsv."""
    rows = FORMS_TSV.read_text(encoding="utf-8").splitlines()
    head = rows[0].split("\t")
    table: dict[str, tuple[str, str, str]] = {}
    for row in rows[1:]:
        cells = dict(zip(head, row.split("\t"), strict=False))
        table[cells["function"]] = (cells["f32"], cells["ratio"], cells["integer"])
    return table


def form_specs(source: str) -> list[dict[str, object]]:
    """Return the functions of the three new forms, in the order of the macro lines."""
    table = number_forms()
    specs: list[dict[str, object]] = []
    for line in source.splitlines():
        if not re.match(r"direct!\s*\{", line):
            continue
        doc, name, _narrow, path, args, out = parsed(
            r'direct! \{ "([^"\n]*)", (\w+), (\w+), (\w+(?:::\w+)*), '
            r'\(([^()]*)\) -> (\w+) }', line).groups()
        parameters = [parsed(r"(\w+): (\w+)", arg).groups() for arg in args.split(", ")]
        function = name.removeprefix("rm_elliptic_")
        if function not in table or out not in RUST_OUT:
            continue
        if not any(kind == "real" for _, kind in parameters):
            continue
        path = path if "::" in path else f"{path}::{path}"
        specs.append({"name": function, "doc": doc, "params": parameters, "out": out,
                      "path": path})
    for function, doc, parameters, out, path in EXTRA_FORMS:
        specs.append({"name": function, "doc": doc, "params": parameters, "out": out,
                      "path": path})
    for spec in specs:
        spec["forms"] = table[str(spec["name"])]
    return specs


def form_signature(spec: dict[str, object], form: str) -> tuple[str, str, str]:
    """Return the name, the Rust parameters and the C parameters of one form."""
    rust_real = {"ratio": "RmRatio", "i64": "i64", "f32": "f32"}[form]
    c_real = {"ratio": "rm_ratio", "i64": "int64_t", "f32": "float"}[form]
    rust: list[str] = []
    c_text: list[str] = []
    for name, kind in spec["params"]:  # type: ignore[attr-defined]
        rust_type, c_type = {
            "real": (rust_real, c_real),
            "complex": ("RmEllipticComplex<f64>", "rm_elliptic_complex"),
            "i64": ("i64", "int64_t"), "u64": ("u64", "uint64_t"), "flag": ("i32", "int32_t"),
            "list": ("*const i64", "const int64_t *"), "size": ("usize", "size_t"),
        }[kind]
        rust.append(f"{name}: {rust_type}")
        c_text.append(f"{c_type}{'' if c_type.endswith('*') else ' '}{name}")
    return f"rm_elliptic_{spec['name']}_{form}", ", ".join(rust), ", ".join(c_text)


def form_list(spec: dict[str, object]) -> list[str]:
    """Return the forms that this function has in C."""
    f32, ratio, integer = spec["forms"]  # type: ignore[misc]
    forms = []
    if spec["name"] in ("euler_factor", "sato_tate_angle") and f32 != "-":
        forms.append("f32")
    if ratio != "-":
        forms.append("ratio")
    if integer != "-":
        forms.append("i64")
    return forms


def form_out(spec: dict[str, object], form: str) -> tuple[str, str]:
    """Return the Rust and C type of the output."""
    kind = str(spec["out"])
    if kind == "l_value":
        return "RmEllipticLValue", "rm_elliptic_l_value"
    if form == "f32":
        return "f32", "float"
    return RUST_OUT[kind], C_OUT[kind]


def form_exports(source: str) -> list[str]:
    """Return the C declarations of the `_ratio` and `_i64` forms."""
    result: list[str] = []
    for spec in form_specs(source):
        for form in form_list(spec):
            name, _rust, c_text = form_signature(spec, form)
            out_c = form_out(spec, form)[1]
            result.extend((f"/* {form_doc(spec, form)} */",
                           f"int32_t {name}({c_text}, {out_c} *out, {D});"))
    return result


def form_doc(spec: dict[str, object], form: str) -> str:
    """One line of text for a form."""
    base = str(spec["doc"]).replace("`", "").rstrip(".")
    how = {
        "ratio": "each real input is an rm_ratio; a ratio is rounded one time to double and "
                 "a whole ratio above 2^53 is an error",
        "i64": "each real input is an int64_t; a value above 2^53 is an error, not rounded",
        "f32": "single precision",
    }[form]
    return f"{base}, {how}."


def form_arguments(parameters: list[tuple[str, str]], form: str) -> list[str]:
    """Return the Rust call arguments of one form."""
    arguments: list[str] = []
    for arg, kind in parameters:
        if kind == "real":
            arguments.append(f"({arg}.num, {arg}.den)" if form == "ratio" else arg)
        elif kind == "complex":
            arguments.append(f"Complex::from({arg})")
        elif kind == "flag":
            arguments.append(f"{arg} != 0")
        elif kind == "list":
            arguments.append('input(coeffs, n, "coeffs")?')
        elif kind != "size":
            arguments.append(arg)
    return arguments


DETAIL = "detail: *mut RmEllipticErrorDetail"


def form_rust(spec: dict[str, object], form: str) -> str:
    """Return the Rust text of one form."""
    name, rust, _c = form_signature(spec, form)
    out_rust = form_out(spec, form)[0]
    parameters = cast("list[tuple[str, str]]", spec["params"])
    names = [f'"{p}"' for p, _ in parameters] + ['"out"']
    path = str(spec["path"])
    module, _, function = path.rpartition("::")
    module = module.split("::")[0]
    core = f"{module}::{function}" if form == "f32" else f"{module}::{function}_ratio"
    arguments = form_arguments(parameters, form)
    if form == "f32":
        core = f"curve::{function}_f32"
    prelude = "".join(f'        whole({arg}, "{arg}")?;\n'
                      for arg, kind in parameters if form == "ratio" and kind == "real")
    wide = spec["out"] in ("triple", "complex", "complex_triple")
    conversion = "value.into()" if wide else "value"
    if spec["out"] == "l_value":
        conversion = "RmEllipticLValue { value: value.value, tail_bound: value.tail_bound }"
    coeffs_note = " `coeffs` is readable for `n` values." if spec["out"] == "l_value" else ""
    how = {
        "ratio": "each real input is an `rm_ratio`; a ratio is rounded one time to `double`, "
                 "and a whole ratio above 2^53 is an error",
        "i64": "each real input is an `int64_t`; a value above 2^53 is an error, not rounded",
        "f32": "single precision",
    }[form]
    return f"""/// The `_{form}` form of `rm_elliptic_{spec['name']}`: {how}.
/// Writes `out` only on success (code 0).
///
/// # Safety
/// A non-null `out` must be aligned and writable for one output value.{coeffs_note}
/// `detail` is null, or aligned and writable for one struct, with no overlap of another argument.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {name}({rust}, out: *mut {out_rust}, {DETAIL}) -> i32 {{
    finish(guard(&[{", ".join(names)}], || {{
        not_null(out, "out")?;
{prelude}        let value = {core}({", ".join(arguments)})?;
        put(out, {conversion});
        Ok(())
    }}), detail)
}}
"""


def forms_rust(source: str) -> str:
    """Return the generated Rust file of the new forms."""
    body = [form_rust(spec, form) for spec in form_specs(source) for form in form_list(spec)]
    return ("// @generated by tools/gen_capi.py. Do not edit.\n"
            "//! The `_f32`, `_ratio` and `_i64` forms of the C functions.\n\n"
            "use super::{\n    RmEllipticComplex, RmEllipticErrorDetail, RmEllipticLValue,"
            " RmEllipticSnCnDn,\n"
            "    RmEllipticSnCnDnComplex, RmRatio, finish, guard, input, not_null, put,"
            " whole,\n};\n"
            "use ricemath_elliptic_modular::{\n"
            "    Complex, complete, curve, jacobi, jacobi_complex, nome,\n};\n\n"
            + "\n".join(body))


CALLS_RS = ROOT / "capi/tests/number_forms_calls.rs"
ZERO = {
    "real": "0.0", "triple": "RmEllipticSnCnDn { sn: 0.0, cn: 0.0, dn: 0.0 }",
    "complex": "RmEllipticComplex { re: 0.0, im: 0.0 }",
    "complex_triple": "RmEllipticSnCnDnComplex { sn: CZ, cn: CZ, dn: CZ }",
    "l_value": "RmEllipticLValue { value: 0.0, tail_bound: 0.0 }",
}
CZ = "RmEllipticComplex { re: 0.0, im: 0.0 }"


def example_values(example: str) -> list[str]:
    """Return the arguments of the example, split at the commas outside brackets."""
    depth = 0
    cells, cell = [], ""
    for ch in example:
        depth += ch in "(["
        depth -= ch in ")]"
        if ch == "," and depth == 0:
            cells.append(cell.strip())
            cell = ""
        else:
            cell += ch
    cells.append(cell.strip())
    return cells


def call_cases(spec: dict[str, object], example: str) -> dict[str, list[str]]:
    """Return the C arguments of the call of each form, from the example of the list."""
    cells = example_values(example)
    parameters = [(a, k) for a, k in spec["params"] if k != "size"]  # type: ignore[attr-defined]
    cases: dict[str, list[str]] = {"plain": [], "ratio": [], "i64": []}
    for (_name, kind), cell in zip(parameters, cells, strict=False):
        if kind == "real":
            value = cell.split("_f64")[0]
            exact = Fraction(value)
            whole = 0 if abs(exact) < 1 else round(exact)
            cases["plain"].append(f"{float(exact)!r}")
            cases["ratio"].append(
                f"RmRatio {{ num: {exact.numerator}, den: {exact.denominator} }}")
            cases["i64"].append(str(whole))
            cases.setdefault("whole", []).append(f"{whole}.0")
        else:
            if kind == "complex":
                parts = re.fullmatch(r"Complex::new\(([-\d.]+)_f64, ([-\d.]+)\)", cell)
                text = f"RmEllipticComplex {{ re: {parts[1]}, im: {parts[2]} }}"  # type: ignore[index]
            elif kind == "list":
                text = "COEFFS.as_ptr(), COEFFS.len()"
            elif kind == "flag":
                text = "1" if cell == "true" else "0"
            else:
                text = cell
            for key in ("plain", "ratio", "i64", "whole"):
                cases.setdefault(key, []).append(text)
    return cases


def forms_test(source: str) -> str:
    """One generated test for each function: each form with the example of the list."""
    rows = {}
    for line in FORMS_TSV.read_text(encoding="utf-8").splitlines()[1:]:
        cells = line.split("\t")
        rows[cells[1]] = cells[8]
    out = ["// @generated by tools/gen_capi.py. Do not edit.",
           ("//! One call of each `_f32`, `_ratio` and `_i64` form with the example of "
            "docs/number-forms.tsv."),
           "#![cfg(test)]", "", "use core::ptr;", "use ricemath_elliptic_modular_capi::*;", "",
           "const COEFFS: [i64; 4] = [1, -2, -1, 2];",
           f"const CZ: RmEllipticComplex<f64> = {CZ};", "",
           "/// One FFI call; every argument is a local, a constant array or null on purpose.",
           "macro_rules! ffi {", "    ($e:expr) => {{",
           "        // SAFETY: Each call passes aligned locals and the constant array above.",
           "        unsafe { $e }", "    }};", "}", ""]
    for spec in form_specs(source):
        name = str(spec["name"])
        example = rows[name]
        kind = str(spec["out"])
        zero = ZERO[kind]
        cases = call_cases(spec, example)
        forms = form_list(spec)
        parameters = [k for _, k in spec["params"]]  # type: ignore[attr-defined]
        plain = f"rm_elliptic_{name}"
        head = partial(test_head, (name, zero, plain), cases["plain"])

        body: list[str] = []
        if "ratio" in forms:
            body += head("ratio", f"    let mut got = {zero};")
            ratio_call = call(plain + "_ratio", cases["ratio"], "&raw mut got")
            body += [f"    assert_eq!({ratio_call}, 0);", "    assert_eq!(got, want);", "}", ""]
        if "i64" in forms:
            whole_call = call(plain, cases["whole"], "&raw mut a")
            i64_call = call(plain + "_i64", cases["i64"], "&raw mut b")
            body += ["#[test]", f"fn {name}_i64() {{",
                     f"    let (mut a, mut b) = ({zero}, {zero});",
                     f"    let plain_code = {whole_call};",
                     f"    assert_eq!({i64_call}, plain_code);",
                     "    assert_eq!(a, b);", "}", ""]
        real = [i for i, k in enumerate(parameters) if k == "real"]
        if "ratio" in forms and real:
            sized = [k for k in parameters if k != "size"]
            first = next(i for i, k in enumerate(sized) if k == "real")
            zero_den = cases["ratio"].copy()
            zero_den[first] = "RmRatio { num: 1, den: 0 }"
            big = cases["ratio"].copy()
            big[first] = "RmRatio { num: 9_007_199_254_740_993, den: 1 }"
            big_i = cases["i64"].copy()
            big_i[first] = "9_007_199_254_740_993"
            body += ["#[test]", f"fn {name}_edges() {{", f"    let mut got = {zero};",
                     f"    let code = {call(plain + '_ratio', zero_den, '&raw mut got')};",
                     "    assert_eq!(code % 256, RM_ELLIPTIC_INVALID_INPUT);",
                     f"    let code = {call(plain + '_ratio', big, '&raw mut got')};",
                     "    assert_eq!(code % 256, RM_ELLIPTIC_INVALID_INPUT);"]
            if "i64" in forms:
                body += [f"    let code = {call(plain + '_i64', big_i, '&raw mut got')};",
                         "    assert_eq!(code % 256, RM_ELLIPTIC_INVALID_INPUT);"]
            body += ["}", ""]
        if "f32" in forms:
            body += head("f32", "    let mut single = 0.0_f32;")
            f32_call = call(plain + "_f32", cases["plain"].copy(), "&raw mut single")
            body += [f"    assert_eq!({f32_call}, 0);",
                     "    assert!((f64::from(single) - want).abs() <= 1e-5 * want.abs().max(1.0));",
                     "}", ""]
        out += body
    return "\n".join(out)


def call(fn: str, args: list[str], target: str) -> str:
    """One `ffi!` call text."""
    return f"ffi!({fn}({', '.join([*args, target, 'ptr::null_mut()'])}))"


def test_head(names: tuple[str, str, str], plain_args: list[str],
              suffix: str, extra: str) -> list[str]:
    """Return the first lines of a test that first calls the plain function."""
    name, zero, plain = names
    return ["#[test]", f"fn {name}_{suffix}() {{", f"    let mut want = {zero};",
            f"    assert_eq!({call(plain, plain_args, '&raw mut want')}, 0);", extra]


def formatted(text: str) -> str:
    """Return the text as rustfmt writes it, with the settings of the repository."""
    done = subprocess.run(
        ["/usr/bin/env", "rustfmt", "--edition", "2024", "--emit", "stdout"],
        input=text, capture_output=True, text=True, cwd=ROOT, check=False)
    if done.returncode != 0:
        sys.exit(f"rustfmt failed: {done.stderr}")
    return done.stdout


def generate(source: str) -> str:
    """Build the header deterministically from the production Rust source."""
    constants: list[str] = []
    for line in source.splitlines():
        if line.startswith("pub const RM_"):
            name, kind, value = parsed(r"pub const (RM_\w+): (i32|u32) = (\d+);", line).groups()
            constants.append(f"#define {name} {value}{'u' if kind == 'u32' else ''}")
    return "\n".join([
        "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        "#ifndef RICEMATH_ELLIPTIC_H", "#define RICEMATH_ELLIPTIC_H",
        "#include <stddef.h>", "#include <stdint.h>", COMMENT,
        "#ifdef __cplusplus", 'extern "C" {', "#endif",
        *constants, *structures(source), *exports(source), *curve_functions(source),
        *form_exports(source), *fixed_functions(source), *batch_functions(source),
        "#ifdef __cplusplus", "}", "#endif", "#endif", "",
    ])


def main() -> None:
    """Write the header, or exit one without writing when it is stale."""
    if sys.argv[1:] not in ([], ["--check"]):
        sys.exit("usage: python3 -I tools/gen_capi.py [--check]")
    source = (ROOT / "capi/src/lib.rs").read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    header = generate(source)
    forms = formatted(forms_rust(source))
    calls = formatted(forms_test(source))
    if sys.argv[1:]:
        if not CALLS_RS.exists() or CALLS_RS.read_text(encoding="utf-8") != calls:
            sys.exit("stale: capi/tests/number_forms_calls.rs")
        if not FORMS_RS.exists() or FORMS_RS.read_text(encoding="utf-8") != forms:
            sys.exit("stale: capi/src/forms.rs")
        if not HEADER.exists() or HEADER.read_text(encoding="utf-8") != header:
            sys.exit("stale: capi/include/ricemath_elliptic.h")
    else:
        FORMS_RS.write_text(forms, encoding="utf-8")
        CALLS_RS.write_text(calls, encoding="utf-8")
        HEADER.parent.mkdir(parents=True, exist_ok=True)
        HEADER.write_text(header, encoding="utf-8")


if __name__ == "__main__":
    main()
