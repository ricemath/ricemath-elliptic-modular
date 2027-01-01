"""Generate the C99 interface from the Rust C API, or check it with --check."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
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
    "RmEllipticPoint": "rm_elliptic_point",
    "RmEllipticLValue": "rm_elliptic_l_value",
}
FIELDS = {
    "T": "{r} {a}",
    "RmEllipticComplex<T>": "rm_elliptic_complex{s} {a}",
    "i64": "int64_t {a}",
    "u8": "uint8_t {a}",
    "i32": "int32_t {a}",
    "u32": "uint32_t {a}",
    "u64": "uint64_t {a}",
    "f64": "double {a}",
    "RmEllipticI128": "rm_elliptic_i128 {a}",
    "[c_char; 32]": "char {a}[32]",
    "[c_char; 128]": "char {a}[128]",
}
KINDS = {
    "real": "{r} {a}",
    "complex": "rm_elliptic_complex{s} {a}",
    "triple": "rm_elliptic_sn_cn_dn{s} {a}",
    "complex_triple": "rm_elliptic_sn_cn_dn_complex{s} {a}",
    "theta_quad": "rm_elliptic_theta{s} {a}",
    "reduced": "rm_elliptic_reduced{s} {a}",
    "r": "const rm_elliptic_reduced{s} *{a}",
}
FIXED = {
    "rm_elliptic_theta_q_max": "double rm_elliptic_theta_q_max(void);",
    "rm_elliptic_reduce_max_steps": "size_t rm_elliptic_reduce_max_steps(void);",
    "rm_elliptic_error_kind": "int32_t rm_elliptic_error_kind(int32_t code);",
    "rm_elliptic_error_kind_name": "const char *rm_elliptic_error_kind_name(int32_t code);",
    "rm_elliptic_version": "const char *rm_elliptic_version(void);",
    "rm_elliptic_curve_point_count_work_len": "/* Work values that the point count needs for the prime p. */\n"
    "size_t rm_elliptic_curve_point_count_work_len(uint64_t p);",
    "rm_elliptic_curve_is_prime": "/* 1 when n is prime, else 0. */\nint32_t rm_elliptic_curve_is_prime(uint64_t n);",
    "rm_elliptic_l_coefficients": "/* L-series coefficients a(1) to a(n) from the traces ap; bad[i] is 0 or 1. */\n"
    "int32_t rm_elliptic_l_coefficients(const int64_t *ap, const uint8_t *bad, size_t n, "
    "int64_t *out, size_t out_len, rm_elliptic_error_detail *detail);",
    "rm_elliptic_l_series": "/* The sum of a_n n^-s with a bound of the rest. */\n"
    "int32_t rm_elliptic_l_series(const int64_t *coeffs, size_t n, double s, "
    "rm_elliptic_l_value *out, rm_elliptic_error_detail *detail);",
    "rm_elliptic_l_value_at_1": "/* The L-series value at 1 from the conductor and the root number. */\n"
    "int32_t rm_elliptic_l_value_at_1(const int64_t *coeffs, size_t n, uint64_t conductor, "
    "int32_t root_number, rm_elliptic_l_value *out, rm_elliptic_error_detail *detail);",
}
P = "int64_t a, int64_t b, uint64_t p"
D = "rm_elliptic_error_detail *detail"
PT = "rm_elliptic_point"
CURVE = {
    "discriminant": (
        "The discriminant of y^2 = x^3 + a x + b (exact).",
        "int64_t a, int64_t b",
        "rm_elliptic_i128",
    ),
    "j_invariant": ("The j-invariant as a double.", "int64_t a, int64_t b", "double"),
    "j_invariant_fraction": (
        "The j-invariant as a reduced fraction.",
        "int64_t a, int64_t b",
        "rm_elliptic_fraction",
    ),
    "is_on_curve": ("1 when the point is on the curve over F_p.", f"{P}, {PT} pt", "int32_t"),
    "neg": ("The negative of a point.", f"{P}, {PT} pt", PT),
    "add": ("The sum of two points.", f"{P}, {PT} p1, {PT} p2", PT),
    "double": ("Twice a point.", f"{P}, {PT} pt", PT),
    "scalar_mul": ("The point k P.", f"{P}, {PT} pt, uint64_t k", PT),
    "point_count": (
        "The number of points over F_p; work has work_len values.",
        f"{P}, uint64_t *work, size_t work_len",
        "uint64_t",
    ),
    "point_count_legendre": ("The number of points over F_p by the Legendre sum.", P, "uint64_t"),
    "point_count_bsgs": (
        "The number of points over F_p by baby and giant steps.",
        f"{P}, uint64_t *work, size_t work_len",
        "uint64_t",
    ),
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
    "euler_factor": (
        "The Euler factor at s; good is 0 or 1.",
        "int64_t a_p, uint64_t p, int32_t good, double s",
        "double",
    ),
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
        body = parsed(r"\s*(?:#\[[^\n]+\]\s*)*pub struct (\w+)(<T>)? \{(.*)\n}", block[1] + "\n}")
        name, generic, fields = body.groups()
        if name in OPTIONAL_HEADER_STRUCTS:
            continue  # declared by capi/include/ricemath_elliptic_uncertain.h
        cname = lookup(STRUCTS, name, body[0])
        members = [
            line.strip()
            for line in fields.splitlines()
            if line.strip() and not line.strip().startswith("///")
        ]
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
            r"\w+(?:::\w+)*, \(([^()]*)\) -> (\w+) }",
            line,
        ).groups()
        if narrow != name + "_f32":
            sys.exit(f"incorrect f32 name: {line}")
        parameters = [parsed(r"(\w+): (\w+)", arg).groups() for arg in args.split(", ")]
        if shape == "reduced_call":
            parameters.insert(0, ("r", "r"))
        parameters.append(("*out", out))
        result.append(f"/* {doc} */")
        for real, suffix in (("double", ""), ("float", "_f32")):
            declarations = [
                lookup(KINDS, kind, line).format(r=real, s=suffix, a=arg)
                for arg, kind in parameters
            ]
            declarations.append("rm_elliptic_error_detail *detail")
            result.append(f"int32_t {name}{suffix}({', '.join(declarations)});")
    return result


def fixed_functions(source: str) -> list[str]:
    """Reject unknown standalone exports and missing detail parameters."""
    names: list[str] = []
    for found in re.finditer(r'pub (?:unsafe )?extern "C" fn ([\w$]+)(.*?) ->', source, re.DOTALL):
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


def generate(source: str) -> str:
    """Build the header deterministically from the production Rust source."""
    constants: list[str] = []
    for line in source.splitlines():
        if line.startswith("pub const RM_"):
            name, kind, value = parsed(r"pub const (RM_\w+): (i32|u32) = (\d+);", line).groups()
            constants.append(f"#define {name} {value}{'u' if kind == 'u32' else ''}")
    return "\n".join(
        [
            "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
            "#ifndef RICEMATH_ELLIPTIC_H",
            "#define RICEMATH_ELLIPTIC_H",
            "#include <stddef.h>",
            "#include <stdint.h>",
            COMMENT,
            "#ifdef __cplusplus",
            'extern "C" {',
            "#endif",
            *constants,
            *structures(source),
            *exports(source),
            *curve_functions(source),
            *fixed_functions(source),
            *batch_functions(source),
            "#ifdef __cplusplus",
            "}",
            "#endif",
            "#endif",
            "",
        ]
    )


def main() -> None:
    """Write the header, or exit one without writing when it is stale."""
    if sys.argv[1:] not in ([], ["--check"]):
        sys.exit("usage: python3 -I tools/gen_capi.py [--check]")
    source = (ROOT / "capi/src/lib.rs").read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    header = generate(source)
    if sys.argv[1:]:
        if not HEADER.exists() or HEADER.read_text(encoding="utf-8") != header:
            sys.exit("stale: capi/include/ricemath_elliptic.h")
    else:
        HEADER.parent.mkdir(parents=True, exist_ok=True)
        HEADER.write_text(header, encoding="utf-8")


if __name__ == "__main__":
    main()
