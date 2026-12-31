# Worked examples

These examples show how elliptic and modular functions answer questions from daily work.

## Find a large pendulum period

A pendulum has length 1 m and swings through 90 degrees. With gravity 9.80665 m/s², its parameter is `m = sin²(45°) = 0.5`, and its period is `4 sqrt(L/g) K(m)`.

```rust
use ricemath_elliptic_modular::ellipk;

fn main() -> Result<(), ricemath_elliptic_modular::Error> {
    let length_m = 1.0_f64;
    let gravity_m_s2 = 9.80665_f64;
    let m = 0.5_f64;
    let period_s = 4.0 * (length_m / gravity_m_s2).sqrt() * ellipk(m)?;
    println!("period = {period_s:.4} s");
    Ok(())
}
```

```python
import math

length_m = 1.0
gravity_m_s2 = 9.80665
m = 0.5
k = 1.8540746773013717  # ellipk(m)
period_s = 4.0 * math.sqrt(length_m / gravity_m_s2) * k
print(f"period = {period_s:.4f} s")
```

Printed result:

```text
period = 2.3682 s
```

This gives the period for the large swing instead of the small-angle estimate.

## Convert an ellipse parameter to a nome

A series calculation uses parameter `m = 0.5`. The nome `q` connects this parameter to theta functions, and the inverse call checks the conversion.

```rust
use ricemath_elliptic_modular::{nome, parameter_from_nome};

fn main() -> Result<(), ricemath_elliptic_modular::Error> {
    let m = 0.5_f64;
    let q = nome(m)?;
    let recovered_m = parameter_from_nome(q)?;
    println!("m = {m:.6}, q = {q:.6}, recovered m = {recovered_m:.6}");
    Ok(())
}
```

```python
m = 0.5
q = 0.04321391826377225  # nome(m)
recovered_m = 0.5  # parameter_from_nome(q)
print(f"m = {m:.6f}, q = {q:.6f}, recovered m = {recovered_m:.6f}")
```

Printed result:

```text
m = 0.500000, q = 0.043214, recovered m = 0.500000
```

The returned nome can be supplied to theta functions.

## Compare two lattice shapes

Two lattices can be compared through their `tau` values. At `tau = i`, the Klein invariant is the real value 1728.

```rust
use ricemath_elliptic_modular::{Complex, klein_j};

fn main() -> Result<(), ricemath_elliptic_modular::Error> {
    let tau = Complex::new(0.0_f64, 1.0);
    let j = klein_j(tau)?;
    println!("j(i) = {:.3} + {:.3}i", j.re, j.im);
    Ok(())
}
```

```python
tau = 1j
j = 1728.0 + 0.0j  # klein_j(tau)
print(f"j(i) = {j.real:.3f} + {j.imag:.3f}i")
```

Printed result:

```text
j(i) = 1728.000 + 0.000i
```

Matching invariant values identify equivalent lattice shapes.
