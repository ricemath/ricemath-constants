/* @generated ricemath_constants.h: C API of ricemath-constants. Written by tools/gen_capi.py; do not edit by hand.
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

/* The value of a constant, in the unit of `rm_constants_unit`. */
int32_t rm_constants_value(uint32_t c, double *out, rm_constants_detail *detail);

/* The standard uncertainty of a constant. It is 0 for an exact constant. */
int32_t rm_constants_uncertainty(uint32_t c, double *out, rm_constants_detail *detail);

/* The relative standard uncertainty of a constant, with no unit. */
int32_t rm_constants_relative_uncertainty(uint32_t c, double *out, rm_constants_detail *detail);

/* 1 in `out` when the constant is exact, else 0. */
int32_t rm_constants_is_exact(uint32_t c, int32_t *out, rm_constants_detail *detail);

/* The value and the standard uncertainty of a constant. */
int32_t rm_constants_measured(uint32_t c, double *value, double *std_dev, rm_constants_detail *detail);

/* The unit as text (`m s-1`; a number with no unit gives `1`). Text goes to the caller buffer. */
int32_t rm_constants_unit(uint32_t c, char *buf, size_t buf_len, size_t *needed, rm_constants_detail *detail);

/* The name of a constant in plain words. Text goes to the caller buffer. */
int32_t rm_constants_name(uint32_t c, char *buf, size_t buf_len, size_t *needed, rm_constants_detail *detail);

/* The key of a constant in snake case. Text goes to the caller buffer. */
int32_t rm_constants_key(uint32_t c, char *buf, size_t buf_len, size_t *needed, rm_constants_detail *detail);

/* Finds a constant by key, symbol or name. The text is a pointer and a length (no final 0 needed). */
int32_t rm_constants_find(const char *text_ptr, size_t text_len, uint32_t *out, rm_constants_detail *detail);

/* Finds a constant by its exact key (case-sensitive). */
int32_t rm_constants_from_key(const char *text_ptr, size_t text_len, uint32_t *out, rm_constants_detail *detail);

/* Writes the indexes of the constants that match the text into `out` and gives the count in `count`. */
/* It stops when `out` is full. An empty text matches every constant. */
int32_t rm_constants_search(const char *text_ptr, size_t text_len, uint32_t *out, size_t out_len, size_t *count, rm_constants_detail *detail);

/* Writes the indexes of all constants, in the order of the table. `count` gets the number of constants; */
/* when `out_len` is smaller, the status is LENGTH and `out` is unchanged. */
int32_t rm_constants_list(uint32_t *out, size_t out_len, size_t *count, rm_constants_detail *detail);

/* The year of the CODATA adjustment of the main table. */
int32_t rm_constants_codata_year(uint16_t *out, rm_constants_detail *detail);

/* Writes the years of the adjustments that the library has, from the oldest. `count` gets their number; */
/* when `out_len` is smaller, the status is LENGTH and `out` is unchanged. */
int32_t rm_constants_years(uint16_t *out, size_t out_len, size_t *count, rm_constants_detail *detail);

/* The value of a constant in the adjustment of `year`. */
int32_t rm_constants_value_in(uint32_t c, uint16_t year, double *out, rm_constants_detail *detail);

/* The value and the standard uncertainty of a constant in the adjustment of `year`. */
int32_t rm_constants_measured_in(uint32_t c, uint16_t year, double *value, double *std_dev, rm_constants_detail *detail);

/* 1 in `out` when the constant is exact in the adjustment of `year`, else 0. */
int32_t rm_constants_is_exact_in(uint32_t c, uint16_t year, int32_t *out, rm_constants_detail *detail);

/* The change of a constant between two adjustments, in units of the earlier standard uncertainty. */
int32_t rm_constants_change_in_sigma(uint32_t c, uint16_t from_year, uint16_t to_year, double *out, rm_constants_detail *detail);

<<<<<<< HEAD
/* Values for `c_len` constant indexes. All lengths must agree; length errors leave outputs unchanged. */
/* Failed rows get NaN; failed receives the first failing index, or `SIZE_MAX` on success. */
/* Empty inputs may be NULL. Other pointers must be aligned and valid; all input and output regions must be disjoint. */
int32_t rm_constants_value_batch(const uint32_t *c, size_t c_len, double *out, size_t out_len, size_t *failed, rm_constants_detail *detail);

/* Standard uncertainties. Memory, length and failure rules are those of `rm_constants_value_batch`. */
int32_t rm_constants_uncertainty_batch(const uint32_t *c, size_t c_len, double *out, size_t out_len, size_t *failed, rm_constants_detail *detail);

/* Relative uncertainties. Memory, length and failure rules are those of `rm_constants_value_batch`. */
int32_t rm_constants_relative_uncertainty_batch(const uint32_t *c, size_t c_len, double *out, size_t out_len, size_t *failed, rm_constants_detail *detail);

/* The year array has `c_len` elements. Adjustment values. Memory, length and failure rules are those of `rm_constants_value_batch`. */
int32_t rm_constants_value_in_batch(const uint32_t *c, size_t c_len, const uint16_t *year, double *out, size_t out_len, size_t *failed, rm_constants_detail *detail);

/* Both year arrays have `c_len` elements. Changes in standard uncertainty units. Memory, length and failure rules are those of `rm_constants_value_batch`. */
int32_t rm_constants_change_in_sigma_batch(const uint32_t *c, size_t c_len, const uint16_t *from_year, const uint16_t *to_year, double *out, size_t out_len, size_t *failed, rm_constants_detail *detail);
=======
/* The float form; outputs are unchanged on error. */
int32_t rm_constants_speed_of_light_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_planck_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_reduced_planck_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_elementary_charge_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_boltzmann_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_avogadro_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_gas_constant_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_gravitation_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_electron_mass_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_proton_mass_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_neutron_mass_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_atomic_mass_constant_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_fine_structure_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_vacuum_permittivity_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_vacuum_permeability_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_stefan_boltzmann_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_rydberg_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_bohr_radius_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_bohr_magneton_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_faraday_f32(float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_value_in_f32(uint32_t c, uint16_t year, float *out, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_measured_in_f32(uint32_t c, uint16_t year, float *value, float *std_dev, rm_constants_detail *detail);

/* The float form; outputs are unchanged on error. */
int32_t rm_constants_change_in_sigma_f32(uint32_t c, uint16_t from_year, uint16_t to_year, float *out, rm_constants_detail *detail);
>>>>>>> db88c729eab07e8d95550c59bc5d8214a28c18aa

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_speed_of_light(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_speed_of_light_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_planck(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_planck_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_reduced_planck(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_reduced_planck_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_elementary_charge(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_elementary_charge_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_boltzmann(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_boltzmann_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_avogadro(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_avogadro_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_gas_constant(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_gas_constant_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_gravitation(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_gravitation_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_electron_mass(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_electron_mass_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_proton_mass(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_proton_mass_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_neutron_mass(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_neutron_mass_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_atomic_mass_constant(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_atomic_mass_constant_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_fine_structure(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_fine_structure_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_vacuum_permittivity(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_vacuum_permittivity_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_vacuum_permeability(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_vacuum_permeability_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_stefan_boltzmann(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_stefan_boltzmann_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_rydberg(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_rydberg_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_bohr_radius(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_bohr_radius_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_bohr_magneton(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_bohr_magneton_u(double *value, double *std_dev, rm_constants_detail *detail);

/* The value of the constant of that name, as `rm_constants_value` gives it. */
int32_t rm_constants_faraday(double *out, rm_constants_detail *detail);

/* The value and standard uncertainty of the constant of that name. */
int32_t rm_constants_faraday_u(double *value, double *std_dev, rm_constants_detail *detail);

#ifdef __cplusplus
}
#endif

#endif /* RICEMATH_CONSTANTS_H */
