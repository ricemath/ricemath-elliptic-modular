step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete

step "JavaScript number forms: generated files and coverage"
python3 -I tools/gen_wasm_number_forms.py --check
# The WASM build and native fixture replay run later in the gate.
