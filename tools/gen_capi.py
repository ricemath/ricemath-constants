"""Writes capi/include/ricemath_constants.h from the exports of capi/src/.

  gen_capi.py            write the header
  gen_capi.py --check    fail when the committed header differs
  gen_capi.py --extract DIR   write DIR/example.c and DIR/example.expected from docs/c-api.md
"""
import os
import re
import sys
from pathlib import Path

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
HEADER = os.path.join(ROOT, "capi", "include", "ricemath_constants.h")

CTYPES = {
    "u32": "uint32_t", "u16": "uint16_t", "i32": "int32_t", "usize": "size_t", "f64": "double",
    "*const c_char": "const char *", "*mut c_char": "char *", "*mut f64": "double *",
    "*const u32": "const uint32_t *", "*const u16": "const uint16_t *",
    "*mut u32": "uint32_t *", "*mut u16": "uint16_t *", "*mut i32": "int32_t *",
    "*mut usize": "size_t *", "*mut rm_constants_detail": "rm_constants_detail *",
}
DETAIL = "rm_constants_detail *detail"
# The macros of capi/src/lib.rs, as C parameter lists.
BY_F64 = ["uint32_t c", "double *out"]
BY_TEXT = ["uint32_t c", "char *buf", "size_t buf_len", "size_t *needed"]
NAMED = ["double *out"]
NAMED_U = ["double *value", "double *std_dev"]


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def doc_of(text, pos):
    """The `///` lines right before `pos`."""
    lines = text[:pos].rstrip().splitlines()
    out = []
    for line in reversed(lines):
        s = line.strip()
        if s.startswith("///"):
            out.append(s[3:].strip())
        elif s.startswith("#["):
            continue
        else:
            break
    return list(reversed(out))


def c_params(rust_args):
    params = []
    for arg in re.split(r",\s*", rust_args.strip().rstrip(",")):
        if not arg:
            continue
        name, ty = [x.strip() for x in arg.split(":", 1)]
        ty = re.sub(r"\s+", " ", ty)
        if ty not in CTYPES:
            sys.exit(f"gen_capi: unknown Rust type {ty!r} in the export argument {name}")
        c = CTYPES[ty]
        params.append(c + name if c.endswith("*") else f"{c} {name}")
    return params


def exports():
    """A list of (name, doc lines, C parameters), in source order."""
    items = []
    lib = read("capi/src/lib.rs")
    found = [(m.start(), m.group(1), doc_of(lib, lib.rfind("#[unsafe(no_mangle)]", 0, m.start())),
              c_params(m.group(2)))
             for m in re.finditer(r'pub extern "C" fn (rm_constants_\w+)\(([^)]*)\)\s*->\s*i32', lib)]
    for m in re.finditer(r"by_constant_(f64|text)!\(\s*((?:///[^\n]*\n\s*)*)(rm_constants_\w+),", lib):
        docs = [l.strip()[3:].strip() for l in m.group(2).splitlines() if l.strip()]
        found.append((m.start(), m.group(3), docs, (BY_F64 if m.group(1) == "f64" else BY_TEXT) + [DETAIL]))
    found.sort()
    items += [(n, d, [p for p in ps if not p.endswith("*detail")] + [DETAIL]) for _, n, d, ps in found]
    batch = read("capi/src/batch.rs")
    for m in re.finditer(r'pub extern "C" fn (rm_constants_\w+)\(([^)]*)\)\s*->\s*i32', batch):
        items.append((m[1], doc_of(batch, batch.rfind("#[unsafe(no_mangle)]", 0, m.start())),
                      c_params(m[2])))
    named = read("capi/src/named.rs")
    for m in re.finditer(r"^named!\(\s*(rm_constants_\w+),\s*\w+,\s*(rm_constants_\w+),", named, re.MULTILINE):
        items.append((m.group(1), ["The value of the constant of that name, as `rm_constants_value` gives it."],
                      NAMED + [DETAIL]))
        items.append((m.group(2), ["The value and standard uncertainty of the constant of that name."],
                      NAMED_U + [DETAIL]))
    return items


def header():
    out = ["""/* ricemath_constants.h: C API of ricemath-constants. Written by tools/gen_capi.py; do not edit by hand.
 *
 * Every function returns an int32_t status: RM_CONSTANTS_OK (0) or an error kind. The last argument is
 * an optional detail struct (NULL is allowed). On an error the outputs are unchanged (one exception:
 * `needed`, `count` give the size that the caller must provide; batch calls write NaN for failed
 * rows and continue, with the first failing index in `failed`). No function allocates, keeps state
 * between calls or panics. A constant is a uint32_t index; rm_constants_list gives the indexes.
 */
#ifndef RICEMATH_CONSTANTS_H
#define RICEMATH_CONSTANTS_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define RM_CONSTANTS_OK 0
#define RM_CONSTANTS_INVALID_INPUT 1
#define RM_CONSTANTS_LENGTH 2
#define RM_CONSTANTS_OVERFLOW 3
#define RM_CONSTANTS_NULL_POINTER 4
#define RM_CONSTANTS_INTERNAL 5

#define RM_CONSTANTS_ARGUMENT_SIZE 32
#define RM_CONSTANTS_REASON_SIZE 96

/* The detail of an error. It is written only when a function fails and the pointer is not NULL. */
typedef struct rm_constants_detail {
    int32_t kind;
    char argument[RM_CONSTANTS_ARGUMENT_SIZE];
    char reason[RM_CONSTANTS_REASON_SIZE];
} rm_constants_detail;
"""]
    for name, docs, params in exports():
        block = "".join(f"/* {d} */\n" for d in docs)
        block += f"int32_t {name}({', '.join(params)});\n"
        out.append(block)
    out.append("#ifdef __cplusplus\n}\n#endif\n\n#endif /* RICEMATH_CONSTANTS_H */\n")
    return "\n".join(out)


def extract(directory):
    doc = read("docs/c-api.md")
    code = re.search(r"<!-- example:start -->\s*```c\n(.*?)```", doc, re.DOTALL)
    want = re.search(r"<!-- example:output -->\s*```text\n(.*?)```", doc, re.DOTALL)
    if not code or not want:
        sys.exit("gen_capi: docs/c-api.md has no example or no expected output")
    with open(os.path.join(directory, "example.c"), "w", encoding="utf-8") as f:
        f.write(code.group(1))
    with open(os.path.join(directory, "example.expected"), "w", encoding="utf-8") as f:
        f.write(want.group(1))


def main(argv):
    if argv[1:2] == ["--extract"] and len(argv) == 3:
        extract(argv[2])
        return 0
    text = header()
    if argv[1:] == ["--check"]:
        with open(HEADER, encoding="utf-8") as f:
            if f.read() != text:
                sys.exit("gen_capi: capi/include/ricemath_constants.h is not current; run tools/gen_capi.py")
        print("capi header is current")
        return 0
    if len(argv) != 1:
        sys.exit(__doc__)
    Path(HEADER).parent.mkdir(parents=True, exist_ok=True)
    with open(HEADER, "w", encoding="utf-8") as f:
        f.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
