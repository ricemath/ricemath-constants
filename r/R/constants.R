# R functions over the .Call wrappers of src/wrappers.c.
# A constant `c` is a whole number (index) or a text (key, symbol or name).

rm_error <- function(res) {
  stop(structure(
    class = c("ricemath_error", "error", "condition"),
    list(message = sprintf("%s: %s (%s)", res[[3]], res[[4]], res[[2]]),
         call = NULL, kind = res[[2]], argument = res[[3]], reason = res[[4]])
  ))
}

rm_check <- function(res) {
  if (res[[1]] != 0L) rm_error(res)
  res[[5]]
}

rm_index <- function(c) {
  if (is.character(c)) {
    return(rm_check(.Call(rmr_lookup, 0L, c)))
  }
  if (!is.numeric(c) || length(c) != 1L) {
    rm_error(list(1L, "invalid_input", "c", "the constant is not one number or one text"))
  }
  c
}

rm_year <- function(year) {
  if (!is.numeric(year) || length(year) != 1L) {
    rm_error(list(1L, "invalid_input", "year", "the year is not one number"))
  }
  year
}

rm_measured <- function(v) c(value = v[[1]], std_dev = v[[2]])

#' @export
value <- function(c) rm_check(.Call(rmr_get, 0L, rm_index(c)))
#' @export
uncertainty <- function(c) rm_check(.Call(rmr_get, 1L, rm_index(c)))
#' @export
relative_uncertainty <- function(c) rm_check(.Call(rmr_get, 2L, rm_index(c)))
#' @export
is_exact <- function(c) rm_check(.Call(rmr_get, 3L, rm_index(c))) == 1
#' @export
measured <- function(c) rm_measured(rm_check(.Call(rmr_get, 4L, rm_index(c))))
#' @export
unit <- function(c) rm_check(.Call(rmr_text, 0L, rm_index(c)))
#' @export
name <- function(c) rm_check(.Call(rmr_text, 1L, rm_index(c)))
#' @export
key <- function(c) rm_check(.Call(rmr_text, 2L, rm_index(c)))
#' @export
find <- function(text) rm_check(.Call(rmr_lookup, 0L, text))
#' @export
from_key <- function(key_text) rm_check(.Call(rmr_lookup, 1L, key_text))
#' @export
search <- function(text) rm_check(.Call(rmr_search, text))
#' @export
list_constants <- function() rm_check(.Call(rmr_list))
#' @export
codata_year <- function() rm_check(.Call(rmr_codata_year))
#' @export
years <- function() rm_check(.Call(rmr_years))
#' @export
value_in <- function(c, year) rm_check(.Call(rmr_get_in, 0L, rm_index(c), rm_year(year)))
#' @export
measured_in <- function(c, year) rm_measured(rm_check(.Call(rmr_get_in, 1L, rm_index(c), rm_year(year))))
#' @export
is_exact_in <- function(c, year) rm_check(.Call(rmr_get_in, 2L, rm_index(c), rm_year(year))) == 1
#' @export
change_in_sigma <- function(c, from_year, to_year) {
  rm_check(.Call(rmr_change, rm_index(c), rm_year(from_year), rm_year(to_year)))
}

#' @export
speed_of_light <- function() rm_check(.Call(rmr_named, 0L, 0L))
#' @export
speed_of_light_u <- function() rm_measured(rm_check(.Call(rmr_named, 0L, 1L)))
#' @export
planck <- function() rm_check(.Call(rmr_named, 1L, 0L))
#' @export
planck_u <- function() rm_measured(rm_check(.Call(rmr_named, 1L, 1L)))
#' @export
reduced_planck <- function() rm_check(.Call(rmr_named, 2L, 0L))
#' @export
reduced_planck_u <- function() rm_measured(rm_check(.Call(rmr_named, 2L, 1L)))
#' @export
elementary_charge <- function() rm_check(.Call(rmr_named, 3L, 0L))
#' @export
elementary_charge_u <- function() rm_measured(rm_check(.Call(rmr_named, 3L, 1L)))
#' @export
boltzmann <- function() rm_check(.Call(rmr_named, 4L, 0L))
#' @export
boltzmann_u <- function() rm_measured(rm_check(.Call(rmr_named, 4L, 1L)))
#' @export
avogadro <- function() rm_check(.Call(rmr_named, 5L, 0L))
#' @export
avogadro_u <- function() rm_measured(rm_check(.Call(rmr_named, 5L, 1L)))
#' @export
gas_constant <- function() rm_check(.Call(rmr_named, 6L, 0L))
#' @export
gas_constant_u <- function() rm_measured(rm_check(.Call(rmr_named, 6L, 1L)))
#' @export
gravitation <- function() rm_check(.Call(rmr_named, 7L, 0L))
#' @export
gravitation_u <- function() rm_measured(rm_check(.Call(rmr_named, 7L, 1L)))
#' @export
electron_mass <- function() rm_check(.Call(rmr_named, 8L, 0L))
#' @export
electron_mass_u <- function() rm_measured(rm_check(.Call(rmr_named, 8L, 1L)))
#' @export
proton_mass <- function() rm_check(.Call(rmr_named, 9L, 0L))
#' @export
proton_mass_u <- function() rm_measured(rm_check(.Call(rmr_named, 9L, 1L)))
#' @export
neutron_mass <- function() rm_check(.Call(rmr_named, 10L, 0L))
#' @export
neutron_mass_u <- function() rm_measured(rm_check(.Call(rmr_named, 10L, 1L)))
#' @export
atomic_mass_constant <- function() rm_check(.Call(rmr_named, 11L, 0L))
#' @export
atomic_mass_constant_u <- function() rm_measured(rm_check(.Call(rmr_named, 11L, 1L)))
#' @export
fine_structure <- function() rm_check(.Call(rmr_named, 12L, 0L))
#' @export
fine_structure_u <- function() rm_measured(rm_check(.Call(rmr_named, 12L, 1L)))
#' @export
vacuum_permittivity <- function() rm_check(.Call(rmr_named, 13L, 0L))
#' @export
vacuum_permittivity_u <- function() rm_measured(rm_check(.Call(rmr_named, 13L, 1L)))
#' @export
vacuum_permeability <- function() rm_check(.Call(rmr_named, 14L, 0L))
#' @export
vacuum_permeability_u <- function() rm_measured(rm_check(.Call(rmr_named, 14L, 1L)))
#' @export
stefan_boltzmann <- function() rm_check(.Call(rmr_named, 15L, 0L))
#' @export
stefan_boltzmann_u <- function() rm_measured(rm_check(.Call(rmr_named, 15L, 1L)))
#' @export
rydberg <- function() rm_check(.Call(rmr_named, 16L, 0L))
#' @export
rydberg_u <- function() rm_measured(rm_check(.Call(rmr_named, 16L, 1L)))
#' @export
bohr_radius <- function() rm_check(.Call(rmr_named, 17L, 0L))
#' @export
bohr_radius_u <- function() rm_measured(rm_check(.Call(rmr_named, 17L, 1L)))
#' @export
bohr_magneton <- function() rm_check(.Call(rmr_named, 18L, 0L))
#' @export
bohr_magneton_u <- function() rm_measured(rm_check(.Call(rmr_named, 18L, 1L)))
#' @export
faraday <- function() rm_check(.Call(rmr_named, 19L, 0L))
#' @export
faraday_u <- function() rm_measured(rm_check(.Call(rmr_named, 19L, 1L)))
