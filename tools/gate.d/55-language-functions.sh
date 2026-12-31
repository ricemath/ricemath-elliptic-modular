# Each language has the functions of the C header; the C library exports the names of the header.
step "language functions: self-test, coverage, exports of the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_elliptic_modular_capi.so
