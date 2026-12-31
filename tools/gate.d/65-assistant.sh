step "Assistant: descriptions, examples and word search of the Python package"
PYRMATHCONSTANTS_LIB="$PWD/target/debug/libricemath_constants_capi.so" PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
    python3 tools/check_assistant.py pyrmathconstants --self-test
PYRMATHCONSTANTS_LIB="$PWD/target/debug/libricemath_constants_capi.so" PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
    python3 tools/check_assistant.py pyrmathconstants
