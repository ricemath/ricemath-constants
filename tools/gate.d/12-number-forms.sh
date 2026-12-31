step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_python.py --check
python3 -I tools/gen_wasm.py --check
node wasm/js/test/number-forms.mjs
