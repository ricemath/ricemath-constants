# Each language has the functions of the C header, or a reason; the header has the names of the C library.
step "Languages: functions of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports "$PWD/target/debug/libricemath_constants_capi.so"
