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
| wasm | *_i64 | The forms of this language come with its own task. |
| wasm | *_ratio | The forms of this language come with its own task. |
| wasm | euler_factor_f32 | The forms of this language come with its own task. |
| wasm | sato_tate_angle_f32 | The forms of this language come with its own task. |
