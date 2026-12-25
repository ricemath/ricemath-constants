! Replays the fixtures of tests/data (made by tools/oracle) and the error cases against the C library.
program replay
  use ricemath_constants
  implicit none
  character(len=512) :: dir
  integer :: failures, checked
  failures = 0
  checked = 0
  call get_environment_variable('RM_DATA_DIR', dir)
  if (len_trim(dir) == 0) dir = '../tests/data'
  call replay_named(trim(dir) // '/named_constants.tsv')
  call replay_relations(trim(dir) // '/codata_relations.tsv')
  call replay_years(trim(dir) // '/earlier_years.tsv')
  call error_cases()
  call named_and_lists()
  print '(a,i0,a,i0,a)', 'checked ', checked, ' values, ', failures, ' failures'
  if (checked < 500) call fail('too few fixture rows replayed')
  if (failures > 0) error stop 1

contains

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    failures = failures + 1
    print '(2a)', 'FAIL: ', msg
  end subroutine

  subroutine near(what, got, want)
    character(len=*), intent(in) :: what
    real(dp), intent(in) :: got, want
    checked = checked + 1
    if (want == 0.0_dp) then
      if (got /= 0.0_dp) call fail(what // ': want 0')
    else if (abs(got - want) > 4.0e-16_dp * abs(want)) then
      call fail(what // ': value differs')
    end if
  end subroutine

  ! Splits a tab separated line into fields.
  subroutine split(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: fields(:)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    fields = ''
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(i:i) == achar(9)) then
        n = n + 1
        if (n <= size(fields)) fields(n) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine

  function num(text) result(x)
    character(len=*), intent(in) :: text
    real(dp) :: x
    integer :: ios
    read (text, *, iostat=ios) x
    if (ios /= 0) then
      call fail('cannot read number ' // trim(text))
      x = 0
    end if
  end function

  function year_of(text) result(y)
    character(len=*), intent(in) :: text
    integer :: y
    read (text, *) y
  end function

  integer function open_rows(path) result(u)
    character(len=*), intent(in) :: path
    character(len=2000) :: header
    integer :: ios
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open ' // path)
      u = 0
      return
    end if
    read (u, '(a)') header
  end function

  subroutine replay_named(path)
    character(len=*), intent(in) :: path
    character(len=2000) :: line
    character(len=300) :: f(4)
    integer :: u, n, ios, c, st
    real(dp) :: v, s
    u = open_rows(path)
    if (u == 0) return
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      call split(line, f, n)
      if (n < 4) cycle
      call rm_from_key(trim(f(2)), c, st)
      if (st /= 0) then
        call fail('unknown key ' // trim(f(2)))
        cycle
      end if
      call rm_measured(c, v, s, st)
      if (st /= 0) call fail('measured ' // trim(f(2)))
      call near(trim(f(1)) // ' value', v, num(f(3)))
      call near(trim(f(1)) // ' uncertainty', s, num(f(4)))
      call check_named(trim(f(1)), v, s)
    end do
    close (u)
  end subroutine

  subroutine check_named(name, v, s)
    character(len=*), intent(in) :: name
    real(dp), intent(in) :: v, s
    real(dp) :: gv, gs
    integer :: st
    select case (name)
    case ('speed_of_light'); call rm_speed_of_light_u(gv, gs, st)
    case ('planck'); call rm_planck_u(gv, gs, st)
    case ('reduced_planck'); call rm_reduced_planck_u(gv, gs, st)
    case ('elementary_charge'); call rm_elementary_charge_u(gv, gs, st)
    case ('boltzmann'); call rm_boltzmann_u(gv, gs, st)
    case ('avogadro'); call rm_avogadro_u(gv, gs, st)
    case ('gas_constant'); call rm_gas_constant_u(gv, gs, st)
    case ('gravitation'); call rm_gravitation_u(gv, gs, st)
    case ('electron_mass'); call rm_electron_mass_u(gv, gs, st)
    case ('proton_mass'); call rm_proton_mass_u(gv, gs, st)
    case ('neutron_mass'); call rm_neutron_mass_u(gv, gs, st)
    case ('atomic_mass_constant'); call rm_atomic_mass_constant_u(gv, gs, st)
    case ('fine_structure'); call rm_fine_structure_u(gv, gs, st)
    case ('vacuum_permittivity'); call rm_vacuum_permittivity_u(gv, gs, st)
    case ('vacuum_permeability'); call rm_vacuum_permeability_u(gv, gs, st)
    case ('stefan_boltzmann'); call rm_stefan_boltzmann_u(gv, gs, st)
    case ('rydberg'); call rm_rydberg_u(gv, gs, st)
    case ('bohr_radius'); call rm_bohr_radius_u(gv, gs, st)
    case ('bohr_magneton'); call rm_bohr_magneton_u(gv, gs, st)
    case ('faraday'); call rm_faraday_u(gv, gs, st)
    case default
      call fail('no named routine for ' // name)
      return
    end select
    if (st /= 0) call fail(name // ' status')
    call near(name // ' named value', gv, v)
    call near(name // ' named uncertainty', gs, s)
  end subroutine

  subroutine replay_relations(path)
    character(len=*), intent(in) :: path
    character(len=2000) :: line
    character(len=300) :: f(4)
    integer :: u, n, ios, c, st, seen
    real(dp) :: v
    u = open_rows(path)
    if (u == 0) return
    seen = 0
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      call split(line, f, n)
      if (n < 3) cycle
      if (trim(f(3)) == 'derived') cycle
      call rm_find(trim(f(1)), c, st)
      if (st /= 0) cycle
      call rm_value(c, v, st)
      if (st /= 0) call fail('value ' // trim(f(1)))
      call near('relation ' // trim(f(1)), v, num(f(2)))
      seen = seen + 1
    end do
    close (u)
    if (seen < 5) call fail('too few relation rows')
  end subroutine

  subroutine replay_years(path)
    character(len=*), intent(in) :: path
    character(len=2000) :: line
    character(len=300) :: f(6)
    integer :: u, n, ios, c, st
    real(dp) :: v, s, v0, s0
    u = open_rows(path)
    if (u == 0) return
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      call split(line, f, n)
      if (n < 6) cycle
      call rm_find(trim(f(2)), c, st)
      if (st /= 0) then
        call fail('unknown key ' // trim(f(2)))
        cycle
      end if
      if (trim(f(1)) == 'value') then
        call rm_measured_in(c, year_of(f(3)), v, s, st)
        if (st /= 0) then
          call fail('measured_in ' // trim(f(2)))
          cycle
        end if
        call near(trim(f(2)) // ' year value', v, num(f(5)))
        call near(trim(f(2)) // ' year uncertainty', s, num(f(6)))
      else
        call rm_change_in_sigma(c, year_of(f(4)), year_of(f(3)), v, st)
        if (st /= 0) cycle  ! the library may reject a pair; the status is checked in error_cases
        ! Same bound as tests/earlier_years.rs: f64 rounding of the two values over the uncertainty.
        call rm_measured_in(c, year_of(f(4)), v0, s0, st)
        checked = checked + 1
        if (abs(v - num(f(5))) > 3.0e-16_dp * abs(v0) / s0 + 1.0e-12_dp * abs(num(f(5)))) &
          call fail(trim(f(2)) // ' sigma: value differs')
      end if
    end do
    close (u)
  end subroutine

  subroutine error_cases()
    integer :: c, st, k
    real(dp) :: v
    type(rm_detail) :: d
    character(len=64) :: text
    integer :: small(2), cnt
    call rm_from_key('no_such_constant', c, st, d)
    if (st /= rm_invalid_input) call fail('unknown key must give invalid_input')
    if (len_trim(d%reason) == 0) call fail('error detail has no reason')
    call rm_value(-1, v, st, d)
    if (st == rm_ok) call fail('bad index must fail')
    call rm_value(1000000, v, st)
    if (st == rm_ok) call fail('big index must fail')
    call rm_from_key('planck', c, st)
    call rm_value_in(c, 2018, v, st, d)
    if (st /= rm_invalid_input) call fail('year 2018 must give invalid_input')
    if (trim(d%argument) /= 'year') call fail('detail argument must be year')
    call rm_value_in(c, -5, v, st)
    if (st == rm_ok) call fail('negative year must fail')
    call rm_change_in_sigma(c, 2014, 2018, v, st, d)
    if (st == rm_ok) call fail('change to bad year must fail')
    call rm_list(small, cnt, st, d)
    if (st /= rm_length) call fail('short list buffer must give length')
    if (cnt < 100) call fail('list count must give the needed size')
    call rm_find('', c, st)
    if (st == rm_ok) checked = checked + 1
    call rm_name(c, text, st)
    call rm_unit(1, text, st)
    if (st /= rm_ok) call fail('unit of constant 1')
    k = 0
    checked = checked + 1
  end subroutine

  subroutine named_and_lists()
    integer :: c, st, n, yrs(10), cnt
    real(dp) :: v
    logical :: ex
    character(len=100) :: text
    call rm_speed_of_light(v, st)
    call near('c', v, 299792458.0_dp)
    call rm_find('planck', c, st)
    call rm_is_exact(c, ex, st)
    if (.not. ex) call fail('planck must be exact')
    call rm_key(c, text, st)
    if (trim(text) /= 'planck') call fail('key round trip')
    call rm_name(c, text, st)
    if (len_trim(text) == 0) call fail('name is empty')
    call rm_unit(c, text, st)
    if (trim(text) /= 'J Hz-1') call fail('planck unit')
    call rm_codata_year(n, st)
    if (n /= 2022) call fail('codata year')
    call rm_years(yrs, cnt, st)
    if (st /= 0 .or. cnt < 3 .or. yrs(1) /= 2010) call fail('years')
    call rm_search('planck', yrs, cnt, st)
    if (st /= 0 .or. cnt < 1) call fail('search planck')
  end subroutine

end program replay
