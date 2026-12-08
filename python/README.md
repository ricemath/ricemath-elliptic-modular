# pyrmathellipticmodular

Python package for elliptic integrals, Jacobi elliptic functions, theta functions and modular
forms. It calls the C library of the Rust crate `ricemath-elliptic-modular` through `ctypes`;
the platform wheel holds that library in `pyrmathellipticmodular/_lib/`.

```sh
pip install pyrmathellipticmodular
```

```python
import pyrmathellipticmodular as em

print(em.ellipk(0.5))
```

See `docs/python.md` in the repository for the full interface. Licence: MIT OR Apache-2.0.
