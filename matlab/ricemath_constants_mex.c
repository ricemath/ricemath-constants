/* ricemath_constants_mex.c: MEX gateway of the MATLAB and Octave package over the C library.
 * Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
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
    mexErrMsgIdAndTxt(kind_id(kind), "%s: %s", argument, reason);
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


static const entry_t table[] = {
    {"value", "C", 'd'},
    {"uncertainty", "C", 'd'},
    {"relative_uncertainty", "C", 'd'},
    {"is_exact", "C", 'b'},
    {"measured", "C", 'p'},
    {"unit", "C", 's'},
    {"name", "C", 's'},
    {"key", "C", 's'},
    {"find", "T", 'u'},
    {"from_key", "T", 'u'},
    {"search", "T", 'l'},
    {"list", "", 'l'},
    {"codata_year", "", 'w'},
    {"years", "", 'y'},
    {"value_in", "CY", 'd'},
    {"measured_in", "CY", 'p'},
    {"is_exact_in", "CY", 'b'},
    {"change_in_sigma", "CYY", 'd'},
    {"speed_of_light_f32", "", 'f'},
    {"planck_f32", "", 'f'},
    {"reduced_planck_f32", "", 'f'},
    {"elementary_charge_f32", "", 'f'},
    {"boltzmann_f32", "", 'f'},
    {"avogadro_f32", "", 'f'},
    {"gas_constant_f32", "", 'f'},
    {"gravitation_f32", "", 'f'},
    {"electron_mass_f32", "", 'f'},
    {"proton_mass_f32", "", 'f'},
    {"neutron_mass_f32", "", 'f'},
    {"atomic_mass_constant_f32", "", 'f'},
    {"fine_structure_f32", "", 'f'},
    {"vacuum_permittivity_f32", "", 'f'},
    {"vacuum_permeability_f32", "", 'f'},
    {"stefan_boltzmann_f32", "", 'f'},
    {"rydberg_f32", "", 'f'},
    {"bohr_radius_f32", "", 'f'},
    {"bohr_magneton_f32", "", 'f'},
    {"faraday_f32", "", 'f'},
    {"value_in_f32", "CY", 'f'},
    {"measured_in_f32", "CY", 'q'},
    {"change_in_sigma_f32", "CYY", 'f'},
    {"speed_of_light", "", 'd'},
    {"speed_of_light_u", "", 'p'},
    {"planck", "", 'd'},
    {"planck_u", "", 'p'},
    {"reduced_planck", "", 'd'},
    {"reduced_planck_u", "", 'p'},
    {"elementary_charge", "", 'd'},
    {"elementary_charge_u", "", 'p'},
    {"boltzmann", "", 'd'},
    {"boltzmann_u", "", 'p'},
    {"avogadro", "", 'd'},
    {"avogadro_u", "", 'p'},
    {"gas_constant", "", 'd'},
    {"gas_constant_u", "", 'p'},
    {"gravitation", "", 'd'},
    {"gravitation_u", "", 'p'},
    {"electron_mass", "", 'd'},
    {"electron_mass_u", "", 'p'},
    {"proton_mass", "", 'd'},
    {"proton_mass_u", "", 'p'},
    {"neutron_mass", "", 'd'},
    {"neutron_mass_u", "", 'p'},
    {"atomic_mass_constant", "", 'd'},
    {"atomic_mass_constant_u", "", 'p'},
    {"fine_structure", "", 'd'},
    {"fine_structure_u", "", 'p'},
    {"vacuum_permittivity", "", 'd'},
    {"vacuum_permittivity_u", "", 'p'},
    {"vacuum_permeability", "", 'd'},
    {"vacuum_permeability_u", "", 'p'},
    {"stefan_boltzmann", "", 'd'},
    {"stefan_boltzmann_u", "", 'p'},
    {"rydberg", "", 'd'},
    {"rydberg_u", "", 'p'},
    {"bohr_radius", "", 'd'},
    {"bohr_radius_u", "", 'p'},
    {"bohr_magneton", "", 'd'},
    {"bohr_magneton_u", "", 'p'},
    {"faraday", "", 'd'},
    {"faraday_u", "", 'p'},
};

static int invoke(int idx, const args_t *a, res_t *r, rm_constants_detail *det)
{
    (void)a;
    (void)r;
    switch (idx) {
    case 0: return rm_constants_value(a->c, &r->d[0], det);
    case 1: return rm_constants_uncertainty(a->c, &r->d[0], det);
    case 2: return rm_constants_relative_uncertainty(a->c, &r->d[0], det);
    case 3: return rm_constants_is_exact(a->c, &r->b, det);
    case 4: return rm_constants_measured(a->c, &r->d[0], &r->d[1], det);
    case 5: return rm_constants_unit(a->c, r->buf, r->buflen, &r->needed, det);
    case 6: return rm_constants_name(a->c, r->buf, r->buflen, &r->needed, det);
    case 7: return rm_constants_key(a->c, r->buf, r->buflen, &r->needed, det);
    case 8: return rm_constants_find(a->t, a->tl, &r->u, det);
    case 9: return rm_constants_from_key(a->t, a->tl, &r->u, det);
    case 10: return rm_constants_search(a->t, a->tl, r->v32, r->vlen, &r->count, det);
    case 11: return rm_constants_list(r->v32, r->vlen, &r->count, det);
    case 12: return rm_constants_codata_year(&r->w, det);
    case 13: return rm_constants_years(r->v16, r->vlen, &r->count, det);
    case 14: return rm_constants_value_in(a->c, a->y[0], &r->d[0], det);
    case 15: return rm_constants_measured_in(a->c, a->y[0], &r->d[0], &r->d[1], det);
    case 16: return rm_constants_is_exact_in(a->c, a->y[0], &r->b, det);
    case 17: return rm_constants_change_in_sigma(a->c, a->y[0], a->y[1], &r->d[0], det);
    case 18: return rm_constants_speed_of_light_f32(&r->f[0], det);
    case 19: return rm_constants_planck_f32(&r->f[0], det);
    case 20: return rm_constants_reduced_planck_f32(&r->f[0], det);
    case 21: return rm_constants_elementary_charge_f32(&r->f[0], det);
    case 22: return rm_constants_boltzmann_f32(&r->f[0], det);
    case 23: return rm_constants_avogadro_f32(&r->f[0], det);
    case 24: return rm_constants_gas_constant_f32(&r->f[0], det);
    case 25: return rm_constants_gravitation_f32(&r->f[0], det);
    case 26: return rm_constants_electron_mass_f32(&r->f[0], det);
    case 27: return rm_constants_proton_mass_f32(&r->f[0], det);
    case 28: return rm_constants_neutron_mass_f32(&r->f[0], det);
    case 29: return rm_constants_atomic_mass_constant_f32(&r->f[0], det);
    case 30: return rm_constants_fine_structure_f32(&r->f[0], det);
    case 31: return rm_constants_vacuum_permittivity_f32(&r->f[0], det);
    case 32: return rm_constants_vacuum_permeability_f32(&r->f[0], det);
    case 33: return rm_constants_stefan_boltzmann_f32(&r->f[0], det);
    case 34: return rm_constants_rydberg_f32(&r->f[0], det);
    case 35: return rm_constants_bohr_radius_f32(&r->f[0], det);
    case 36: return rm_constants_bohr_magneton_f32(&r->f[0], det);
    case 37: return rm_constants_faraday_f32(&r->f[0], det);
    case 38: return rm_constants_value_in_f32(a->c, a->y[0], &r->f[0], det);
    case 39: return rm_constants_measured_in_f32(a->c, a->y[0], &r->f[0], &r->f[1], det);
    case 40: return rm_constants_change_in_sigma_f32(a->c, a->y[0], a->y[1], &r->f[0], det);
    case 41: return rm_constants_speed_of_light(&r->d[0], det);
    case 42: return rm_constants_speed_of_light_u(&r->d[0], &r->d[1], det);
    case 43: return rm_constants_planck(&r->d[0], det);
    case 44: return rm_constants_planck_u(&r->d[0], &r->d[1], det);
    case 45: return rm_constants_reduced_planck(&r->d[0], det);
    case 46: return rm_constants_reduced_planck_u(&r->d[0], &r->d[1], det);
    case 47: return rm_constants_elementary_charge(&r->d[0], det);
    case 48: return rm_constants_elementary_charge_u(&r->d[0], &r->d[1], det);
    case 49: return rm_constants_boltzmann(&r->d[0], det);
    case 50: return rm_constants_boltzmann_u(&r->d[0], &r->d[1], det);
    case 51: return rm_constants_avogadro(&r->d[0], det);
    case 52: return rm_constants_avogadro_u(&r->d[0], &r->d[1], det);
    case 53: return rm_constants_gas_constant(&r->d[0], det);
    case 54: return rm_constants_gas_constant_u(&r->d[0], &r->d[1], det);
    case 55: return rm_constants_gravitation(&r->d[0], det);
    case 56: return rm_constants_gravitation_u(&r->d[0], &r->d[1], det);
    case 57: return rm_constants_electron_mass(&r->d[0], det);
    case 58: return rm_constants_electron_mass_u(&r->d[0], &r->d[1], det);
    case 59: return rm_constants_proton_mass(&r->d[0], det);
    case 60: return rm_constants_proton_mass_u(&r->d[0], &r->d[1], det);
    case 61: return rm_constants_neutron_mass(&r->d[0], det);
    case 62: return rm_constants_neutron_mass_u(&r->d[0], &r->d[1], det);
    case 63: return rm_constants_atomic_mass_constant(&r->d[0], det);
    case 64: return rm_constants_atomic_mass_constant_u(&r->d[0], &r->d[1], det);
    case 65: return rm_constants_fine_structure(&r->d[0], det);
    case 66: return rm_constants_fine_structure_u(&r->d[0], &r->d[1], det);
    case 67: return rm_constants_vacuum_permittivity(&r->d[0], det);
    case 68: return rm_constants_vacuum_permittivity_u(&r->d[0], &r->d[1], det);
    case 69: return rm_constants_vacuum_permeability(&r->d[0], det);
    case 70: return rm_constants_vacuum_permeability_u(&r->d[0], &r->d[1], det);
    case 71: return rm_constants_stefan_boltzmann(&r->d[0], det);
    case 72: return rm_constants_stefan_boltzmann_u(&r->d[0], &r->d[1], det);
    case 73: return rm_constants_rydberg(&r->d[0], det);
    case 74: return rm_constants_rydberg_u(&r->d[0], &r->d[1], det);
    case 75: return rm_constants_bohr_radius(&r->d[0], det);
    case 76: return rm_constants_bohr_radius_u(&r->d[0], &r->d[1], det);
    case 77: return rm_constants_bohr_magneton(&r->d[0], det);
    case 78: return rm_constants_bohr_magneton_u(&r->d[0], &r->d[1], det);
    case 79: return rm_constants_faraday(&r->d[0], det);
    case 80: return rm_constants_faraday_u(&r->d[0], &r->d[1], det);
    default: return RM_CONSTANTS_INTERNAL;
    }
}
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
