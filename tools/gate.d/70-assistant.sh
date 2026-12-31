step "assistant data: an entry for each function, true examples, a word search that finds them"
RICEMATH_QINFO_LIB="$PWD/target/release/libricemath_qinfo_capi.so" PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 python3 -I tools/check_assistant.py pyrmathqinfo --self-test
RICEMATH_QINFO_LIB="$PWD/target/release/libricemath_qinfo_capi.so" PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 python3 -I tools/check_assistant.py pyrmathqinfo
