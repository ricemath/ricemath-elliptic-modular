# C library

The C header is `capi/include/ricemath_elliptic.h`. The full page is `docs/c-api.md`.

## Number types

`double` is for the plain names, and `float` for the names that end in `_f32`.
A function with a real input also has two more forms: `_ratio` takes an `rm_ratio`
(`int64_t num` and `int64_t den`) for each real input, and `_i64` takes an `int64_t`.
Both give the result of the plain function as `double`. C changes an `int64_t` to `double`
with no message, also above 2^53; the `_i64` form refuses such a number with the kind
`invalid_input`, and so does a ratio whole number above 2^53 or a denominator of 0.

```c
rm_ratio third = {1, 3};
double k;
int32_t code = rm_elliptic_ellipk_ratio(third, &k, NULL);  /* 0, k = 1.7339168852579347 */
code = rm_elliptic_ellipk_i64(0, &k, NULL);                /* 0, k = 1.5707963267948966 */
```

The functions with no such form: those with no real input (`l_coefficients`, `l_value_at_1`,
`frobenius_trace`, `is_prime`, the point functions), and `l_series` has no `_f32` form.
The list of each form of each function is `docs/number-forms.tsv`.
