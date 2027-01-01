step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
RICEMATH_QINFO_WASM="$PWD/target/wasm/ricemath_qinfo_wasm.wasm" RICEMATH_QINFO_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --test wasm/tests/number-forms.mjs
python3 -I tools/gen_python_number_forms.py --check
