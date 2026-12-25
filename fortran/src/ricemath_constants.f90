! Fortran binding of the ricemath-constants C library (capi/include/ricemath_constants.h).
! Every routine ends with `status` (0 is ok) and an optional `detail`; none of them stops the program.
module ricemath_constants
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: rm_ok = 0, rm_invalid_input = 1, rm_length = 2, rm_overflow = 3, &
                                rm_null_pointer = 4, rm_internal = 5
  integer, parameter, public :: dp = c_double

  !> The detail of an error: kind, the argument that failed and the rule.
  type, public :: rm_detail
    integer :: kind = 0
    character(len=32) :: argument = ''
    character(len=96) :: reason = ''
  end type rm_detail

  type, bind(C) :: c_detail
    integer(c_int32_t) :: kind
    character(kind=c_char) :: argument(32)
    character(kind=c_char) :: reason(96)
  end type c_detail

  public :: rm_value, rm_uncertainty, rm_relative_uncertainty, rm_is_exact, rm_measured
  public :: rm_unit, rm_name, rm_key, rm_find, rm_from_key, rm_search, rm_list
  public :: rm_codata_year, rm_years, rm_value_in, rm_measured_in, rm_is_exact_in, rm_change_in_sigma
  public :: rm_speed_of_light, &
             rm_speed_of_light_u, &
             rm_planck, &
             rm_planck_u, &
             rm_reduced_planck, &
             rm_reduced_planck_u, &
             rm_elementary_charge, &
             rm_elementary_charge_u, &
             rm_boltzmann, &
             rm_boltzmann_u, &
             rm_avogadro, &
             rm_avogadro_u, &
             rm_gas_constant, &
             rm_gas_constant_u, &
             rm_gravitation, &
             rm_gravitation_u, &
             rm_electron_mass, &
             rm_electron_mass_u, &
             rm_proton_mass, &
             rm_proton_mass_u, &
             rm_neutron_mass, &
             rm_neutron_mass_u, &
             rm_atomic_mass_constant, &
             rm_atomic_mass_constant_u, &
             rm_fine_structure, &
             rm_fine_structure_u, &
             rm_vacuum_permittivity, &
             rm_vacuum_permittivity_u, &
             rm_vacuum_permeability, &
             rm_vacuum_permeability_u, &
             rm_stefan_boltzmann, &
             rm_stefan_boltzmann_u, &
             rm_rydberg, &
             rm_rydberg_u, &
             rm_bohr_radius, &
             rm_bohr_radius_u, &
             rm_bohr_magneton, &
             rm_bohr_magneton_u, &
             rm_faraday, &
             rm_faraday_u
  interface
    function c_value(c, o, d) bind(C, name='rm_constants_value') result(r)
      import
      integer(c_int32_t), value :: c
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_uncertainty(c, o, d) bind(C, name='rm_constants_uncertainty') result(r)
      import
      integer(c_int32_t), value :: c
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_relative_uncertainty(c, o, d) bind(C, name='rm_constants_relative_uncertainty') result(r)
      import
      integer(c_int32_t), value :: c
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_is_exact(c, o, d) bind(C, name='rm_constants_is_exact') result(r)
      import
      integer(c_int32_t), value :: c
      integer(c_int32_t), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_measured(c, v, s, d) bind(C, name='rm_constants_measured') result(r)
      import
      integer(c_int32_t), value :: c
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_unit(c, b, n, needed, d) bind(C, name='rm_constants_unit') result(r)
      import
      integer(c_int32_t), value :: c
      character(kind=c_char), intent(out) :: b(*)
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: needed
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_name(c, b, n, needed, d) bind(C, name='rm_constants_name') result(r)
      import
      integer(c_int32_t), value :: c
      character(kind=c_char), intent(out) :: b(*)
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: needed
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_key(c, b, n, needed, d) bind(C, name='rm_constants_key') result(r)
      import
      integer(c_int32_t), value :: c
      character(kind=c_char), intent(out) :: b(*)
      integer(c_size_t), value :: n
      integer(c_size_t), intent(out) :: needed
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_find(p, n, o, d) bind(C, name='rm_constants_find') result(r)
      import
      character(kind=c_char), intent(in) :: p(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_from_key(p, n, o, d) bind(C, name='rm_constants_from_key') result(r)
      import
      character(kind=c_char), intent(in) :: p(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_search(p, n, o, m, cnt, d) bind(C, name='rm_constants_search') result(r)
      import
      character(kind=c_char), intent(in) :: p(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(out) :: o(*)
      integer(c_size_t), value :: m
      integer(c_size_t), intent(out) :: cnt
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_list(o, m, cnt, d) bind(C, name='rm_constants_list') result(r)
      import
      integer(c_int32_t), intent(out) :: o(*)
      integer(c_size_t), value :: m
      integer(c_size_t), intent(out) :: cnt
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_codata_year(o, d) bind(C, name='rm_constants_codata_year') result(r)
      import
      integer(c_int16_t), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_years(o, m, cnt, d) bind(C, name='rm_constants_years') result(r)
      import
      integer(c_int16_t), intent(out) :: o(*)
      integer(c_size_t), value :: m
      integer(c_size_t), intent(out) :: cnt
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_value_in(c, y, o, d) bind(C, name='rm_constants_value_in') result(r)
      import
      integer(c_int32_t), value :: c
      integer(c_int16_t), value :: y
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_measured_in(c, y, v, s, d) bind(C, name='rm_constants_measured_in') result(r)
      import
      integer(c_int32_t), value :: c
      integer(c_int16_t), value :: y
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_is_exact_in(c, y, o, d) bind(C, name='rm_constants_is_exact_in') result(r)
      import
      integer(c_int32_t), value :: c
      integer(c_int16_t), value :: y
      integer(c_int32_t), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_change_in_sigma(c, a, b, o, d) bind(C, name='rm_constants_change_in_sigma') result(r)
      import
      integer(c_int32_t), value :: c
      integer(c_int16_t), value :: a, b
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_speed_of_light(o, d) bind(C, name='rm_constants_speed_of_light') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_speed_of_light_u(v, s, d) bind(C, name='rm_constants_speed_of_light_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_planck(o, d) bind(C, name='rm_constants_planck') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_planck_u(v, s, d) bind(C, name='rm_constants_planck_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_reduced_planck(o, d) bind(C, name='rm_constants_reduced_planck') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_reduced_planck_u(v, s, d) bind(C, name='rm_constants_reduced_planck_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_elementary_charge(o, d) bind(C, name='rm_constants_elementary_charge') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_elementary_charge_u(v, s, d) bind(C, name='rm_constants_elementary_charge_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_boltzmann(o, d) bind(C, name='rm_constants_boltzmann') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_boltzmann_u(v, s, d) bind(C, name='rm_constants_boltzmann_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_avogadro(o, d) bind(C, name='rm_constants_avogadro') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_avogadro_u(v, s, d) bind(C, name='rm_constants_avogadro_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_gas_constant(o, d) bind(C, name='rm_constants_gas_constant') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_gas_constant_u(v, s, d) bind(C, name='rm_constants_gas_constant_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_gravitation(o, d) bind(C, name='rm_constants_gravitation') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_gravitation_u(v, s, d) bind(C, name='rm_constants_gravitation_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_electron_mass(o, d) bind(C, name='rm_constants_electron_mass') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_electron_mass_u(v, s, d) bind(C, name='rm_constants_electron_mass_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_proton_mass(o, d) bind(C, name='rm_constants_proton_mass') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_proton_mass_u(v, s, d) bind(C, name='rm_constants_proton_mass_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_neutron_mass(o, d) bind(C, name='rm_constants_neutron_mass') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_neutron_mass_u(v, s, d) bind(C, name='rm_constants_neutron_mass_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_atomic_mass_constant(o, d) bind(C, name='rm_constants_atomic_mass_constant') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_atomic_mass_constant_u(v, s, d) bind(C, name='rm_constants_atomic_mass_constant_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_fine_structure(o, d) bind(C, name='rm_constants_fine_structure') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_fine_structure_u(v, s, d) bind(C, name='rm_constants_fine_structure_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_vacuum_permittivity(o, d) bind(C, name='rm_constants_vacuum_permittivity') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_vacuum_permittivity_u(v, s, d) bind(C, name='rm_constants_vacuum_permittivity_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_vacuum_permeability(o, d) bind(C, name='rm_constants_vacuum_permeability') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_vacuum_permeability_u(v, s, d) bind(C, name='rm_constants_vacuum_permeability_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_stefan_boltzmann(o, d) bind(C, name='rm_constants_stefan_boltzmann') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_stefan_boltzmann_u(v, s, d) bind(C, name='rm_constants_stefan_boltzmann_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rydberg(o, d) bind(C, name='rm_constants_rydberg') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rydberg_u(v, s, d) bind(C, name='rm_constants_rydberg_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_bohr_radius(o, d) bind(C, name='rm_constants_bohr_radius') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_bohr_radius_u(v, s, d) bind(C, name='rm_constants_bohr_radius_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_bohr_magneton(o, d) bind(C, name='rm_constants_bohr_magneton') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_bohr_magneton_u(v, s, d) bind(C, name='rm_constants_bohr_magneton_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_faraday(o, d) bind(C, name='rm_constants_faraday') result(r)
      import
      real(c_double), intent(out) :: o
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_faraday_u(v, s, d) bind(C, name='rm_constants_faraday_u') result(r)
      import
      real(c_double), intent(out) :: v, s
      type(c_detail), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
  end interface

contains

  subroutine finish(cd, status, detail, rc)
    type(c_detail), intent(in) :: cd
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    integer(c_int32_t), intent(in) :: rc
    status = int(rc)
    if (status /= 0 .and. present(detail)) then
      detail%kind = int(cd%kind)
      call to_text(cd%argument, detail%argument)
      call to_text(cd%reason, detail%reason)
    end if
  end subroutine

  subroutine to_text(a, s)
    character(kind=c_char), intent(in) :: a(:)
    character(len=*), intent(out) :: s
    integer :: i
    s = ''
    do i = 1, min(size(a), len(s))
      if (a(i) == c_null_char) exit
      s(i:i) = a(i)
    end do
  end subroutine

  subroutine clear(cd)
    type(c_detail), intent(out) :: cd
    cd%kind = 0
    cd%argument = c_null_char
    cd%reason = c_null_char
  end subroutine

  !> The value of constant `c` (an index), in its unit.
  subroutine rm_value(c, out, status, detail)
    integer, intent(in) :: c
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_value(int(c, c_int32_t), out, cd))
  end subroutine

  !> The standard uncertainty of constant `c`; 0 for an exact constant.
  subroutine rm_uncertainty(c, out, status, detail)
    integer, intent(in) :: c
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_uncertainty(int(c, c_int32_t), out, cd))
  end subroutine

  !> The relative standard uncertainty of constant `c`, no unit.
  subroutine rm_relative_uncertainty(c, out, status, detail)
    integer, intent(in) :: c
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_relative_uncertainty(int(c, c_int32_t), out, cd))
  end subroutine

  !> True in `out` when constant `c` is exact.
  subroutine rm_is_exact(c, out, status, detail)
    integer, intent(in) :: c
    logical, intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    integer(c_int32_t) :: flag
    call clear(cd); flag = 0
    call finish(cd, status, detail, c_is_exact(int(c, c_int32_t), flag, cd))
    out = flag /= 0
  end subroutine

  !> The value and the standard uncertainty of constant `c`.
  subroutine rm_measured(c, value, std_dev, status, detail)
    integer, intent(in) :: c
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_measured(int(c, c_int32_t), value, std_dev, cd))
  end subroutine

  !> The unit of constant `c` as text. Text is cut when `text` is too short; `status` is then rm_length.
  subroutine rm_unit(c, text, status, detail)
    integer, intent(in) :: c
    character(len=*), intent(out) :: text
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    character(kind=c_char) :: buf(256)
    integer(c_size_t) :: needed
    integer :: rc
    call clear(cd); text = ''; needed = 0; buf = c_null_char
    rc = c_unit(int(c, c_int32_t), buf, int(size(buf), c_size_t), needed, cd)
    call finish(cd, status, detail, int(rc, c_int32_t))
    if (status == 0) call to_text(buf, text)
  end subroutine

  !> The name of constant `c` in plain words. Text is cut when `text` is too short; `status` is then rm_length.
  subroutine rm_name(c, text, status, detail)
    integer, intent(in) :: c
    character(len=*), intent(out) :: text
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    character(kind=c_char) :: buf(256)
    integer(c_size_t) :: needed
    integer :: rc
    call clear(cd); text = ''; needed = 0; buf = c_null_char
    rc = c_name(int(c, c_int32_t), buf, int(size(buf), c_size_t), needed, cd)
    call finish(cd, status, detail, int(rc, c_int32_t))
    if (status == 0) call to_text(buf, text)
  end subroutine

  !> The key of constant `c` in snake case. Text is cut when `text` is too short; `status` is then rm_length.
  subroutine rm_key(c, text, status, detail)
    integer, intent(in) :: c
    character(len=*), intent(out) :: text
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    character(kind=c_char) :: buf(256)
    integer(c_size_t) :: needed
    integer :: rc
    call clear(cd); text = ''; needed = 0; buf = c_null_char
    rc = c_key(int(c, c_int32_t), buf, int(size(buf), c_size_t), needed, cd)
    call finish(cd, status, detail, int(rc, c_int32_t))
    if (status == 0) call to_text(buf, text)
  end subroutine

  !> Finds a constant by key, symbol or name. The index goes to `index`.
  subroutine rm_find(text, index, status, detail)
    character(len=*), intent(in) :: text
    integer, intent(out) :: index
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    integer(c_int32_t) :: i
    call clear(cd); i = 0; index = -1
    call finish(cd, status, detail, c_find(to_c(text), int(len(text), c_size_t), i, cd))
    if (status == 0) index = int(i)
  end subroutine

  !> Finds a constant by its exact key. The index goes to `index`.
  subroutine rm_from_key(text, index, status, detail)
    character(len=*), intent(in) :: text
    integer, intent(out) :: index
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    integer(c_int32_t) :: i
    call clear(cd); i = 0; index = -1
    call finish(cd, status, detail, c_from_key(to_c(text), int(len(text), c_size_t), i, cd))
    if (status == 0) index = int(i)
  end subroutine

  function to_c(text) result(a)
    character(len=*), intent(in) :: text
    character(kind=c_char) :: a(len(text) + 1)
    integer :: i
    do i = 1, len(text)
      a(i) = text(i:i)
    end do
    a(len(text) + 1) = c_null_char
  end function

  !> The indexes of the constants that match `text`; `count` is their number (it stops when `out` is full).
  subroutine rm_search(text, out, count, status, detail)
    character(len=*), intent(in) :: text
    integer, intent(out) :: out(:)
    integer, intent(out) :: count
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    integer(c_int32_t), allocatable :: tmp(:)
    integer(c_size_t) :: n
    allocate (tmp(max(size(out), 1))); tmp = 0; n = 0; count = 0
    call clear(cd)
    call finish(cd, status, detail, c_search(to_c(text), int(len(text), c_size_t), tmp, int(size(out), c_size_t), n, cd))
    if (status == 0) then
      count = int(n)
      out(1:min(count, size(out))) = int(tmp(1:min(count, size(out))))
    end if
  end subroutine

  !> The indexes of all constants. `status` is rm_length and `out` unchanged when `out` is too short.
  subroutine rm_list(out, count, status, detail)
    integer, intent(out) :: out(:)
    integer, intent(out) :: count
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    integer(c_int32_t), allocatable :: tmp(:)
    integer(c_size_t) :: n
    allocate (tmp(max(size(out), 1))); tmp = 0; n = 0; count = 0
    call clear(cd)
    call finish(cd, status, detail, c_list(tmp, int(size(out), c_size_t), n, cd))
    count = int(n)
    if (status == 0) out(1:count) = int(tmp(1:count))
  end subroutine

  !> The year of the CODATA adjustment of the main table.
  subroutine rm_codata_year(out, status, detail)
    integer, intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    integer(c_int16_t) :: y
    call clear(cd); y = 0
    call finish(cd, status, detail, c_codata_year(y, cd))
    out = int(y)
  end subroutine

  !> The years of the adjustments that the library has, from the oldest.
  subroutine rm_years(out, count, status, detail)
    integer, intent(out) :: out(:)
    integer, intent(out) :: count
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    integer(c_int16_t), allocatable :: tmp(:)
    integer(c_size_t) :: n
    allocate (tmp(max(size(out), 1))); tmp = 0_c_int16_t; n = 0; count = 0
    call clear(cd)
    call finish(cd, status, detail, c_years(tmp, int(size(out), c_size_t), n, cd))
    count = int(n)
    if (status == 0) out(1:count) = int(tmp(1:count))
  end subroutine

  function year16(y) result(r)
    integer, intent(in) :: y
    integer(c_int16_t) :: r
    ! A year outside 0..65535 cannot be sent to the C library: use 0, which it rejects.
    if (y < 0 .or. y > 65535) then
      r = 0_c_int16_t
    else if (y > 32767) then
      r = int(y - 65536, c_int16_t)
    else
      r = int(y, c_int16_t)
    end if
  end function

  !> The value of constant `c` in the adjustment of `year`.
  subroutine rm_value_in(c, year, out, status, detail)
    integer, intent(in) :: c, year
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_value_in(int(c, c_int32_t), year16(year), out, cd))
  end subroutine

  !> The value and the standard uncertainty of constant `c` in the adjustment of `year`.
  subroutine rm_measured_in(c, year, value, std_dev, status, detail)
    integer, intent(in) :: c, year
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_measured_in(int(c, c_int32_t), year16(year), value, std_dev, cd))
  end subroutine

  !> True in `out` when constant `c` is exact in the adjustment of `year`.
  subroutine rm_is_exact_in(c, year, out, status, detail)
    integer, intent(in) :: c, year
    logical, intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    integer(c_int32_t) :: flag
    call clear(cd); flag = 0
    call finish(cd, status, detail, c_is_exact_in(int(c, c_int32_t), year16(year), flag, cd))
    out = flag /= 0
  end subroutine

  !> The change of constant `c` between two adjustments, in units of the earlier standard uncertainty.
  subroutine rm_change_in_sigma(c, from_year, to_year, out, status, detail)
    integer, intent(in) :: c, from_year, to_year
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_change_in_sigma(int(c, c_int32_t), year16(from_year), year16(to_year), out, cd))
  end subroutine

  !> The value of the constant `speed_of_light`, in its unit.
  subroutine rm_speed_of_light(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_speed_of_light(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `speed_of_light`.
  subroutine rm_speed_of_light_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_speed_of_light_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `planck`, in its unit.
  subroutine rm_planck(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_planck(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `planck`.
  subroutine rm_planck_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_planck_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `reduced_planck`, in its unit.
  subroutine rm_reduced_planck(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_reduced_planck(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `reduced_planck`.
  subroutine rm_reduced_planck_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_reduced_planck_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `elementary_charge`, in its unit.
  subroutine rm_elementary_charge(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_elementary_charge(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `elementary_charge`.
  subroutine rm_elementary_charge_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_elementary_charge_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `boltzmann`, in its unit.
  subroutine rm_boltzmann(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_boltzmann(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `boltzmann`.
  subroutine rm_boltzmann_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_boltzmann_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `avogadro`, in its unit.
  subroutine rm_avogadro(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_avogadro(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `avogadro`.
  subroutine rm_avogadro_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_avogadro_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `gas_constant`, in its unit.
  subroutine rm_gas_constant(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_gas_constant(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `gas_constant`.
  subroutine rm_gas_constant_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_gas_constant_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `gravitation`, in its unit.
  subroutine rm_gravitation(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_gravitation(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `gravitation`.
  subroutine rm_gravitation_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_gravitation_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `electron_mass`, in its unit.
  subroutine rm_electron_mass(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_electron_mass(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `electron_mass`.
  subroutine rm_electron_mass_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_electron_mass_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `proton_mass`, in its unit.
  subroutine rm_proton_mass(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_proton_mass(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `proton_mass`.
  subroutine rm_proton_mass_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_proton_mass_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `neutron_mass`, in its unit.
  subroutine rm_neutron_mass(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_neutron_mass(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `neutron_mass`.
  subroutine rm_neutron_mass_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_neutron_mass_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `atomic_mass_constant`, in its unit.
  subroutine rm_atomic_mass_constant(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_atomic_mass_constant(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `atomic_mass_constant`.
  subroutine rm_atomic_mass_constant_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_atomic_mass_constant_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `fine_structure`, in its unit.
  subroutine rm_fine_structure(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_fine_structure(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `fine_structure`.
  subroutine rm_fine_structure_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_fine_structure_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `vacuum_permittivity`, in its unit.
  subroutine rm_vacuum_permittivity(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_vacuum_permittivity(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `vacuum_permittivity`.
  subroutine rm_vacuum_permittivity_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_vacuum_permittivity_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `vacuum_permeability`, in its unit.
  subroutine rm_vacuum_permeability(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_vacuum_permeability(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `vacuum_permeability`.
  subroutine rm_vacuum_permeability_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_vacuum_permeability_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `stefan_boltzmann`, in its unit.
  subroutine rm_stefan_boltzmann(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_stefan_boltzmann(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `stefan_boltzmann`.
  subroutine rm_stefan_boltzmann_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_stefan_boltzmann_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `rydberg`, in its unit.
  subroutine rm_rydberg(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_rydberg(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `rydberg`.
  subroutine rm_rydberg_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_rydberg_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `bohr_radius`, in its unit.
  subroutine rm_bohr_radius(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_bohr_radius(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `bohr_radius`.
  subroutine rm_bohr_radius_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_bohr_radius_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `bohr_magneton`, in its unit.
  subroutine rm_bohr_magneton(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_bohr_magneton(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `bohr_magneton`.
  subroutine rm_bohr_magneton_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_bohr_magneton_u(value, std_dev, cd))
  end subroutine

  !> The value of the constant `faraday`, in its unit.
  subroutine rm_faraday(out, status, detail)
    real(dp), intent(out) :: out
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); out = 0
    call finish(cd, status, detail, c_faraday(out, cd))
  end subroutine

  !> The value and standard uncertainty of the constant `faraday`.
  subroutine rm_faraday_u(value, std_dev, status, detail)
    real(dp), intent(out) :: value, std_dev
    integer, intent(out) :: status
    type(rm_detail), intent(out), optional :: detail
    type(c_detail) :: cd
    call clear(cd); value = 0; std_dev = 0
    call finish(cd, status, detail, c_faraday_u(value, std_dev, cd))
  end subroutine
end module ricemath_constants
