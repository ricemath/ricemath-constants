/* .Call wrappers over the C library of capi/. No wrapper stops R: a status is returned as data. */
#include <R.h>
#include <Rinternals.h>
#include <math.h>
#include <string.h>
#include "ricemath_constants.h"

static const char *const KINDS[] = {"ok", "invalid_input", "length", "overflow", "null_pointer", "internal"};

/* Result list: status, kind, argument, reason, value. */
static SEXP make(int32_t st, const rm_constants_detail *d, SEXP value) {
    SEXP out = PROTECT(allocVector(VECSXP, 5));
    SET_VECTOR_ELT(out, 0, ScalarInteger(st));
    SET_VECTOR_ELT(out, 1, mkString(st >= 0 && st <= 5 ? KINDS[st] : "internal"));
    SET_VECTOR_ELT(out, 2, mkString(st ? d->argument : ""));
    SET_VECTOR_ELT(out, 3, mkString(st ? d->reason : ""));
    SET_VECTOR_ELT(out, 4, value);
    UNPROTECT(1);
    return out;
}

static int to_u32(SEXP x, uint32_t *out) {
    double v = asReal(x);
    if (!(v >= 0.0 && v <= 4294967295.0) || v != floor(v)) return 0;
    *out = (uint32_t)v;
    return 1;
}

static int to_u16(SEXP x, uint16_t *out) {
    double v = asReal(x);
    if (!(v >= 0.0 && v <= 65535.0) || v != floor(v)) return 0;
    *out = (uint16_t)v;
    return 1;
}

static SEXP bad(const char *arg, const char *why) {
    rm_constants_detail d;
    memset(&d, 0, sizeof d);
    strncpy(d.argument, arg, RM_CONSTANTS_ARGUMENT_SIZE - 1);
    strncpy(d.reason, why, RM_CONSTANTS_REASON_SIZE - 1);
    return make(RM_CONSTANTS_INVALID_INPUT, &d, R_NilValue);
}

static SEXP num(int32_t st, const rm_constants_detail *d, double v) {
    return make(st, d, st ? R_NilValue : ScalarReal(v));
}

static SEXP pair(int32_t st, const rm_constants_detail *d, double a, double b) {
    if (st) return make(st, d, R_NilValue);
    SEXP v = PROTECT(allocVector(REALSXP, 2));
    REAL(v)[0] = a;
    REAL(v)[1] = b;
    SEXP out = make(st, d, v);
    UNPROTECT(1);
    return out;
}

/* which: 0 value, 1 uncertainty, 2 relative uncertainty, 3 is_exact (as 0 or 1), 4 measured */
SEXP rmr_get(SEXP which, SEXP cs) {
    rm_constants_detail d;
    uint32_t c;
    double a = 0, b = 0;
    int32_t e = 0, st;
    if (!to_u32(cs, &c)) return bad("c", "the constant is not a whole number in range");
    switch (asInteger(which)) {
    case 0: st = rm_constants_value(c, &a, &d); return num(st, &d, a);
    case 1: st = rm_constants_uncertainty(c, &a, &d); return num(st, &d, a);
    case 2: st = rm_constants_relative_uncertainty(c, &a, &d); return num(st, &d, a);
    case 3: st = rm_constants_is_exact(c, &e, &d); return num(st, &d, (double)e);
    default: st = rm_constants_measured(c, &a, &b, &d); return pair(st, &d, a, b);
    }
}

/* which: 0 value_in, 1 measured_in, 2 is_exact_in */
SEXP rmr_get_in(SEXP which, SEXP cs, SEXP ys) {
    rm_constants_detail d;
    uint32_t c;
    uint16_t y;
    double a = 0, b = 0;
    int32_t e = 0, st;
    if (!to_u32(cs, &c)) return bad("c", "the constant is not a whole number in range");
    if (!to_u16(ys, &y)) return bad("year", "the year is not a whole number in range");
    switch (asInteger(which)) {
    case 0: st = rm_constants_value_in(c, y, &a, &d); return num(st, &d, a);
    case 1: st = rm_constants_measured_in(c, y, &a, &b, &d); return pair(st, &d, a, b);
    default: st = rm_constants_is_exact_in(c, y, &e, &d); return num(st, &d, (double)e);
    }
}

SEXP rmr_change(SEXP cs, SEXP fs, SEXP ts) {
    rm_constants_detail d;
    uint32_t c;
    uint16_t f, t;
    double a = 0;
    if (!to_u32(cs, &c)) return bad("c", "the constant is not a whole number in range");
    if (!to_u16(fs, &f)) return bad("from_year", "the year is not a whole number in range");
    if (!to_u16(ts, &t)) return bad("to_year", "the year is not a whole number in range");
    int32_t st = rm_constants_change_in_sigma(c, f, t, &a, &d);
    return num(st, &d, a);
}

/* which: 0 unit, 1 name, 2 key */
SEXP rmr_text(SEXP which, SEXP cs) {
    rm_constants_detail d;
    uint32_t c;
    char buf[512];
    size_t needed = 0;
    int32_t st;
    if (!to_u32(cs, &c)) return bad("c", "the constant is not a whole number in range");
    switch (asInteger(which)) {
    case 0: st = rm_constants_unit(c, buf, sizeof buf, &needed, &d); break;
    case 1: st = rm_constants_name(c, buf, sizeof buf, &needed, &d); break;
    default: st = rm_constants_key(c, buf, sizeof buf, &needed, &d); break;
    }
    if (st) return make(st, &d, R_NilValue);
    return make(st, &d, ScalarString(mkChar(buf)));
}

/* which: 0 find, 1 from_key. The text is bytes of a character string. */
SEXP rmr_lookup(SEXP which, SEXP text) {
    rm_constants_detail d;
    uint32_t out = 0;
    if (TYPEOF(text) != STRSXP || LENGTH(text) != 1 || STRING_ELT(text, 0) == NA_STRING)
        return bad("text", "the text is not one character string");
    const char *p = CHAR(STRING_ELT(text, 0));
    size_t n = strlen(p);
    int32_t st = asInteger(which) == 0 ? rm_constants_find(p, n, &out, &d)
                                       : rm_constants_from_key(p, n, &out, &d);
    return num(st, &d, (double)out);
}

SEXP rmr_search(SEXP text) {
    rm_constants_detail d;
    size_t count = 0;
    if (TYPEOF(text) != STRSXP || LENGTH(text) != 1 || STRING_ELT(text, 0) == NA_STRING)
        return bad("text", "the text is not one character string");
    const char *p = CHAR(STRING_ELT(text, 0));
    size_t n = strlen(p);
    uint32_t all[1024];
    int32_t st = rm_constants_search(p, n, all, 1024, &count, &d);
    if (st) return make(st, &d, R_NilValue);
    if (count > 1024) count = 1024;
    SEXP v = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    for (size_t i = 0; i < count; i++) REAL(v)[i] = (double)all[i];
    SEXP out = make(st, &d, v);
    UNPROTECT(1);
    return out;
}

SEXP rmr_list(void) {
    rm_constants_detail d;
    size_t count = 0;
    uint32_t all[1024];
    int32_t st = rm_constants_list(all, 1024, &count, &d);
    if (st) return make(st, &d, R_NilValue);
    SEXP v = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    for (size_t i = 0; i < count; i++) REAL(v)[i] = (double)all[i];
    SEXP out = make(st, &d, v);
    UNPROTECT(1);
    return out;
}

SEXP rmr_codata_year(void) {
    rm_constants_detail d;
    uint16_t y = 0;
    int32_t st = rm_constants_codata_year(&y, &d);
    return num(st, &d, (double)y);
}

SEXP rmr_years(void) {
    rm_constants_detail d;
    size_t count = 0;
    uint16_t ys[64];
    int32_t st = rm_constants_years(ys, 64, &count, &d);
    if (st) return make(st, &d, R_NilValue);
    SEXP v = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    for (size_t i = 0; i < count; i++) REAL(v)[i] = (double)ys[i];
    SEXP out = make(st, &d, v);
    UNPROTECT(1);
    return out;
}

/* Named constants: which 0 to 19 in the order of the header; kind 0 value, 1 value and deviation. */
typedef int32_t (*one_fn)(double *, rm_constants_detail *);
typedef int32_t (*two_fn)(double *, double *, rm_constants_detail *);
static const one_fn ONE[] = {
    rm_constants_speed_of_light,
    rm_constants_planck,
    rm_constants_reduced_planck,
    rm_constants_elementary_charge,
    rm_constants_boltzmann,
    rm_constants_avogadro,
    rm_constants_gas_constant,
    rm_constants_gravitation,
    rm_constants_electron_mass,
    rm_constants_proton_mass,
    rm_constants_neutron_mass,
    rm_constants_atomic_mass_constant,
    rm_constants_fine_structure,
    rm_constants_vacuum_permittivity,
    rm_constants_vacuum_permeability,
    rm_constants_stefan_boltzmann,
    rm_constants_rydberg,
    rm_constants_bohr_radius,
    rm_constants_bohr_magneton,
    rm_constants_faraday
};
static const two_fn TWO[] = {
    rm_constants_speed_of_light_u,
    rm_constants_planck_u,
    rm_constants_reduced_planck_u,
    rm_constants_elementary_charge_u,
    rm_constants_boltzmann_u,
    rm_constants_avogadro_u,
    rm_constants_gas_constant_u,
    rm_constants_gravitation_u,
    rm_constants_electron_mass_u,
    rm_constants_proton_mass_u,
    rm_constants_neutron_mass_u,
    rm_constants_atomic_mass_constant_u,
    rm_constants_fine_structure_u,
    rm_constants_vacuum_permittivity_u,
    rm_constants_vacuum_permeability_u,
    rm_constants_stefan_boltzmann_u,
    rm_constants_rydberg_u,
    rm_constants_bohr_radius_u,
    rm_constants_bohr_magneton_u,
    rm_constants_faraday_u
};

SEXP rmr_named(SEXP which, SEXP kind) {
    rm_constants_detail d;
    int w = asInteger(which);
    double a = 0, b = 0;
    if (w < 0 || w >= 20) return bad("which", "no such named constant");
    if (asInteger(kind) == 0) {
        int32_t st = ONE[w](&a, &d);
        return num(st, &d, a);
    }
    int32_t st = TWO[w](&a, &b, &d);
    return pair(st, &d, a, b);
}

#include <R_ext/Rdynload.h>
static const R_CallMethodDef CALLS[] = {
    {"rmr_get", (DL_FUNC)&rmr_get, 2},       {"rmr_get_in", (DL_FUNC)&rmr_get_in, 3},
    {"rmr_change", (DL_FUNC)&rmr_change, 3}, {"rmr_text", (DL_FUNC)&rmr_text, 2},
    {"rmr_lookup", (DL_FUNC)&rmr_lookup, 2}, {"rmr_search", (DL_FUNC)&rmr_search, 1},
    {"rmr_list", (DL_FUNC)&rmr_list, 0},     {"rmr_codata_year", (DL_FUNC)&rmr_codata_year, 0},
    {"rmr_years", (DL_FUNC)&rmr_years, 0},   {"rmr_named", (DL_FUNC)&rmr_named, 2},
    {NULL, NULL, 0}};

void R_init_ricemathconstants(DllInfo *dll) {
    R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
