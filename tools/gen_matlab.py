"""Write the MEX gateway and the .m files of matlab/ from capi/include/ricemath_constants.h.

  gen_matlab.py              write the files
  gen_matlab.py --check      fail when a committed file differs from the output
  gen_matlab.py --out DIR    write the files into DIR (it must exist)

The output depends on nothing but the C header and the texts of this file.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_constants.h"
GEN_NOTE = "Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand."

# Functions with an own .m file. The named getters (speed_of_light, ...) are reached by value and
# measured; matlab/README.md gives that reason and tests/test_constants.m checks it.
CREF = ("c", "A constant: its index (0-based number) or its key, symbol or name as text. A cell array of text or an array of numbers works element by element.")
YEAR = lambda n: (n, "A year of an adjustment (a whole number, see years).")
META = {
    "value": ("The recommended value of a constant.", [CREF], "Value, in the unit that unit gives. Same size as c.", "value('speed_of_light')", "299792458"),
    "uncertainty": ("The standard uncertainty of a constant.", [CREF], "Standard uncertainty, in the unit that unit gives; 0 when exact.", "uncertainty('planck')", "0"),
    "relative_uncertainty": ("The relative standard uncertainty of a constant.", [CREF], "Uncertainty divided by the absolute value, with no unit; 0 when exact.", "relative_uncertainty('fine_structure_constant') < 1e-9", "1"),
    "unit": ("The unit of a constant as text.", [CREF], "Text such as 'm s-1'; '1' when the number has no unit. A cell array when c has more than one element.", "unit('speed_of_light')", "m s-1"),
    "is_exact": ("True when a constant has no uncertainty.", [CREF], "Logical array, same size as c.", "is_exact('boltzmann_constant')", "1"),
    "measured": ("The value and standard uncertainty of a constant.", [CREF], "[v, s]: v is the value and s the standard uncertainty, both in the unit that unit gives.", "[v, s] = measured('electron_mass'); s > 0", "1"),
    "name": ("The name of a constant in plain words.", [CREF], "Text. A cell array when c has more than one element.", "name('speed_of_light')", "speed of light in vacuum"),
    "key": ("The key of a constant in snake case.", [CREF], "Text. A cell array when c has more than one element.", "key(0)", "speed_of_light"),
    "find": ("The index of the constant that matches a text.", [("text", "A key, symbol or name as text, or a cell array of such text.")], "Index (0-based number), same size as the cell array.", "find('speed_of_light')", "0"),
    "from_key": ("The index of the constant with an exact key.", [("text", "A key as text (case-sensitive), or a cell array of keys.")], "Index (0-based number), same size as the cell array.", "from_key('speed_of_light')", "0"),
    "search": ("The indexes of the constants that match a text.", [("text", "Text to search for. Empty text matches every constant.")], "Row vector of indexes, in the order of the table.", "isequal(search(''), list())", "1"),
    "list": ("The indexes of all constants, in the order of the table.", [], "Row vector of indexes.", "list()(1:2)", "0 1"),
    "codata_year": ("The year of the CODATA adjustment of the main table.", [], "A whole number.", "codata_year()", "2022"),
    "years": ("The years of the adjustments that the library has, oldest first.", [], "Row vector of years.", "years()", "2010 2014 2022"),
    "value_in": ("The value of a constant in the adjustment of a year.", [CREF, YEAR("year")], "Value, in the unit that unit gives.", "value_in('speed_of_light', 2014)", "299792458"),
    "measured_in": ("The value and standard uncertainty of a constant in the adjustment of a year.", [CREF, YEAR("year")], "[v, s]: value and standard uncertainty, in the unit that unit gives.", "[v, s] = measured_in('electron_mass', 2014); v > 0", "1"),
    "is_exact_in": ("True when a constant is exact in the adjustment of a year.", [CREF, YEAR("year")], "Logical array.", "is_exact_in('speed_of_light', 2010)", "1"),
    "change_in_sigma": ("The change of a constant between two adjustments, in units of the earlier standard uncertainty.", [CREF, YEAR("from_year"), YEAR("to_year")], "Change, with no unit.", "change_in_sigma('electron_mass', 2014, 2022) > 0", "1"),
}
F32_NOTE = "The C form for single precision: the plain result rounded one time to single."
NAMED_F32 = {  # named getter -> its key
    "speed_of_light": "speed_of_light", "planck": "planck", "reduced_planck": "hbar", "elementary_charge": "elementary_charge",
    "boltzmann": "boltzmann_constant", "avogadro": "avogadro_constant", "gas_constant": "molar_gas_constant",
    "gravitation": "newtonian_gravitation", "electron_mass": "electron_mass", "proton_mass": "proton_mass",
    "neutron_mass": "neutron_mass", "atomic_mass_constant": "atomic_mass_constant", "fine_structure": "fine_structure_constant",
    "vacuum_permittivity": "epsilon_0", "vacuum_permeability": "mu_0", "stefan_boltzmann": "stefan_boltzmann_constant",
    "rydberg": "rydberg_constant", "bohr_radius": "bohr_radius", "bohr_magneton": "bohr_magneton", "faraday": "faraday_constant",
}
for _n, _k in NAMED_F32.items():
    META[_n + "_f32"] = (f"The value of a named constant as single precision (key {_k}).", [], "A single: the value rounded one time.",
                         f"class({_n}_f32())", "single")
META["value_in_f32"] = ("The value of a constant in the adjustment of a year, as single precision.", [CREF, YEAR("year")],
                        "A single: the value rounded one time. Same size as the inputs.", "class(value_in_f32('speed_of_light', 2014))", "single")
META["measured_in_f32"] = ("The value and standard uncertainty of a constant in the adjustment of a year, as single precision.",
                           [CREF, YEAR("year")], "[v, s]: two singles, each rounded one time.", "[v, s] = measured_in_f32('electron_mass', 2014); class(v)", "single")
META["change_in_sigma_f32"] = ("The change of a constant between two adjustments as single precision.", [CREF, YEAR("from_year"), YEAR("to_year")],
                               "A single: the change rounded one time, with no unit.", "class(change_in_sigma_f32('electron_mass', 2014, 2022))", "single")
ERRORS = ("ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), "
          "ricemath:constants:overflow (a number outside the range of its type), "
          "ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. "
          "The message is '<argument>: <reason>'.")


def prototypes():
    text = HEADER.read_text()
    found = []
    for m in re.finditer(r"int32_t rm_constants_(\w+)\(([^)]*)\);", text):
        # MATLAB maps arrays through scalar calls; batch buffers are listed in
        # docs/language-coverage.md. The forms _ratio and _i64 carry a structure or an integer
        # result that this binding does not expose; matlab/README.md gives the reason.
        if m.group(1).endswith(("_batch", "_ratio", "_i64")):
            continue
        params = [p.strip() for p in m.group(2).split(",")]
        assert params[-1] == "rm_constants_detail *detail", m.group(0)
        found.append((m.group(1), params[:-1]))
    return found


def classify(name, params):
    """Return (input kinds, output kind) for a prototype."""
    kinds = ""
    outs = []
    i = 0
    while i < len(params):
        p = params[i]
        if p == "uint32_t c":
            kinds += "C"
        elif re.fullmatch(r"uint16_t (year|from_year|to_year)", p):
            kinds += "Y"
        elif p == "const char *text_ptr":
            kinds += "T"
            i += 1
            assert params[i] == "size_t text_len"
        else:
            outs.append(p)
        i += 1
    table = {
        ("double *out",): "d", ("int32_t *out",): "b", ("double *value", "double *std_dev"): "p",
        ("char *buf", "size_t buf_len", "size_t *needed"): "s", ("uint32_t *out",): "u",
        ("uint32_t *out", "size_t out_len", "size_t *count"): "l",
        ("uint16_t *out", "size_t out_len", "size_t *count"): "y", ("uint16_t *out",): "w",
        ("float *out",): "f", ("float *value", "float *std_dev"): "q",
    }
    key = tuple(outs)
    if key not in table:
        raise SystemExit(f"gen_matlab: prototype of {name} not understood: {params}")
    return kinds, table[key]


def call_expr(name, kinds, out):
    args = []
    yi = 0
    for k in kinds:
        if k == "C":
            args.append("a->c")
        elif k == "Y":
            args.append(f"a->y[{yi}]")
            yi += 1
        else:
            args += ["a->t", "a->tl"]
    args += {"d": ["&r->d[0]"], "b": ["&r->b"], "p": ["&r->d[0]", "&r->d[1]"],
             "s": ["r->buf", "r->buflen", "&r->needed"], "u": ["&r->u"],
             "l": ["r->v32", "r->vlen", "&r->count"], "y": ["r->v16", "r->vlen", "&r->count"],
             "w": ["&r->w"], "f": ["&r->f[0]"], "q": ["&r->f[0]", "&r->f[1]"]}[out]
    return f"rm_constants_{name}({', '.join(args)}, det)"


C_HEAD = r'''/* ricemath_constants_mex.c: MEX gateway of the MATLAB and Octave package over the C library.
 * %s
 *
 * Call: result = ricemath_constants_mex('<function>', arguments...). The function names are those of
 * capi/include/ricemath_constants.h without the prefix rm_constants_. Arrays work element by element;
 * a constant is a number (its index) or text (its key, symbol or name). An error has the identifier
 * ricemath:constants:<kind> and the message '<argument>: <reason>'.
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_constants.h"

typedef struct {
    uint32_t c;
    uint16_t y[2];
    const char *t;
    size_t tl;
} args_t;

typedef struct {
    double d[2];
    float f[2];
    int32_t b;
    uint32_t u;
    uint16_t w;
    char *buf;
    size_t buflen, needed;
    uint32_t *v32;
    uint16_t *v16;
    size_t vlen, count;
} res_t;

typedef struct {
    const char *name;
    const char *in; /* C index, Y year, T text */
    char out;       /* d b p s u l y w, f single, q two single */
} entry_t;

static const char *kind_id(int32_t kind)
{
    switch (kind) {
    case RM_CONSTANTS_INVALID_INPUT: return "ricemath:constants:invalid_input";
    case RM_CONSTANTS_LENGTH: return "ricemath:constants:length";
    case RM_CONSTANTS_OVERFLOW: return "ricemath:constants:overflow";
    case RM_CONSTANTS_NULL_POINTER: return "ricemath:constants:null_pointer";
    default: return "ricemath:constants:internal";
    }
}

static void fail(int32_t kind, const char *argument, const char *reason)
{
    mexErrMsgIdAndTxt(kind_id(kind), "%%s: %%s", argument, reason);
}

static void fail_detail(int32_t status, const rm_constants_detail *det)
{
    fail(status, det->argument, det->reason);
}

/* One whole number of an argument that is a number; the range is 0..high. */
static double whole(const char *argument, double x, double high)
{
    if (!isfinite(x) || x != floor(x)) {
        fail(RM_CONSTANTS_INVALID_INPUT, argument, "must be a whole number");
    }
    if (x < 0.0 || x > high) {
        fail(RM_CONSTANTS_OVERFLOW, argument, "out of range");
    }
    return x;
}

static char *text_of(const char *argument, const mxArray *m, size_t *len)
{
    char *s;
    if (!mxIsChar(m) || mxGetM(m) > 1) {
        fail(RM_CONSTANTS_INVALID_INPUT, argument, "must be text");
    }
    s = mxArrayToString(m);
    if (s == NULL) {
        fail(RM_CONSTANTS_INVALID_INPUT, argument, "must be text");
    }
    *len = strlen(s);
    return s;
}

/* Number of elements of an argument (a char row is one element; a cell array of text is many). */
static size_t count_of(const mxArray *m, char kind)
{
    if (kind == 'T' || (kind == 'C' && (mxIsChar(m) || mxIsCell(m)))) {
        if (mxIsChar(m)) return 1;
        if (mxIsCell(m)) return mxGetNumberOfElements(m);
        fail(RM_CONSTANTS_INVALID_INPUT, kind == 'T' ? "text" : "c", "must be text");
    }
    if (!mxIsDouble(m) || mxIsComplex(m)) {
        fail(RM_CONSTANTS_INVALID_INPUT, kind == 'C' ? "c" : "year", "must be a real number or text");
    }
    return mxGetNumberOfElements(m);
}

static const char *arg_name(const entry_t *e, int pos)
{
    int y = 0, i;
    static const char *years[2] = {"year", "year"};
    for (i = 0; i < pos; i++) if (e->in[i] == 'Y') y++;
    if (e->in[pos] == 'C') return "c";
    if (e->in[pos] == 'T') return "text";
    if (strcmp(e->name, "change_in_sigma") == 0) return y == 0 ? "from_year" : "to_year";
    return years[0];
}

static int invoke(int idx, const args_t *a, res_t *r, rm_constants_detail *det);

#define NAMEBUF 256

static void element(int idx, const entry_t *e, const mxArray *const *in, size_t k, size_t n_in,
                    args_t *a, res_t *r, rm_constants_detail *det, int *status)
{
    size_t i, tl;
    int yi = 0;
    char *owned[2] = {NULL, NULL};
    int c_text = 0;
    (void)n_in;
    memset(a, 0, sizeof *a);
    for (i = 0; i < strlen(e->in); i++) {
        const mxArray *m = in[i];
        const char *an = arg_name(e, (int)i);
        size_t ne = mxGetNumberOfElements(m);
        size_t at = (e->in[i] == 'T' || mxIsChar(m) || mxIsCell(m)) ? (mxIsChar(m) ? 0 : k) : (ne == 1 ? 0 : k);
        if (e->in[i] == 'C') {
            if (mxIsChar(m) || mxIsCell(m)) {
                const mxArray *t = mxIsCell(m) ? mxGetCell(m, at) : m;
                char *s;
                uint32_t found = 0;
                if (t == NULL) fail(RM_CONSTANTS_INVALID_INPUT, an, "must be text");
                s = text_of(an, t, &tl);
                *status = rm_constants_find(s, tl, &found, det);
                mxFree(s);
                if (*status != 0) return;
                a->c = found;
                c_text = 1;
            } else {
                a->c = (uint32_t)whole(an, mxGetPr(m)[at], 4294967295.0);
            }
        } else if (e->in[i] == 'Y') {
            a->y[yi++] = (uint16_t)whole(an, mxGetPr(m)[at], 65535.0);
        } else {
            const mxArray *t = mxIsCell(m) ? mxGetCell(m, at) : m;
            if (t == NULL) fail(RM_CONSTANTS_INVALID_INPUT, an, "must be text");
            owned[0] = text_of(an, t, &tl);
            a->t = owned[0];
            a->tl = tl;
        }
    }
    (void)c_text;
    r->buf = NULL;
    if (e->out == 's') {
        r->buflen = NAMEBUF;
        r->buf = (char *)mxMalloc(r->buflen);
        *status = invoke(idx, a, r, det);
        if (*status == RM_CONSTANTS_LENGTH && r->needed + 1 > r->buflen) {
            mxFree(r->buf);
            r->buflen = r->needed + 1;
            r->buf = (char *)mxMalloc(r->buflen);
            *status = invoke(idx, a, r, det);
        }
    } else {
        *status = invoke(idx, a, r, det);
    }
    if (owned[0] != NULL) mxFree(owned[0]);
}

static void vector_call(int idx, const entry_t *e, const mxArray *const *in, mxArray **out)
{
    args_t a;
    res_t r;
    rm_constants_detail det;
    size_t total = 1024, i;
    int status;
    char *s = NULL;
    double *p;
    memset(&a, 0, sizeof a);
    memset(&det, 0, sizeof det);
    memset(&r, 0, sizeof r);
    if (e->in[0] == 'T') {
        size_t tl;
        if (!mxIsChar(in[0])) fail(RM_CONSTANTS_INVALID_INPUT, "text", "must be text");
        s = text_of("text", in[0], &tl);
        a.t = s;
        a.tl = tl;
    }
    for (;;) {
        r.v32 = (uint32_t *)mxMalloc(total * sizeof(uint32_t));
        r.v16 = (uint16_t *)mxMalloc(total * sizeof(uint16_t));
        r.vlen = total;
        status = invoke(idx, &a, &r, &det);
        if (status == RM_CONSTANTS_LENGTH && r.count > total) {
            total = r.count;
            mxFree(r.v32);
            mxFree(r.v16);
            continue;
        }
        break;
    }
    if (status != 0) fail_detail(status, &det);
    *out = mxCreateDoubleMatrix(1, (mwSize)(r.count < total ? r.count : total), mxREAL);
    p = mxGetPr(*out);
    for (i = 0; i < (r.count < total ? r.count : total); i++) {
        p[i] = e->out == 'y' ? (double)r.v16[i] : (double)r.v32[i];
    }
    if (s != NULL) mxFree(s);
    mxFree(r.v32);
    mxFree(r.v16);
}

'''

C_TAIL = r'''
static void mex_main(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char *fname;
    size_t flen, i, n = 1, nin, nentries = sizeof table / sizeof table[0];
    int idx = -1;
    const entry_t *e;
    const mxArray *in[3];
    const mxArray *shape = NULL;
    int as_cell = 0, ci;
    args_t a;
    res_t r;
    rm_constants_detail det;
    mxArray *o0 = NULL, *o1 = NULL;
    double *p0 = NULL, *p1 = NULL;
    float *f0 = NULL, *f1 = NULL;

    if (nrhs < 1) fail(RM_CONSTANTS_INVALID_INPUT, "function", "missing");
    fname = text_of("function", prhs[0], &flen);
    for (i = 0; i < nentries; i++) {
        if (strcmp(table[i].name, fname) == 0) idx = (int)i;
    }
    mxFree(fname);
    if (idx < 0) fail(RM_CONSTANTS_INVALID_INPUT, "function", "unknown function");
    e = &table[idx];
    nin = strlen(e->in);
    if ((size_t)nrhs - 1 != nin) fail(RM_CONSTANTS_INVALID_INPUT, "arguments", "wrong number of arguments");
    for (i = 0; i < nin; i++) in[i] = prhs[i + 1];
    if (e->out == 'l' || e->out == 'y') {
        mxArray *out = NULL;
        vector_call(idx, e, in, &out);
        plhs[0] = out;
        return;
    }
    for (i = 0; i < nin; i++) {
        size_t k = count_of(in[i], e->in[i]);
        int text_arg = e->in[i] == 'T' || mxIsChar(in[i]) || mxIsCell(in[i]);
        if (mxIsChar(in[i])) k = 1;
        if (k != 1) {
            if (shape != NULL && n != k) fail(RM_CONSTANTS_LENGTH, arg_name(e, (int)i), "arrays must have the same size");
            if (shape == NULL) { shape = in[i]; n = k; }
        } else if (text_arg && mxIsCell(in[i]) && shape == NULL) {
            shape = in[i];
            n = 1;
        }
    }
    as_cell = shape != NULL && mxGetNumberOfElements(shape) != 1;
    if (shape != NULL && mxGetNumberOfElements(shape) == 1 && mxIsCell(shape)) as_cell = 1;
    ci = shape != NULL;
    if (e->out == 's') {
        o0 = ci ? mxCreateCellArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape)) : NULL;
    } else if (e->out == 'b') {
        o0 = ci ? mxCreateLogicalArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape))
                : mxCreateLogicalScalar(0);
    } else if (e->out == 'f' || e->out == 'q') {
        o0 = ci ? mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), mxSINGLE_CLASS, mxREAL)
                : mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
        if (e->out == 'q') {
            o1 = ci ? mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), mxSINGLE_CLASS, mxREAL)
                    : mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
        }
    } else {
        o0 = ci ? mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), mxDOUBLE_CLASS, mxREAL)
                : mxCreateDoubleScalar(0.0);
        if (e->out == 'p') {
            o1 = ci ? mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), mxDOUBLE_CLASS, mxREAL)
                    : mxCreateDoubleScalar(0.0);
        }
    }
    if (e->out == 'b') {
        /* logical data is mxLogical */
    } else if (e->out == 'f' || e->out == 'q') {
        f0 = (float *)mxGetData(o0);
        if (o1 != NULL) f1 = (float *)mxGetData(o1);
    } else if (e->out != 's') {
        p0 = mxGetPr(o0);
        if (o1 != NULL) p1 = mxGetPr(o1);
    }
    memset(&det, 0, sizeof det);
    for (i = 0; i < n; i++) {
        int status = 0;
        memset(&r, 0, sizeof r);
        element(idx, e, in, i, nin, &a, &r, &det, &status);
        if (status != 0) fail_detail(status, &det);
        switch (e->out) {
        case 'd': p0[i] = r.d[0]; break;
        case 'p': p0[i] = r.d[0]; p1[i] = r.d[1]; break;
        case 'f': f0[i] = r.f[0]; break;
        case 'q': f0[i] = r.f[0]; f1[i] = r.f[1]; break;
        case 'b': mxGetLogicals(o0)[i] = r.b != 0; break;
        case 'u': p0[i] = (double)r.u; break;
        case 'w': p0[i] = (double)r.w; break;
        case 's':
            if (ci) mxSetCell(o0, i, mxCreateString(r.buf));
            else o0 = mxCreateString(r.buf);
            mxFree(r.buf);
            break;
        default: break;
        }
    }
    (void)as_cell;
    plhs[0] = o0;
    if ((e->out == 'p' || e->out == 'q') && nlhs > 1) plhs[1] = o1;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    mex_main(nlhs, plhs, nrhs, prhs);
}
'''


def gateway(protos):
    out = [C_HEAD % GEN_NOTE.replace("%", "%%")]
    out.append("static const entry_t table[] = {")
    cases = []
    for idx, (name, params) in enumerate(protos):
        kinds, kind_out = classify(name, params)
        out.append(f'    {{"{name}", "{kinds}", \'{kind_out}\'}},')
        cases.append(f"    case {idx}: return {call_expr(name, kinds, kind_out)};")
    out.append("};\n")
    out.append("static int invoke(int idx, const args_t *a, res_t *r, rm_constants_detail *det)\n{")
    out.append("    (void)a;\n    (void)r;\n    switch (idx) {")
    out += cases
    out.append("    default: return RM_CONSTANTS_INTERNAL;\n    }\n}")
    return "\n".join(out).replace("static void element(", "static void element(") + C_TAIL


def m_file(name, meta):
    summary, ins, outs, example, result = meta
    args = ", ".join(n for n, _ in ins)
    lhs = "[v, s]" if name in ("measured", "measured_in", "measured_in_f32") else "r"
    upper = name.upper()
    lines = [f"function {lhs} = {name}({args})",
             f"% {upper}  {summary}",
             "%"]
    sig = f"{lhs} = ricemath.constants.{name}({args})".replace("[v, s]", "[v, s]")
    lines += [f"%   {sig}", "%", "% Inputs:"]
    lines += [f"%   {n} - {d}" for n, d in ins] or ["%   none"]
    lines += ["% Outputs:", f"%   {outs}", "% Errors:"]
    lines += [f"%   {ERRORS}"]
    lines += ["% Example:", f"%   {example}", f"%   % ans = {result}", "%", f"% {GEN_NOTE}"]
    call = ", ".join(["'" + name + "'"] + [n for n, _ in ins])
    lines += [f"    {lhs} = ricemath_constants_mex({call});", "end", ""]
    return "\n".join(lines)


def outputs():
    protos = prototypes()
    files = {"ricemath_constants_mex.c": gateway(protos)}
    names = {n for n, _ in protos}
    for name, meta in META.items():
        if name not in names:
            raise SystemExit(f"gen_matlab: {name} is not in the C header")
        files[f"+ricemath/+constants/{name}.m"] = m_file(name, meta)
    return files


def main():
    args = sys.argv[1:]
    files = outputs()
    if "--check" in args:
        bad = [p for p, t in files.items() if not (ROOT / "matlab" / p).is_file() or (ROOT / "matlab" / p).read_text() != t]
        if bad:
            raise SystemExit("gen_matlab: out of date (run tools/gen_matlab.py): " + ", ".join(bad))
        print(f"gen_matlab: {len(files)} files are current")
        return
    dest = Path(args[args.index("--out") + 1]) if "--out" in args else ROOT / "matlab"
    for p, t in files.items():
        target = dest / p
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(t)


if __name__ == "__main__":
    main()
