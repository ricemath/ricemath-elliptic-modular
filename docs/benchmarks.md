# Benchmarks

Time per call of the plain scalar functions, measured at the head that added `benches/plain_calls.rs`.
These numbers are the base for the uncertainty work: a caller who passes no uncertainty must see no
slower call.

## Method

- Command: `cargo bench --offline --bench plain_calls` (release profile, `f64`, no dependency).
- Each function is called 200 000 times per round with arguments spread over 0.05 to 0.95
  (`jacobi_sn_cn_dn` uses `u = 0.7`). The result goes through `black_box`.
- The table gives the median of 7 rounds, in nanoseconds per call. One thread, nothing else heavy running.
- Compiler: Rust 1.100.0. CPU: one x86-64 server core at 2.8 GHz. Values vary by about 20 % between runs.

## Result at this head

| Function | Time per call (ns) |
| --- | --- |
| `ellipk` | 27 |
| `jacobi_sn_cn_dn` | 260 |
| `nome` | 35 |

## Table calls and SIMD decisions

Four plain f64 functions are selected: `ellipk`, `ellipe`, `nome`, and
`parameter_from_nome`. They evaluate the complete integrals and convert their parameter
and nome for each row in a table. They share a single-input, single-output interface.
Jacobi and complex functions keep their existing scalar interfaces in this change.

| Function | SIMD candidate | Reason |
| --- | --- | --- |
| `ellipk` | Conditional | The AGM step repeats add, multiply, divide and square root. Convergence counts vary across lanes, so this is not a single fixed sequence for a whole call; masking would be needed. |
| `ellipe` | Conditional | The AGM step and correction sum use arithmetic and square root. Convergence and the negative-parameter branch need lane masks; it is not a fixed-length whole-call kernel. |
| `nome` | No for the full domain | Its upper-parameter branch calls exp. The small-parameter polynomial branch uses arithmetic and square root and is a candidate on its own. |
| `parameter_from_nome` | Conditional | The theta-null sums use multiply, add and divide without pow. The per-lane convergence condition and endpoint branches require masks; an array sum may be vectorized only if each lane retains scalar term order. |

The batch implementation calls the scalar functions in order. It introduces no SIMD
kernel, fused multiply-add or reordered sum. Candidate status is an assessment of the
current operations, not a speed claim. No batch speed was measured in this run.

Rust calls are in `ricemath_elliptic_modular::batch`: each `<name>_batch(input, output)`
uses equally sized slices and allocates nothing. A length error leaves output unchanged.
Scalar failures write NaN and processing continues through the entire table. The return
value carries the first failing index and the original scalar error.

C calls are `rm_elliptic_<name>_batch(input, len, out, out_len, first_error, detail)`.
`first_error` is required and receives the first failing index, or `SIZE_MAX` on success.
Length and null-pointer errors leave both outputs unchanged. Empty arrays may be null;
nonempty input and output buffers must be aligned, valid and disjoint. The optional
`detail` reports the original scalar error. Batch calls fill output even on element errors.

Python exposes the same four names with `(input, output)` arguments. They accept
one-dimensional buffers of native doubles, including readonly inputs and strided views;
output must be writable. Inputs are copied before evaluation so input/output aliasing is
supported. Output is filled before a scalar error is raised, with its first failing `index`.
Wrong buffer types and unequal lengths raise before any output writes. Python uses temporary
buffers; allocation-free operation applies to the Rust and C calls. The batch calls use the
C boundary with either Python scalar backend.
