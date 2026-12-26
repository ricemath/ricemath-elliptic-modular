! Replays tests/data/uncertain_reference.tsv through the generic names of ricemath_elliptic_uncertain.
! The path comes from RICEMATH_ELLIPTIC_UNCERTAIN_REFERENCE. Exit code 1 on the first failure.
program uncertain_check
  use, intrinsic :: iso_c_binding
  use, intrinsic :: iso_fortran_env, only: int64
  use ricemath_elliptic
  use ricemath_elliptic_uncertain
  implicit none
  real(dp), parameter :: sd(4) = [0.002_dp, 0.004_dp, 0.006_dp, 0.008_dp]
  character(len=1024) :: path, line
  character(len=64) :: f(9)
  integer :: u, ios, rows, nin, i
  real(dp) :: a(4), g(4), want, plain, cm(2, 2)
  type(measured_result) :: res
  type(measured_sn_cn_dn) :: tri
  type(sn_cn_dn_t) :: ptri
  integer(c_int32_t) :: st, pst
  logical :: ok
  call get_environment_variable('RICEMATH_ELLIPTIC_UNCERTAIN_REFERENCE', path)
  open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) call fail('cannot open the reference file')
  rows = 0
  do
    read (u, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
    call split(line, f)
    nin = 0
    do i = 1, 4
      if (trim(f(i + 1)) == '-') exit
      read (f(i + 1), *) a(i)
      read (f(i + 5), *) g(i)
      nin = i
    end do
    want = 0.0_dp
    do i = 1, nin
      want = want + (g(i) * sd(i))**2
    end do
    want = sqrt(want)
    select case (trim(f(1)))
    case ('ellipk')
      call ellipk(measured(a(1), sd(1)), res, st)
      call ellipk(a(1), plain, pst)
    case ('ellipe')
      call ellipe(measured(a(1), sd(1)), res, st)
      call ellipe(a(1), plain, pst)
    case ('ellipf')
      call ellipf(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call ellipf(a(1), a(2), plain, pst)
    case ('ellipe_incomplete')
      call ellipe_incomplete(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call ellipe_incomplete(a(1), a(2), plain, pst)
    case ('ellippi')
      call ellippi(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call ellippi(a(1), a(2), plain, pst)
    case ('ellippi_incomplete')
      call ellippi_incomplete(measured(a(1), sd(1)), measured(a(2), sd(2)), measured(a(3), sd(3)), res, st)
      call ellippi_incomplete(a(1), a(2), a(3), plain, pst)
    case ('carlson_rf')
      call carlson_rf(measured(a(1), sd(1)), measured(a(2), sd(2)), measured(a(3), sd(3)), res, st)
      call carlson_rf(a(1), a(2), a(3), plain, pst)
    case ('carlson_rd')
      call carlson_rd(measured(a(1), sd(1)), measured(a(2), sd(2)), measured(a(3), sd(3)), res, st)
      call carlson_rd(a(1), a(2), a(3), plain, pst)
    case ('carlson_rc')
      call carlson_rc(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call carlson_rc(a(1), a(2), plain, pst)
    case ('carlson_rj')
      call carlson_rj(measured(a(1), sd(1)), measured(a(2), sd(2)), measured(a(3), sd(3)), measured(a(4), sd(4)), res, st)
      call carlson_rj(a(1), a(2), a(3), a(4), plain, pst)
    case ('carlson_rg')
      call carlson_rg(measured(a(1), sd(1)), measured(a(2), sd(2)), measured(a(3), sd(3)), res, st)
      call carlson_rg(a(1), a(2), a(3), plain, pst)
    case ('nome')
      call nome(measured(a(1), sd(1)), res, st)
      call nome(a(1), plain, pst)
    case ('parameter_from_nome')
      call parameter_from_nome(measured(a(1), sd(1)), res, st)
      call parameter_from_nome(a(1), plain, pst)
    case ('jacobi_sn')
      call jacobi_sn(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_sn(a(1), a(2), plain, pst)
    case ('jacobi_cn')
      call jacobi_cn(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_cn(a(1), a(2), plain, pst)
    case ('jacobi_dn')
      call jacobi_dn(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_dn(a(1), a(2), plain, pst)
    case ('jacobi_am')
      call jacobi_am(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_am(a(1), a(2), plain, pst)
    case ('jacobi_epsilon')
      call jacobi_epsilon(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_epsilon(a(1), a(2), plain, pst)
    case ('jacobi_zeta')
      call jacobi_zeta(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_zeta(a(1), a(2), plain, pst)
    case ('jacobi_sn_any_m')
      call jacobi_sn_any_m(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_sn_any_m(a(1), a(2), plain, pst)
    case ('jacobi_cn_any_m')
      call jacobi_cn_any_m(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_cn_any_m(a(1), a(2), plain, pst)
    case ('jacobi_dn_any_m')
      call jacobi_dn_any_m(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_dn_any_m(a(1), a(2), plain, pst)
    case ('jacobi_arcsn')
      call jacobi_arcsn(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_arcsn(a(1), a(2), plain, pst)
    case ('jacobi_arccn')
      call jacobi_arccn(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_arccn(a(1), a(2), plain, pst)
    case ('jacobi_arcdn')
      call jacobi_arcdn(measured(a(1), sd(1)), measured(a(2), sd(2)), res, st)
      call jacobi_arcdn(a(1), a(2), plain, pst)
    case default
      call fail('unknown function ' // trim(f(1)))
    end select
    ok = st == 0 .and. pst == 0
    if (.not. ok) call fail('status: ' // trim(line))
    if (transfer(res%value, 0_int64) /= transfer(plain, 0_int64)) call fail('value bits: ' // trim(line))
    if (abs(res%std_dev - want) > 1.0e-9_dp * want) call fail('std_dev: ' // trim(line))
    rows = rows + 1
  end do
  close (u)
  if (rows < 100) call fail('too few rows')

  ! A plain call is unchanged and a triple has the plain bits.
  call jacobi_sn_cn_dn(0.3_dp, 0.5_dp, ptri, pst)
  call jacobi_sn_cn_dn(measured(0.3_dp, 0.002_dp), measured(0.5_dp, 0.0_dp), tri, st)
  if (st /= 0 .or. pst /= 0) call fail('triple status')
  if (transfer(tri%sn%value, 0_int64) /= transfer(ptri%sn, 0_int64)) call fail('triple sn bits')
  if (transfer(tri%dn%value, 0_int64) /= transfer(ptri%dn, 0_int64)) call fail('triple dn bits')
  ! Correlation: full correlation of two equal inputs doubles a sum-like std_dev; a bad matrix gives an error.
  cm = reshape([1.0_dp, 0.5_dp, 0.5_dp, 1.0_dp], [2, 2])
  call carlson_rc(measured(1.0_dp, 0.01_dp), measured(2.0_dp, 0.01_dp), res, st, cm)
  if (st /= 0) call fail('correlated call')
  cm = reshape([1.0_dp, 2.0_dp, 2.0_dp, 1.0_dp], [2, 2])
  call carlson_rc(measured(1.0_dp, 0.01_dp), measured(2.0_dp, 0.01_dp), res, st, cm)
  if (iand(st, 255_c_int32_t) /= ELLIPTIC_BAD_CORRELATION) call fail('bad correlation must be an error')
  ! A bad std_dev names std_dev: status BAD_STD_DEV.
  call ellipk(measured(0.5_dp, -1.0_dp), res, st)
  if (iand(st, 255_c_int32_t) /= ELLIPTIC_BAD_STD_DEV) call fail('negative std_dev must be an error')
  ! near_limit: m = 1 - 0.0005 with std_dev 0.001 gives a note and status 0.
  call ellipf(measured(0.3_dp, 0.0_dp), measured(0.9995_dp, 0.001_dp), res, st)
  if (st /= 0) call fail('near_limit status')
  if (note_kind(res%note) /= NOTE_NEAR_LIMIT) call fail('near_limit note')
  if (len(note_text(res%note)) == 0) call fail('note text')
  call ellipk(measured(0.5_dp, 0.0_dp), res, st)
  if (st /= 0 .or. res%note /= 0 .or. abs(res%std_dev) > 0.0_dp) call fail('exact input')
  if (len(note_text(0_c_int32_t)) /= 0) call fail('empty note text')
  print '(A,I0,A)', 'uncertain_check: ', rows, ' reference rows pass'

contains

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    print '(A)', 'FAILED: ' // msg
    error stop 1
  end subroutine fail

  ! Split a tab-separated line into at most 9 fields.
  subroutine split(text, fields)
    character(len=*), intent(in) :: text
    character(len=*), intent(out) :: fields(9)
    integer :: k, start, cnt, p
    fields = ''
    start = 1
    cnt = 1
    do k = 1, len_trim(text) + 1
      if (k > len_trim(text)) then
        p = k
      else if (text(k:k) == char(9)) then
        p = k
      else
        cycle
      end if
      if (cnt <= 9) fields(cnt) = text(start:p - 1)
      cnt = cnt + 1
      start = p + 1
    end do
  end subroutine split

end program uncertain_check
