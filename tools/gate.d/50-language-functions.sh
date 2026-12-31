step "language parity: each language has each function of the C header, and the header matches the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_qinfo_capi.so
