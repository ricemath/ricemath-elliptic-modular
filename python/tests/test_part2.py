"""Replay the remaining Python functions against native Rust core hex bits."""

import ctypes as ct
import struct

import pytest
import ricemath_elliptic_modular as em
from ricemath_elliptic_modular import _native
from test_part1 import NAMES, RESULTS

_NAME_ROWS = """
jacobi_sn_cn_dn_complex jacobi_sn_complex jacobi_cn_complex jacobi_dn_complex
reduce_tau dedekind_eta eisenstein_e2 nome parameter_from_nome
theta1 theta2 theta3 theta4 theta1_prime theta2_prime theta3_prime theta4_prime theta_tau
eisenstein_e4 eisenstein_e6 modular_discriminant klein_j weierstrass_g2 weierstrass_g3
weierstrass_p weierstrass_p_prime weierstrass_zeta weierstrass_sigma
"""
NAMES_PART2 = _NAME_ROWS.split()


def flatten(value: object) -> tuple:
    """Flatten public records and complex values in Rust output order."""
    if isinstance(value, (em.SnCnDn, em.SnCnDnComplex)):
        return flatten((value.sn, value.cn, value.dn))
    if isinstance(value, em.Theta):
        return flatten((value.theta1, value.theta2, value.theta3, value.theta4))
    if isinstance(value, em.Reduced):
        return flatten((value.tau, value.a, value.b, value.c, value.d, value.eta_root))
    if isinstance(value, tuple):
        return tuple(n for item in value for n in flatten(item))
    if isinstance(value, complex):
        return value.real, value.imag
    return (value,)


def arguments(name: str, values: list[float]) -> list:
    """Reassemble complex arguments from the Rust emitter's scalar columns."""
    if name in {"nome", "parameter_from_nome"}:
        return values
    z = complex(*values[:2])
    if name.startswith("jacobi_"):
        return [z, values[2]]
    return [z, complex(*values[2:])] if len(values) == 4 else [z]


def decode(text: str) -> float:
    """Decode a hex f64 emitted by Rust, including widened f32 results."""
    return struct.unpack("<d", bytes.fromhex(text)[::-1])[0]


@pytest.mark.parametrize("name", NAMES_PART2)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits(name: str, suffix: str) -> None:
    """Given Rust hex results, when Python calls each function, then two inputs match bits."""
    count = 0
    for line in RESULTS:
        row = line.split("\t")
        if row[0] != "R" or NAMES[int(row[2])] != name:
            continue
        if row[1] != ("f32" if suffix else "f64") or row[6] != "0":
            continue
        args = arguments(name, [decode(v) for v in row[4].split(",")])
        result = getattr(em, name + suffix)(*args)
        expected = [decode(v) for v in row[5].split(",")]
        # Hex bits come from one Rust core run; f32 values are packed at their native width.
        fmt = "<f" if suffix else "<d"
        assert [struct.pack(fmt, v) for v in flatten(result)] == [
            struct.pack(fmt, v) for v in expected
        ]
        count += 1
        if count == 2:
            break
    assert count == 2


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("jacobi_sn_complex", (0.2j, 2.0)),
        ("reduce_tau", (-1j,)),
        ("dedekind_eta", (-1j,)),
        ("nome", (2.0,)),
        ("theta1", (0.2j, 1j)),
        ("weierstrass_p", (0.2j, -1j)),
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_detail(name: str, args: tuple, suffix: str) -> None:
    """Given bad input in each module, when called, then C status and detail survive."""
    types = _native.TYPES[suffix]
    converted = [types["complex"](v.real, v.imag) if isinstance(v, complex) else v for v in args]
    kind = "real" if name == "nome" else "reduced" if name == "reduce_tau" else "complex"
    out, detail = types[kind](), _native.ErrorDetail()
    code = getattr(_native.LIB, "rm_elliptic_" + name + suffix)(
        *converted, ct.byref(out), ct.byref(detail)
    )
    with pytest.raises(em.InvalidInputError) as caught:
        getattr(em, name + suffix)(*args)
    error = caught.value
    assert error.status == code
    assert error.position == (code >> 8) - 1
    assert error.name == detail.field.decode()
    assert error.reason == detail.reason.decode()
    assert error.kind == em.Kind.INVALID_INPUT
    assert error.kind_name == "invalid_input"


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_boundaries(suffix: str) -> None:
    """Given boundary inputs, when called by keyword, then exact identities and errors hold."""
    assert getattr(em, "jacobi_sn_complex" + suffix)(m=0, z=0) == 0j
    assert getattr(em, "nome" + suffix)(m=0) == 0
    assert getattr(em, "parameter_from_nome" + suffix)(q=1) == 1
    assert getattr(em, "theta3" + suffix)(q=0, z=0) == 1 + 0j
    with pytest.raises(em.UnsupportedError) as caught:
        getattr(em, "theta1" + suffix)(z=0, q=0.7)
    assert (caught.value.status, caught.value.name, caught.value.position) == (514, "q", 1)
