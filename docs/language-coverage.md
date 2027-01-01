# Language coverage

Each language folder of this library should have the same functions as the C header. A check in the
gate compares the names in the header with the names in each folder. When a function is not in a
language for a technical reason, the reason is in the table below, so that a user can read it. The
functions that are not written yet are in `tools/language_gaps/LANGUAGE.txt`; each list only
becomes shorter. A language with no gap has no file.

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
tools/language_gaps.txt or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

| language | function | reason |
| --- | --- | --- |
| ada | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| cobol | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| csharp | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| excel | ellipk_batch | The C table adapters require caller-owned double buffers, lengths and a first-error index. Worksheet functions return cell values; use the corresponding scalar function for each cell or range element. |
| excel | ellipe_batch | The C table adapters require caller-owned double buffers, lengths and a first-error index. Worksheet functions return cell values; use the corresponding scalar function for each cell or range element. |
| excel | nome_batch | The C table adapters require caller-owned double buffers, lengths and a first-error index. Worksheet functions return cell values; use the corresponding scalar function for each cell or range element. |
| excel | parameter_from_nome_batch | The C table adapters require caller-owned double buffers, lengths and a first-error index. Worksheet functions return cell values; use the corresponding scalar function for each cell or range element. |
| excel-xll | ellipk_batch | The C table adapters require caller-owned double buffers, lengths and a first-error index. Worksheet functions return cell values; use the corresponding scalar function for each cell or range element. |
| excel-xll | ellipe_batch | The C table adapters require caller-owned double buffers, lengths and a first-error index. Worksheet functions return cell values; use the corresponding scalar function for each cell or range element. |
| excel-xll | nome_batch | The C table adapters require caller-owned double buffers, lengths and a first-error index. Worksheet functions return cell values; use the corresponding scalar function for each cell or range element. |
| excel-xll | parameter_from_nome_batch | The C table adapters require caller-owned double buffers, lengths and a first-error index. Worksheet functions return cell values; use the corresponding scalar function for each cell or range element. |
| fortran | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| go | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| java | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| matlab | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| perl | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| r | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| wasm | `*_batch` | The double-buffer table adapter belongs to the Rust, C and Python interfaces; this interface exposes the scalar mathematical functions for its own table iteration. |
| ada | *_i64 | The forms of this language come with its own task. |
| ada | *_ratio | The forms of this language come with its own task. |
| ada | euler_factor_f32 | The forms of this language come with its own task. |
| ada | sato_tate_angle_f32 | The forms of this language come with its own task. |
| cobol | *_i64 | The forms of this language come with its own task. |
| cobol | *_ratio | The forms of this language come with its own task. |
| cobol | euler_factor_f32 | The forms of this language come with its own task. |
| cobol | sato_tate_angle_f32 | The forms of this language come with its own task. |
| csharp | *_i64 | The forms of this language come with its own task. |
| csharp | *_ratio | The forms of this language come with its own task. |
| csharp | euler_factor_f32 | The forms of this language come with its own task. |
| csharp | sato_tate_angle_f32 | The forms of this language come with its own task. |
| excel | *_i64 | The forms of this language come with its own task. |
| excel | *_ratio | The forms of this language come with its own task. |
| excel | euler_factor_f32 | The forms of this language come with its own task. |
| excel | sato_tate_angle_f32 | The forms of this language come with its own task. |
| excel-xll | *_i64 | The forms of this language come with its own task. |
| excel-xll | *_ratio | The forms of this language come with its own task. |
| excel-xll | euler_factor_f32 | The forms of this language come with its own task. |
| excel-xll | sato_tate_angle_f32 | The forms of this language come with its own task. |
| fortran | *_i64 | The forms of this language come with its own task. |
| fortran | *_ratio | The forms of this language come with its own task. |
| fortran | euler_factor_f32 | The forms of this language come with its own task. |
| fortran | sato_tate_angle_f32 | The forms of this language come with its own task. |
| go | *_i64 | The forms of this language come with its own task. |
| go | *_ratio | The forms of this language come with its own task. |
| go | euler_factor_f32 | The forms of this language come with its own task. |
| go | sato_tate_angle_f32 | The forms of this language come with its own task. |
| java | *_i64 | The forms of this language come with its own task. |
| java | *_ratio | The forms of this language come with its own task. |
| java | euler_factor_f32 | The forms of this language come with its own task. |
| java | sato_tate_angle_f32 | The forms of this language come with its own task. |
| matlab | *_i64 | The forms of this language come with its own task. |
| matlab | *_ratio | The forms of this language come with its own task. |
| matlab | euler_factor_f32 | The forms of this language come with its own task. |
| matlab | sato_tate_angle_f32 | The forms of this language come with its own task. |
| perl | *_i64 | The forms of this language come with its own task. |
| perl | *_ratio | The forms of this language come with its own task. |
| perl | euler_factor_f32 | The forms of this language come with its own task. |
| perl | sato_tate_angle_f32 | The forms of this language come with its own task. |
| r | *_i64 | The forms of this language come with its own task. |
| r | *_ratio | The forms of this language come with its own task. |
| r | euler_factor_f32 | The forms of this language come with its own task. |
| r | sato_tate_angle_f32 | The forms of this language come with its own task. |
| ada | curve_add | the name is Curve.Add |
| ada | curve_discriminant | the name is Curve.Discriminant |
| ada | curve_double | the name is Curve.Double |
| ada | curve_is_on_curve | the name is Curve.Is_On_Curve |
| ada | curve_is_prime | the name is Curve.Is_Prime |
| ada | curve_j_invariant | the name is Curve.J_Invariant |
| ada | curve_j_invariant_fraction | the name is Curve.J_Invariant_Fraction |
| ada | curve_neg | the name is Curve.Neg |
| ada | curve_point_count | the name is Curve.Point_Count |
| ada | curve_point_count_bsgs | the name is Curve.Point_Count_BSGS |
| ada | curve_point_count_legendre | the name is Curve.Point_Count_Legendre |
| ada | curve_point_count_work_len | the name is Curve.Point_Count_Work_Len |
| ada | curve_scalar_mul | the name is Curve.Scalar_Mul |
| ada | weierstrass_sigma | the name is Weierstrass.Sigma |
| ada | weierstrass_zeta | the name is Weierstrass.Zeta |
| excel-xll | automorphy_factor | Requires the Reduced record from reduce_tau; the worksheet ABI has no record input. Use the returned matrix cells to compute c * tau + d. |
| excel-xll | curve_add | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_discriminant | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. Its exact 128-bit result also exceeds a number cell. |
| excel-xll | curve_double | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_is_on_curve | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_is_prime | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_j_invariant | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_j_invariant_fraction | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. Its exact 128-bit result also exceeds a number cell. |
| excel-xll | curve_neg | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_point_count | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_point_count_bsgs | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_point_count_legendre | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_point_count_work_len | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | curve_scalar_mul | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | euler_factor | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | frobenius_trace | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | l_coefficients | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | l_series | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | l_value_at_1 | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| excel-xll | sato_tate_angle | Requires exact 64-bit integer inputs; binary64 worksheet number cells cannot preserve the full C integer domain. Use the C API or the Office.js integer interface. |
| go | curve_add | the name is CurveFp.Add |
| go | curve_discriminant | the name is Curve.Discriminant |
| go | curve_double | the name is CurveFp.Double |
| go | curve_is_on_curve | the name is CurveFp.IsOnCurve |
| go | curve_is_prime | the name is IsPrime |
| go | curve_j_invariant | the name is Curve.JInvariant |
| go | curve_j_invariant_fraction | the name is Curve.JInvariantFraction |
| go | curve_neg | the name is CurveFp.Neg |
| go | curve_point_count | the name is CurveFp.PointCount |
| go | curve_point_count_bsgs | the name is CurveFp.PointCountBSGS |
| go | curve_point_count_legendre | the name is CurveFp.PointCountLegendre |
| go | curve_point_count_work_len | the name is PointCountWorkLen |
| go | curve_scalar_mul | the name is CurveFp.ScalarMul |
| excel | automorphy_factor | The Office.js add-in calls the WebAssembly wrapper, whose automorphyFactor entry is reserved and returns BAD_CALL; it accepts no reduced-record argument. |
| excel | reduce_max_steps | The Office.js add-in calls the WebAssembly wrapper, which exposes no reduction-step limit accessor or constant; the C size_t accessor is not exported by that ABI. |
| excel | theta_q_max | The Office.js add-in calls the WebAssembly wrapper, which exposes no theta nome limit accessor or constant; the C double accessor is not exported by that ABI. |
