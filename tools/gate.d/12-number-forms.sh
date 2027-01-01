step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_python_number_forms.py --check

step "JavaScript number forms: generated files and coverage"
python3 -I tools/gen_wasm_number_forms.py --check
node wasm/tests/number-forms.mjs target/wasm/elliptic-modular.wasm
