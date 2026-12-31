# Assistant descriptions use the same compiled C library as the Python package tests.
step "Python: assistant catalog examples, search questions and checker self-test"
node tests/assistant.mjs
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_ELLIPTIC_MODULAR_LIB="$PWD/target/release/libricemath_elliptic_modular_capi.so" \
  python3 tools/check_assistant.py pyrmathellipticmodular --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_ELLIPTIC_MODULAR_LIB="$PWD/target/release/libricemath_elliptic_modular_capi.so" \
  python3 tools/check_assistant.py pyrmathellipticmodular
ruff check --config tools/lint/ruff.toml tools/check_assistant.py tools/test_assistant_resource.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py tools/test_assistant_resource.py
step "Python: installed wheel assistant resource equals the documented catalog"
target/wheel-venv/bin/python -I tools/test_assistant_resource.py
