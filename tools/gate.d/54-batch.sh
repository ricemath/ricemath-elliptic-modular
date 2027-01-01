# Table interfaces retain scalar bits and fill every row across errors.
step "batch calls: Rust, C and Python double buffers"
cargo test --offline --locked $J --test batch
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/batch.c -L target/release -lricemath_elliptic_modular_capi -Wl,-rpath,"$PWD/target/release" -lm -o target/capi/batch
target/capi/batch
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ELLIPTIC_MODULAR_PYO3_DIR="$PWD/target/pyo3" RICEMATH_ELLIPTIC_MODULAR_LIB="$PWD/target/release/libricemath_elliptic_modular_capi.so" python3 python/tests/batch_buffers.py
