/* Smoke test of the C API: calls each function once and checks the result. C99, no other library. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_constants.h"

static int failures = 0;

#define CHECK(cond)                                            \
    do {                                                       \
        if (!(cond)) {                                         \
            printf("FAIL line %d: %s\n", __LINE__, #cond);     \
            failures++;                                        \
        }                                                      \
    } while (0)

struct named {
    const char *name;
    int32_t (*plain)(double *, rm_constants_detail *);
    int32_t (*with)(double *, double *, rm_constants_detail *);
};

static const struct named NAMED[] = {
    { "speed_of_light", rm_constants_speed_of_light, rm_constants_speed_of_light_u },
    { "planck", rm_constants_planck, rm_constants_planck_u },
    { "reduced_planck", rm_constants_reduced_planck, rm_constants_reduced_planck_u },
    { "elementary_charge", rm_constants_elementary_charge, rm_constants_elementary_charge_u },
    { "boltzmann", rm_constants_boltzmann, rm_constants_boltzmann_u },
    { "avogadro", rm_constants_avogadro, rm_constants_avogadro_u },
    { "gas_constant", rm_constants_gas_constant, rm_constants_gas_constant_u },
    { "gravitation", rm_constants_gravitation, rm_constants_gravitation_u },
    { "electron_mass", rm_constants_electron_mass, rm_constants_electron_mass_u },
    { "proton_mass", rm_constants_proton_mass, rm_constants_proton_mass_u },
    { "neutron_mass", rm_constants_neutron_mass, rm_constants_neutron_mass_u },
    { "atomic_mass_constant", rm_constants_atomic_mass_constant, rm_constants_atomic_mass_constant_u },
    { "fine_structure", rm_constants_fine_structure, rm_constants_fine_structure_u },
    { "vacuum_permittivity", rm_constants_vacuum_permittivity, rm_constants_vacuum_permittivity_u },
    { "vacuum_permeability", rm_constants_vacuum_permeability, rm_constants_vacuum_permeability_u },
    { "stefan_boltzmann", rm_constants_stefan_boltzmann, rm_constants_stefan_boltzmann_u },
    { "rydberg", rm_constants_rydberg, rm_constants_rydberg_u },
    { "bohr_radius", rm_constants_bohr_radius, rm_constants_bohr_radius_u },
    { "bohr_magneton", rm_constants_bohr_magneton, rm_constants_bohr_magneton_u },
    { "faraday", rm_constants_faraday, rm_constants_faraday_u },
};

int main(void) {
    rm_constants_detail d;
    uint32_t c = 0, found = 0, list[300], hits[8];
    double v = 0.0, u = 0.0, r = 0.0, sd = 0.0, sigma = 0.0;
    int32_t x = -1;
    size_t needed = 0, count = 0, i;
    uint16_t year = 0, years[3];
    char buf[64];
    const char *key = "speed_of_light";

    memset(&d, 0, sizeof d);
    CHECK(rm_constants_from_key(key, strlen(key), &c, NULL) == RM_CONSTANTS_OK);
    CHECK(rm_constants_value(c, &v, NULL) == 0 && v == 299792458.0);
    CHECK(rm_constants_uncertainty(c, &u, &d) == 0 && u == 0.0);
    CHECK(rm_constants_relative_uncertainty(c, &r, &d) == 0 && r == 0.0);
    CHECK(rm_constants_is_exact(c, &x, &d) == 0 && x == 1);
    CHECK(rm_constants_measured(c, &v, &sd, &d) == 0 && v == 299792458.0 && sd == 0.0);
    CHECK(rm_constants_unit(c, buf, sizeof buf, &needed, &d) == 0 && strcmp(buf, "m s-1") == 0 && needed == 6);
    CHECK(rm_constants_name(c, buf, sizeof buf, &needed, &d) == 0 && strcmp(buf, "speed of light in vacuum") == 0);
    CHECK(rm_constants_key(c, buf, sizeof buf, &needed, &d) == 0 && strcmp(buf, key) == 0);
    CHECK(rm_constants_find("k_B", 3, &found, &d) == 0);
    CHECK(rm_constants_search("neutron", 7, hits, 8, &count, &d) == 0 && count >= 1 && count <= 8);
    CHECK(rm_constants_list(list, 300, &count, &d) == 0 && count == 226 && list[5] == 5);
    CHECK(rm_constants_codata_year(&year, &d) == 0 && year == 2022);
    CHECK(rm_constants_years(years, 3, &count, &d) == 0 && count == 3 && years[0] == 2010 && years[2] == 2022);
    CHECK(rm_constants_from_key("planck", 6, &c, &d) == 0);
    CHECK(rm_constants_value_in(c, 2014, &v, &d) == 0 && fabs(v - 6.62607004e-34) < 1e-41);
    CHECK(rm_constants_measured_in(c, 2014, &v, &sd, &d) == 0 && sd > 0.0);
    CHECK(rm_constants_is_exact_in(c, 2014, &x, &d) == 0 && x == 0);
    CHECK(rm_constants_is_exact_in(c, 2022, &x, &d) == 0 && x == 1);
    CHECK(rm_constants_change_in_sigma(c, 2010, 2014, &sigma, &d) == 0 && isfinite(sigma));

    CHECK(sizeof NAMED / sizeof NAMED[0] == 20);
    for (i = 0; i < sizeof NAMED / sizeof NAMED[0]; i++) {
        double a = 0.0, b = 0.0, e = 0.0;
        CHECK(NAMED[i].plain(&a, &d) == 0);
        CHECK(NAMED[i].with(&b, &e, NULL) == 0 && a == b);
    }

    /* Errors: the status, the detail, and the outputs stay as they are. */
    v = 7.0;
    CHECK(rm_constants_value(9999, &v, &d) == RM_CONSTANTS_INVALID_INPUT && v == 7.0 && strcmp(d.argument, "c") == 0);
    CHECK(rm_constants_value(0, NULL, &d) == RM_CONSTANTS_NULL_POINTER && strcmp(d.argument, "out") == 0);
    CHECK(rm_constants_value_in(0, 2018, &v, &d) == RM_CONSTANTS_INVALID_INPUT && v == 7.0);
    CHECK(rm_constants_key(0, buf, 2, &needed, &d) == RM_CONSTANTS_LENGTH && needed > 2);

    if (failures == 0) {
        printf("smoke: ok\n");
        return 0;
    }
    return 1;
}
