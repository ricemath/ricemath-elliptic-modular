# Exact numbers in Rust

The owner rule of 2026-12-24 keeps exact numbers exact until one rounding to the
float type. An exact number contains no measurement: an integer, a fraction of
two integers in a formula, a number defined by a standard, or a mathematical
constant such as pi or ln 10.

 a. Write a fraction as two integers and one division in the float type, such as
    `1.0 / 3.0`, never rounded decimal text such as `0.3333333333333333`.
 b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
 c. Use the fewest roundings: divide by the integer for `1/q`, as in `x / 3.0`;
    otherwise multiply by one constant.
 d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, `cbrt` for
    `1/3`, and `pow` with one constant for another fixed `p/q`.
 e. Use `core::f64::consts` or `core::f32::consts` for a mathematical constant, or
    one constant with 17 significant digits and its exact formula in a comment.
    A number defined by a standard retains all its digits.
 f. Write a power of ten as `1eN` with nonnegative `N`. For a negative power,
    divide instead, for example `x / 1e7`.
 g. A measured, fitted, or chosen number is not exact. Write it as its source
    prints it and mark it `cited`.

`python3 -I tools/check_exact_numbers.py` checks the sorted paths in
`tools/exact_scope.txt`. Every listed path must exist as a file. It checks code
before the first `#[cfg(test)]` line, excluding comments (including nested block
comments), strings, raw strings, and character literals. Lifetimes remain code.
It recognizes decimal points, exponents, and float suffixes, while excluding
integers, radix literals, tuple fields, ranges, and integer method calls.
Underscores and float suffixes do not change the decimal value.

An unmarked decimal passes only when its exact decimal value is an integer or
a fraction whose denominator is a power of two. The checker uses integer
arithmetic through Python's standard-library `Fraction`, without float rounding.
It reports each refusal as `file:line: literal TOKEN is not exact; use a fraction
or mark` and exits 1. A successful run prints `check_exact_numbers: ok`.

The following marks must begin the text of a `//` comment after whitespace:

- `// cited: <source>` permits measured, fitted, or chosen numbers on that line.
  The source cites the number's documentation.
- `// cited-begin: <source>` through `// cited-end` permits those numbers in a
  block of lines.
- `// exact-ok: <reason>` permits only an algorithm tolerance or limit on that
  line, never a formula coefficient.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants under rule e. The reason names its exact formula or
  generator.

A mark with no source or reason after its colon fails even if its line has no
number. A mark inside another comment's prose, a block comment, or a string does
not grant permission. A block's end stops its permission; numbers on later
lines need their own permission. Review must check that marks have the intended
meaning. The scanner checks decimal spelling and mark syntax; it does not prove
algebraic factor combination, the choice of power operation, or source accuracy.

The initial scope has **14 handwritten Rust files**, selected from tracked
`src/**/*.rs` files that pass without changes. Generated folders and files whose
first comment says a tool writes them stay out. No existing library number or
public API changes in this task.

These handwritten source files stay outside the scope for a later task:

| File | Refused literals |
| --- | ---: |
| `src/complete.rs` | 7 |
| `src/curve/lseries.rs` | 1 |
| `src/nome.rs` | 6 |
| `src/theta.rs` | 2 |
| `src/uncertain.rs` | 2 |
| Total | 18 |

A task adding a source file with new functions adds its path to the scope. The
gate step `tools/gate.d/15-exact-numbers.sh` runs the in-memory `--self-test`
first and the scope check second. The self-test covers the specified passing and
failing forms, lexical boundaries, mark boundaries, and the diagnostic location.
