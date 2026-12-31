"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

The Kotlin package is a thin layer over the Java classes. This tool reads the public static
methods of the Java class ``Elliptic`` and writes one Kotlin function for each of them.

Run from the repository root: ``python3 -I tools/gen_kotlin.py`` writes the files;
``python3 -I tools/gen_kotlin.py --check`` fails when a file differs from the generated text.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/ellipticmodular/Elliptic.java"
KOTLIN_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/ellipticmodular/kotlin"
README = ROOT / "kotlin/README.md"
FUNCTIONS = ROOT / "docs/pages/functions.md"
LIB_RS = ROOT / "src/lib.rs"
PACKAGE = "com.ricemath.ellipticmodular"
BEGIN = "<!-- kotlin-functions:begin -->"
END = "<!-- kotlin-functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PRIMITIVES = {
    "double": "Double",
    "float": "Float",
    "long": "Long",
    "int": "Int",
    "boolean": "Boolean",
    "String": "String",
    "double[]": "DoubleArray",
    "long[]": "LongArray",
    "boolean[]": "BooleanArray",
    "void": "Unit",
    "java.math.BigInteger": "BigInteger",
}
DEFAULTS = {("propagate", "corr"): "null"}
NULLABLE = {("propagate", "corr")}
IDENT = r"[A-Za-z_][A-Za-z0-9_]*"
LABELS = ("**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**")


class Param(NamedTuple):
    """One parameter of a Java method."""

    name: str
    java: str


class Method(NamedTuple):
    """One public static Java method with its documentation."""

    name: str
    ret: str
    params: tuple[Param, ...]
    doc: str
    tags: tuple[tuple[str, str], ...]


def kotlin_type(java: str) -> str:
    """Return the Kotlin type of a Java type name."""
    if java in PRIMITIVES:
        return PRIMITIVES[java]
    if java.endswith("[]"):
        return "Array<" + kotlin_type(java[:-2]) + ">"
    return java


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def clean_doc(text: str) -> str:
    """Turn Javadoc markup into KDoc markup."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link (?:[\w.]*#)?([\w.]+)[^}]*\}", r"[\1]", text)
    text = re.sub(r"</?p>", "", text)
    return re.sub(r"\s+", " ", text).strip()


def parse_doc(block: str) -> tuple[str, tuple[tuple[str, str], ...]]:
    """Split a Javadoc block into its text and its tags."""
    lines = [re.sub(r"^\s*\*? ?", "", ln) for ln in block.strip().splitlines()]
    parts = re.split(r"(?m)^@", "\n".join(lines))
    tags = []
    for part in parts[1:]:
        key, _, rest = part.partition(" ")
        tags.append((key, clean_doc(rest)))
    return clean_doc(parts[0]), tuple(tags)


def parse_java(text: str) -> list[Method]:
    """Return the public static methods of the Java class in file order."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*)\*/\s*public static ([\w.\[\]]+) (\w+)\(([^)]*)\)\s*\{", re.DOTALL
    )
    methods = []
    for match in pattern.finditer(text):
        doc, tags = parse_doc(match.group(1))
        params = tuple(
            Param(p.strip().rsplit(" ", 1)[1], p.strip().rsplit(" ", 1)[0])
            for p in match.group(4).split(",")
            if p.strip()
        )
        methods.append(Method(match.group(3), match.group(2), params, doc, tags))
    return methods


def kdoc(method: Method, indent: str) -> list[str]:
    """Return the KDoc lines of a method."""
    lines = [indent + "/**", indent + " * " + method.doc]
    if method.tags:
        lines.append(indent + " *")
    lines += [indent + f" * @{key} {value}" for key, value in method.tags]
    lines.append(indent + " */")
    return lines


def signature(method: Method) -> str:
    """Return the parameter list of the Kotlin function."""
    out = []
    for param in method.params:
        key = (method.name, param.name)
        typ = kotlin_type(param.java) + ("?" if key in NULLABLE else "")
        default = f" = {DEFAULTS[key]}" if key in DEFAULTS else ""
        out.append(f"{param.name}: {typ}{default}")
    return ", ".join(out)


def imports(methods: list[Method]) -> list[str]:
    """Return the import lines for the Java types that the wrappers use."""
    names = set()
    for method in methods:
        for java in (method.ret, *(p.java for p in method.params)):
            base = java.removesuffix("[]")
            if base not in PRIMITIVES and base != "void":
                names.add(base)
    lines = [f"import {PACKAGE}.{n}" for n in sorted(names)]
    if any("BigInteger" in m.ret for m in methods):
        lines.append("import java.math.BigInteger")
    return lines


def wrapper_file(methods: list[Method]) -> str:
    """Return the text of Elliptic.kt."""
    out = [BANNER, f"package {PACKAGE}.kotlin", ""]
    out += imports(methods)
    out += [f"import {PACKAGE}.Elliptic as JavaElliptic", ""]
    out += [
        "/**",
        " * Elliptic, theta and modular functions. Each function calls the Java class of the",
        " * same name, which calls the C library. A call that the library rejects throws",
        " * [EllipticException]. The functions keep no state and are safe to call from many",
        " * threads.",
        " */",
        "public object Elliptic {",
    ]
    for method in methods:
        ret = kotlin_type(method.ret)
        args = ", ".join(p.name for p in method.params)
        out += kdoc(method, "    ")
        out.extend((
            (
                f"    public fun {method.name}({signature(method)}): {ret} ="
                f" JavaElliptic.{method.name}({args})"
            ),
            "",
        ))
    out[-1] = "}"
    return "\n".join(out) + "\n"


def helper_file() -> str:
    """Return the text of Builders.kt."""
    return (
        BANNER
        + f"""
package {PACKAGE}.kotlin

import {PACKAGE}.Complex
import {PACKAGE}.ComplexF32
import {PACKAGE}.Measured

/**
 * Makes a complex number in double precision.
 *
 * @param re the real part
 * @param im the imaginary part, 0 by default
 * @return the complex number
 */
public fun complex(re: Double, im: Double = 0.0): Complex = Complex(re, im)

/**
 * Makes a complex number in single precision.
 *
 * @param re the real part
 * @param im the imaginary part, 0 by default
 * @return the complex number
 */
public fun complexF32(re: Float, im: Float = 0.0f): ComplexF32 = ComplexF32(re, im)

/**
 * Makes a measured number: a value and its standard deviation.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation, 0 by default (an exact input)
 * @return the measured number
 * @throws com.ricemath.ellipticmodular.EllipticException when the standard deviation is not valid
 */
public fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
"""
    )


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


def table_cells(body: list[str], method: Method) -> tuple[str, str]:
    """Return the inputs and the result of a function for the table."""
    inputs = [
        ln[2:].split("):", 1)[0].split(": ", 1)[0] + ")" if "):" in ln else ln[2:].split(":")[0]
        for ln in part(body, "**Inputs:**")
        if ln.startswith("- ")
    ]
    result = " ".join(part(body, "**Result:**"))
    if not inputs:
        inputs = [f"`{p.name}`" for p in method.params]
    if not result:
        result = next((v for k, v in method.tags if k == "return"), "")
    first = result.split(". ")[0].rstrip(".")
    return "; ".join(inputs).replace("|", "/"), first.replace("|", "/")


def root_functions() -> list[str]:
    """Return the lower-case names that src/lib.rs re-exports."""
    text = LIB_RS.read_text(encoding="utf-8")
    names = set()
    for block in re.findall(r"^pub use [^;]*;", text, re.MULTILINE):
        words = re.findall(IDENT, re.sub(IDENT + "::", "", block.split("use", 1)[1]))
        names |= {w for w in words if w[0].islower()}
    # Generated number forms inherit their plain function's documentation and language coverage.
    for path in ROOT.glob("src/**/generated/*.rs"):
        names -= set(re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE))
    return sorted(names)


def page_block(methods: list[Method]) -> str:
    """Return the generated part of the page between the two markers."""
    sections = function_sections()
    by_name: dict[str, Method] = {}
    for method in methods:
        by_name.setdefault(method.name, method)
    out = [BEGIN, "", "## Functions", ""]
    out += [
        "Each section names the `Double` function. The `Float` function and the function with",
        "`Measured` arguments have the same name and the same line in the table.",
        "A plain call returns the result type of the Java package, for example `Complex`.",
        "",
        "| Function | Inputs (with units) | Result (with unit) |",
        "| --- | --- | --- |",
    ]
    for name, method in by_name.items():
        body = sections.get(norm(name), [])
        inputs, result = table_cells(body, method)
        args = ", ".join(p.name for p in method.params)
        out.append(f"| `{name}({args})` | {inputs} | {result} |")
    out.append("")
    for name, method in by_name.items():
        body = sections.get(norm(name), [])
        out.append(f"### {name}")
        words = part(body, LABELS[0]) or [method.doc]
        out.append(("**In plain words:** " if body else "") + " ".join(words))
        for label in LABELS[1:]:
            lines = part(body, label)
            if lines:
                out += ["", label + (" " + lines[0] if label != "**Inputs:**" else "")]
                out += lines[1:] if label != "**Inputs:**" else lines
        out.append("")
    keys = {norm(n) for n in by_name}
    left = [r for r in root_functions() if norm(r) not in keys and "new" + norm(r) not in keys]
    if left:
        out += ["Not in this language: " + ", ".join(left) + ".", ""]
    out.append(END)
    return "\n".join(out)


def page_text(current: str, methods: list[Method]) -> str:
    """Return the page with the block between the markers replaced."""
    start = current.find(BEGIN)
    stop = current.find(END)
    if start < 0 or stop < 0:
        message = f"{README} has no {BEGIN} and {END} lines"
        raise SystemExit(message)
    return current[:start] + page_block(methods) + current[stop + len(END) :]


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in argv
    methods = parse_java(JAVA.read_text(encoding="utf-8"))
    if len(methods) < 100:
        message = f"the Java parse found only {len(methods)} methods"
        raise SystemExit(message)
    wanted = {
        KOTLIN_DIR / "Elliptic.kt": wrapper_file(methods),
        KOTLIN_DIR / "Builders.kt": helper_file(),
        README: page_text(README.read_text(encoding="utf-8"), methods),
    }
    bad = 0
    for path, text in wanted.items():
        have = path.read_text(encoding="utf-8") if path.exists() else None
        if have == text:
            continue
        if check:
            sys.stderr.write(f"{path.relative_to(ROOT)} differs from the generated text\n")
            bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
