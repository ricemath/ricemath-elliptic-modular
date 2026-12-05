"""Print the C example's results through the public Python API."""

import sys

import ricemath_elliptic_modular as em


def main() -> None:
    """Compute both precisions, complex and record results, and typed errors."""
    for name in ("ellipk", "ellipe", "nome"):
        sys.stdout.write(f"{name}: {getattr(em, name)(0.5):.17g}\n")
    jacobi = em.jacobi_sn_cn_dn(0.3, 0.5)
    sys.stdout.write(f"jacobi_sn_cn_dn: {jacobi.sn:.17g} {jacobi.cn:.17g} {jacobi.dn:.17g}\n")
    z = complex(0.1, 0.1)
    for name, value in (("theta3", em.theta3(z, 0.1)), ("klein_j", em.klein_j(1j))):
        sys.stdout.write(f"{name}: {value.real:.17g} {value.imag:.17g}\n")
    reduced = em.reduce_tau(complex(0.3, 0.05))
    sys.stdout.write(
        f"reduce_tau: {reduced.tau.real:.17g} {reduced.tau.imag:.17g} "
        f"{reduced.a} {reduced.b} {reduced.c} {reduced.d} {reduced.eta_root}\n"
    )
    sys.stdout.write(f"ellipk_f32: {em.ellipk_f32(0.5):.9g}\n")
    try:
        em.theta3(z, 0.7)
    except em.UnsupportedError as error:
        sys.stdout.write(
            f"theta3 error: code={error.status} kind={int(error.kind)} name={error.kind_name} "
            f"position={error.position} field={error.name} reason={error.reason}\n"
        )
    try:
        em.ellipk(1)
    except em.NoValueError as error:
        sys.stdout.write(
            f"ellipk error: code={error.status} kind={int(error.kind)} name={error.kind_name}\n"
        )


if __name__ == "__main__":
    main()
