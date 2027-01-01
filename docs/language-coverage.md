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
| excel | automorphy_factor | The Office.js add-in calls the WebAssembly wrapper, whose automorphyFactor entry is reserved and returns BAD_CALL; it accepts no reduced-record argument. |
| excel | reduce_max_steps | The Office.js add-in calls the WebAssembly wrapper, which exposes no reduction-step limit accessor or constant; the C size_t accessor is not exported by that ABI. |
| excel | theta_q_max | The Office.js add-in calls the WebAssembly wrapper, which exposes no theta nome limit accessor or constant; the C double accessor is not exported by that ABI. |
