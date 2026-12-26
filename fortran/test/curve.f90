! Replays tests/data/curve.tsv (path in RICEMATH_ELLIPTIC_CURVE_DATA) for the curve functions,
! and checks one invalid input for each function.
program curve
  use, intrinsic :: iso_c_binding
  use ricemath_elliptic
  implicit none
  character(len=1024) :: path
  character(len=4096) :: line
  character(len=64) :: tok(40)
  integer :: unit, ios, failures, cases, nt
  integer(c_int64_t) :: coefs(120), n64, cnt, a, b, p
  integer(c_int32_t) :: st
  integer(c_int8_t) :: bad(120)
  logical :: have_coefs
  failures = 0
  cases = 0
  coefs = 0
  have_coefs = .false.
  call get_environment_variable('RICEMATH_ELLIPTIC_CURVE_DATA', path, status=ios)
  if (ios /= 0) stop 'RICEMATH_ELLIPTIC_CURVE_DATA is not set'
  ! First pass: the coefficients of 11a1.
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) stop 'cannot open the curve data'
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#') cycle
    call split(line, tok, nt)
    if (tok(1) == 'coef11a1') then
      read (tok(2), *) n64
      read (tok(3), *) coefs(n64)
    end if
  end do
  rewind (unit)
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. len_trim(line) == 0) cycle
    call split(line, tok, nt)
    select case (trim(tok(1)))
    case ('curve')
      call row_curve()
    case ('count')
      call row_count()
    case ('big')
      call row_big()
    case ('mul')
      call row_mul()
    case ('trace')
      call row_trace()
    case ('lseries')
      call row_lseries()
    case ('lvalue11a1')
      call row_lvalue()
    case ('angle')
      call row_angle()
    case ('euler')
      call row_euler()
    end select
  end do
  close (unit)
  call invalid_inputs()
  print '(a,i0,a,i0,a)', 'curve: ', cases, ' cases, ', failures, ' failures'
  if (failures /= 0 .or. cases == 0) stop 1

contains

  subroutine split(text, parts, count)
    character(len=*), intent(in) :: text
    character(len=64), intent(out) :: parts(:)
    integer, intent(out) :: count
    integer :: i, start
    count = 0
    parts = ''
    start = 1
    do i = 1, len_trim(text) + 1
      if (i > len_trim(text) .or. text(i:i) == achar(9)) then
        count = count + 1
        if (count <= size(parts)) parts(count) = text(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine split

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    cases = cases + 1
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL ', what
    end if
  end subroutine check

  function near(got, want, rel) result(ok)
    real(dp), intent(in) :: got, want, rel
    logical :: ok
    ok = abs(got - want) <= rel * max(abs(want), 1.0_dp)
  end function near

  subroutine row_curve()
    type(i128_t) :: d
    type(fraction_t) :: fr
    real(dp) :: j, wj
    integer(c_int64_t) :: wd, jn, jd
    read (tok(2), *) a
    read (tok(3), *) b
    read (tok(4), *) wd
    read (tok(5), *) jn
    read (tok(6), *) jd
    call curve_discriminant(a, b, d, st)
    call check(st == 0 .and. d%lo == wd .and. (d%hi == 0 .or. (wd < 0 .and. d%hi == -1)), 'discriminant')
    call curve_j_invariant(a, b, j, st)
    wj = real(jn, dp) / real(jd, dp)
    call check(st == 0 .and. near(j, wj, 1.0e-12_dp), 'j_invariant')
    call curve_j_invariant_fraction(a, b, fr, st)
    call check(st == 0 .and. fr%num%lo == jn .and. fr%den%lo == jd, 'j_invariant_fraction')
  end subroutine row_curve

  subroutine row_count()
    integer(c_int64_t) :: want, got
    read (tok(2), *) a
    read (tok(3), *) b
    read (tok(4), *) p
    read (tok(5), *) want
    call curve_point_count(a, b, p, got, st)
    call check(st == 0 .and. got == want, 'point_count')
    call curve_point_count_legendre(a, b, p, got, st)
    call check(st == 0 .and. got == want, 'point_count_legendre')
    call curve_point_count_bsgs(a, b, p, got, st)
    call check(st == 0 .and. got == want, 'point_count_bsgs')

    call check(curve_is_prime(p) == 1, 'is_prime')
  end subroutine row_count

  subroutine row_big()
    type(point_t) :: pt, q, r
    integer(c_int32_t) :: on
    integer :: k
    read (tok(2), *) a
    read (tok(3), *) b
    read (tok(4), *) p
    k = 5
    do while (k + 1 <= nt)
      read (tok(k), *) pt%x
      read (tok(k + 1), *) pt%y
      pt%infinity = 0
      call curve_is_on_curve(a, b, p, pt, on, st)
      call check(st == 0 .and. on == 1, 'is_on_curve')
      call curve_neg(a, b, p, pt, q, st)
      call curve_add(a, b, p, pt, q, r, st)
      call check(st == 0 .and. r%infinity == 1, 'neg and add')
      call curve_double(a, b, p, pt, q, st)
      call curve_add(a, b, p, pt, pt, r, st)
      call check(st == 0 .and. q%x == r%x .and. q%y == r%y, 'double equals add')
      k = k + 2
    end do
  end subroutine row_big

  subroutine row_mul()
    type(point_t) :: pt, r
    integer(c_int64_t) :: k, wx, wy
    read (tok(2), *) a
    read (tok(3), *) b
    read (tok(4), *) p
    read (tok(5), *) pt%x
    read (tok(6), *) pt%y
    pt%infinity = 0
    read (tok(7), *) k
    read (tok(8), *) wx
    read (tok(9), *) wy
    call curve_scalar_mul(a, b, p, pt, k, r, st)
    call check(st == 0 .and. r%x == wx .and. r%y == wy, 'scalar_mul')
  end subroutine row_mul

  subroutine row_trace()
    integer(c_int64_t) :: want, got, ca, cb
    if (trim(tok(2)) == '37a1') then
      ca = -16; cb = 16
    else
      ca = -13392; cb = -1080432
    end if
    read (tok(3), *) p
    read (tok(4), *) want
    call curve_point_count(ca, cb, p, cnt, st)
    call frobenius_trace(p, cnt, got, st)
    call check(st == 0 .and. got == want, 'frobenius_trace')
  end subroutine row_trace

  subroutine row_lseries()
    type(l_value_t) :: v
    real(dp) :: s, want
    read (tok(2), *) s
    read (tok(4), *) want
    call l_series(coefs, s, v, st)
    call check(st == 0 .and. near(v%value, want, 4.0e-15_dp), 'l_series')
  end subroutine row_lseries

  subroutine row_lvalue()
    type(l_value_t) :: v
    integer(c_int64_t) :: cond
    integer(c_int32_t) :: w
    real(dp) :: want
    read (tok(2), *) cond
    read (tok(3), *) w
    read (tok(5), *) want
    call l_value_at_1(coefs, cond, w, v, st)
    call check(st == 0 .and. near(v%value, want, 1.0e-15_dp), 'l_value_at_1')
    bad = 0
    bad(11) = 1
    block
      integer(c_int64_t) :: out(120)
      call l_coefficients(coefs, bad, out, st)
      call check(st == 0 .and. all(out == coefs), 'l_coefficients')
    end block
  end subroutine row_lvalue

  subroutine row_angle()
    real(dp) :: got, want
    integer(c_int64_t) :: ap, pp
    read (tok(2), *) ap
    read (tok(3), *) pp
    read (tok(4), *) want
    call sato_tate_angle(ap, pp, got, st)
    call check(st == 0 .and. abs(got - want) <= 1.3e-15_dp, 'sato_tate_angle')
  end subroutine row_angle

  subroutine row_euler()
    real(dp) :: got, want, s
    integer(c_int64_t) :: ap, pp
    integer(c_int32_t) :: good
    read (tok(2), *) ap
    read (tok(3), *) pp
    read (tok(4), *) good
    read (tok(5), *) s
    read (tok(6), *) want
    call euler_factor(ap, pp, good, s, got, st)
    call check(st == 0 .and. near(got, want, 1.0e-14_dp), 'euler_factor')
  end subroutine row_euler

  subroutine invalid_inputs()
    type(i128_t) :: d
    type(fraction_t) :: fr
    type(point_t) :: pt, r
    type(l_value_t) :: v
    real(dp) :: x
    integer(c_int64_t) :: n, o(4)
    integer(c_int32_t) :: on
    integer(c_int8_t) :: bd(4)
    pt = point_t(0, 1, 1)
    ! singular curve y^2 = x^3 (a = b = 0)
    call curve_discriminant(4611686018427387903_c_int64_t, 0_c_int64_t, d, st)
    call check(st /= 0, 'discriminant overflow')
    call curve_j_invariant(0_c_int64_t, 0_c_int64_t, x, st)
    call check(st /= 0, 'j_invariant singular')
    call curve_j_invariant_fraction(0_c_int64_t, 0_c_int64_t, fr, st)
    call check(st /= 0, 'j fraction singular')
    call curve_is_on_curve(-16_c_int64_t, 16_c_int64_t, 15_c_int64_t, pt, on, st)
    call check(st /= 0, 'is_on_curve p not prime')
    call curve_neg(-16_c_int64_t, 16_c_int64_t, 15_c_int64_t, pt, r, st)
    call check(st /= 0, 'neg p not prime')
    call curve_add(-16_c_int64_t, 16_c_int64_t, 15_c_int64_t, pt, pt, r, st)
    call check(st /= 0, 'add p not prime')
    call curve_double(-16_c_int64_t, 16_c_int64_t, 15_c_int64_t, pt, r, st)
    call check(st /= 0, 'double p not prime')
    call curve_scalar_mul(-16_c_int64_t, 16_c_int64_t, 15_c_int64_t, pt, 2_c_int64_t, r, st)
    call check(st /= 0, 'scalar_mul p not prime')
    call curve_point_count(-16_c_int64_t, 16_c_int64_t, 15_c_int64_t, n, st)
    call check(st /= 0, 'point_count p not prime')
    call curve_point_count_legendre(-16_c_int64_t, 16_c_int64_t, 15_c_int64_t, n, st)
    call check(st /= 0, 'legendre p not prime')
    call curve_point_count_bsgs(-16_c_int64_t, 16_c_int64_t, 15_c_int64_t, n, st)
    call check(st /= 0, 'bsgs p not prime')
    call frobenius_trace(0_c_int64_t, 1_c_int64_t, n, st)
    call check(st /= 0, 'frobenius_trace p = 0')
    call sato_tate_angle(100_c_int64_t, 5_c_int64_t, x, st)
    call check(st /= 0, 'sato_tate_angle out of range')
    call euler_factor(100_c_int64_t, 5_c_int64_t, 1_c_int32_t, 2.0_dp, x, st)
    call check(st /= 0, 'euler_factor Hasse bound')
    call check(curve_is_prime(15_c_int64_t) == 0, 'is_prime composite')
    bd = 0
    call l_coefficients([0_c_int64_t, 5_c_int64_t, 0_c_int64_t, 0_c_int64_t], bd, o, st)
    call check(st /= 0, 'l_coefficients bad a_p')
    call l_series(coefs(1:0), 2.0_dp, v, st)
    call check(st /= 0, 'l_series empty')
    call l_value_at_1(coefs(1:0), 11_c_int64_t, 1_c_int32_t, v, st)
    call check(st /= 0, 'l_value_at_1 empty')
  end subroutine invalid_inputs

end program curve
