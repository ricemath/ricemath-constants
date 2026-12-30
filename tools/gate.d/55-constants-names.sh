# Names of the Go module and the Ada package (reads fixed fields).
step "Names: Go module path and Ada authors and maintainer"
python3 -I tools/check_names.py
