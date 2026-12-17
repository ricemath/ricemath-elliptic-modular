! Replays the cases of the C reference program: each wrapper must give the values of the C library.
program check
  use, intrinsic :: ieee_arithmetic
  use, intrinsic :: iso_c_binding
  use ricemath_elliptic
  implicit none
  character(len=1024) :: path
  integer :: unit, ios, failures, cases
  real(dp) :: nan_dp, inf_dp
  real(sp) :: nan_sp, inf_sp
  nan_dp = ieee_value(1.0_dp, ieee_quiet_nan)
  nan_sp = ieee_value(1.0_sp, ieee_quiet_nan)
  inf_dp = ieee_value(1.0_dp, ieee_positive_inf)
  inf_sp = ieee_value(1.0_sp, ieee_positive_inf)
  failures = 0
  cases = 0
  call get_environment_variable('RICEMATH_ELLIPTIC_C_REFERENCE', path, status=ios)
  if (ios /= 0) then
    print '(a)', 'RICEMATH_ELLIPTIC_C_REFERENCE is not set'
    stop 2
  end if
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(a)', 'cannot open the C reference file'
    stop 2
  end if
  print '(2a)', 'library version ', version()
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipk(0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipk', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipk(nan_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipk:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipk_f32(0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipk_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipk_f32(nan_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipk_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipe(0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipe', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipe(nan_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipe:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipe_f32(0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipe_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipe_f32(nan_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipe_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call nome(0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'nome', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call nome(nan_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'nome:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call nome_f32(0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'nome_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call nome_f32(nan_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'nome_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call parameter_from_nome(0.1_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'parameter_from_nome', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call parameter_from_nome(nan_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'parameter_from_nome:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call parameter_from_nome_f32(0.1_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'parameter_from_nome_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call parameter_from_nome_f32(nan_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'parameter_from_nome_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_sn', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_sn:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_sn_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_sn_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_cn(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_cn', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_cn(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_cn:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_cn_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_cn_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_cn_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_cn_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_dn(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_dn', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_dn(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_dn:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_dn_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_dn_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_dn_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_dn_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_am(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_am', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_am(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_am:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_am_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_am_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_am_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_am_f32:bad', st, vals, n, failures, cases)
  end block
  block
    type(sn_cn_dn_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_cn_dn(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn', st, vals, n, failures, cases)
  end block
  block
    type(sn_cn_dn_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_cn_dn(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn:bad', st, vals, n, failures, cases)
  end block
  block
    type(sn_cn_dn_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_cn_dn_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_f32', st, vals, n, failures, cases)
  end block
  block
    type(sn_cn_dn_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_cn_dn_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    call jacobi_sn_complex(z_, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_sn_complex', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    call jacobi_sn_complex(z_, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_sn_complex:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    call jacobi_sn_complex_f32(z_, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_sn_complex_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    call jacobi_sn_complex_f32(z_, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_sn_complex_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    call jacobi_cn_complex(z_, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_cn_complex', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    call jacobi_cn_complex(z_, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_cn_complex:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    call jacobi_cn_complex_f32(z_, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_cn_complex_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    call jacobi_cn_complex_f32(z_, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_cn_complex_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    call jacobi_dn_complex(z_, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_dn_complex', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    call jacobi_dn_complex(z_, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_dn_complex:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    call jacobi_dn_complex_f32(z_, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_dn_complex_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    call jacobi_dn_complex_f32(z_, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'jacobi_dn_complex_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    type(sn_cn_dn_complex_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    call jacobi_sn_cn_dn_complex(z_, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(aimag(out%sn), dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(aimag(out%cn), dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
      n = n + 1
      vals(n) = real(aimag(out%dn), dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_complex', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    type(sn_cn_dn_complex_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    call jacobi_sn_cn_dn_complex(z_, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(aimag(out%sn), dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(aimag(out%cn), dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
      n = n + 1
      vals(n) = real(aimag(out%dn), dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_complex:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    type(sn_cn_dn_complex_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    call jacobi_sn_cn_dn_complex_f32(z_, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(aimag(out%sn), dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(aimag(out%cn), dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
      n = n + 1
      vals(n) = real(aimag(out%dn), dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_complex_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    type(sn_cn_dn_complex_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    call jacobi_sn_cn_dn_complex_f32(z_, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(aimag(out%sn), dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(aimag(out%cn), dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
      n = n + 1
      vals(n) = real(aimag(out%dn), dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_complex_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta1(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta1', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta1(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta1:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta1_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta1_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta1_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta1_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta2(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta2', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta2(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta2:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta2_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta2_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta2_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta2_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta3(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta3', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta3(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta3:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta3_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta3_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta3_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta3_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta4(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta4', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta4(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta4:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta4_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta4_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta4_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta4_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call dedekind_eta(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'dedekind_eta', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call dedekind_eta(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'dedekind_eta:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call dedekind_eta_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'dedekind_eta_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call dedekind_eta_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'dedekind_eta_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call eisenstein_e2(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e2', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call eisenstein_e2(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e2:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call eisenstein_e2_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e2_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call eisenstein_e2_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e2_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call eisenstein_e4(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e4', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call eisenstein_e4(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e4:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call eisenstein_e4_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e4_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call eisenstein_e4_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e4_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call eisenstein_e6(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e6', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call eisenstein_e6(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e6:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call eisenstein_e6_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e6_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call eisenstein_e6_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'eisenstein_e6_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call modular_discriminant(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'modular_discriminant', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call modular_discriminant(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'modular_discriminant:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call modular_discriminant_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'modular_discriminant_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call modular_discriminant_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'modular_discriminant_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call klein_j(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'klein_j', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call klein_j(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'klein_j:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call klein_j_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'klein_j_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call klein_j_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'klein_j_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_g2(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_g2', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call weierstrass_g2(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_g2:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_g2_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_g2_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call weierstrass_g2_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_g2_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_g3(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_g3', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call weierstrass_g3(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_g3:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_g3_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_g3_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call weierstrass_g3_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_g3_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_p(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_p', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_p(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_p:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_p_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_p_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_p_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_p_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_p_prime(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_p_prime', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_p_prime(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_p_prime:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_p_prime_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_p_prime_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_p_prime_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_p_prime_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    type(reduced_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call reduce_tau(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%tau, dp)
      n = n + 1
      vals(n) = real(aimag(out%tau), dp)
      n = n + 1
      vals(n) = real(out%a, dp)
      n = n + 1
      vals(n) = real(out%b, dp)
      n = n + 1
      vals(n) = real(out%c, dp)
      n = n + 1
      vals(n) = real(out%d, dp)
      n = n + 1
      vals(n) = real(out%eta_root, dp)
    end if
    call compare(unit, 'reduce_tau', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: tau_
    type(reduced_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call reduce_tau(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%tau, dp)
      n = n + 1
      vals(n) = real(aimag(out%tau), dp)
      n = n + 1
      vals(n) = real(out%a, dp)
      n = n + 1
      vals(n) = real(out%b, dp)
      n = n + 1
      vals(n) = real(out%c, dp)
      n = n + 1
      vals(n) = real(out%d, dp)
      n = n + 1
      vals(n) = real(out%eta_root, dp)
    end if
    call compare(unit, 'reduce_tau:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    type(reduced_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call reduce_tau_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%tau, dp)
      n = n + 1
      vals(n) = real(aimag(out%tau), dp)
      n = n + 1
      vals(n) = real(out%a, dp)
      n = n + 1
      vals(n) = real(out%b, dp)
      n = n + 1
      vals(n) = real(out%c, dp)
      n = n + 1
      vals(n) = real(out%d, dp)
      n = n + 1
      vals(n) = real(out%eta_root, dp)
    end if
    call compare(unit, 'reduce_tau_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: tau_
    type(reduced_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call reduce_tau_f32(tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%tau, dp)
      n = n + 1
      vals(n) = real(aimag(out%tau), dp)
      n = n + 1
      vals(n) = real(out%a, dp)
      n = n + 1
      vals(n) = real(out%b, dp)
      n = n + 1
      vals(n) = real(out%c, dp)
      n = n + 1
      vals(n) = real(out%d, dp)
      n = n + 1
      vals(n) = real(out%eta_root, dp)
    end if
    call compare(unit, 'reduce_tau_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: t0
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    type(reduced_t) :: red
    integer(c_int32_t) :: st0
    real(dp) :: vals(32)
    integer :: n
    t0 = cmplx(0.2_dp, 1.1_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call reduce_tau(t0, red, st0)
    call automorphy_factor(red, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'automorphy_factor', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: t0
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    type(reduced_t) :: red
    integer(c_int32_t) :: st0
    real(dp) :: vals(32)
    integer :: n
    t0 = cmplx(0.2_dp, 1.1_dp, dp)
    tau_ = cmplx(nan_dp, 1.1_dp, dp)
    call reduce_tau(t0, red, st0)
    call automorphy_factor(red, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'automorphy_factor:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: t0
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    type(reduced_f32_t) :: red
    integer(c_int32_t) :: st0
    real(dp) :: vals(32)
    integer :: n
    t0 = cmplx(0.2_sp, 1.1_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call reduce_tau_f32(t0, red, st0)
    call automorphy_factor_f32(red, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'automorphy_factor_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: t0
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    type(reduced_f32_t) :: red
    integer(c_int32_t) :: st0
    real(dp) :: vals(32)
    integer :: n
    t0 = cmplx(0.2_sp, 1.1_sp, sp)
    tau_ = cmplx(nan_sp, 1.1_sp, sp)
    call reduce_tau_f32(t0, red, st0)
    call automorphy_factor_f32(red, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'automorphy_factor_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rf(0.8_dp, 1.5_dp, 2.0_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rf', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rf(nan_dp, 1.5_dp, 2.0_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rf:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rf_f32(0.8_sp, 1.5_sp, 2.0_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rf_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rf_f32(nan_sp, 1.5_sp, 2.0_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rf_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rd(0.8_dp, 1.5_dp, 2.0_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rd', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rd(nan_dp, 1.5_dp, 2.0_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rd:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rd_f32(0.8_sp, 1.5_sp, 2.0_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rd_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rd_f32(nan_sp, 1.5_sp, 2.0_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rd_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rc(0.8_dp, 1.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rc', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rc(nan_dp, 1.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rc:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rc_f32(0.8_sp, 1.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rc_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rc_f32(nan_sp, 1.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rc_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipf(0.6_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipf', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipf(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipf:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipf_f32(0.6_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipf_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipf_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipf_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipe_incomplete(0.6_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipe_incomplete', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipe_incomplete(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipe_incomplete:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipe_incomplete_f32(0.6_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipe_incomplete_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellipe_incomplete_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellipe_incomplete_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rj(0.8_dp, 1.5_dp, 2.0_dp, 2.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rj', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rj(nan_dp, 1.5_dp, 2.0_dp, 2.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rj:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rj_f32(0.8_sp, 1.5_sp, 2.0_sp, 2.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rj_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rj_f32(nan_sp, 1.5_sp, 2.0_sp, 2.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rj_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rg(0.8_dp, 1.5_dp, 2.0_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rg', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rg(nan_dp, 1.5_dp, 2.0_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rg:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rg_f32(0.8_sp, 1.5_sp, 2.0_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rg_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call carlson_rg_f32(nan_sp, 1.5_sp, 2.0_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'carlson_rg_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellippi(0.3_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellippi', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellippi(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellippi:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellippi_f32(0.3_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellippi_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellippi_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellippi_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellippi_incomplete(0.3_dp, 0.6_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellippi_incomplete', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellippi_incomplete(nan_dp, 0.6_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellippi_incomplete:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellippi_incomplete_f32(0.3_sp, 0.6_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellippi_incomplete_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call ellippi_incomplete_f32(nan_sp, 0.6_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'ellippi_incomplete_f32:bad', st, vals, n, failures, cases)
  end block
  block
    type(sn_cn_dn_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_cn_dn_any_m(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_any_m', st, vals, n, failures, cases)
  end block
  block
    type(sn_cn_dn_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_cn_dn_any_m(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_any_m:bad', st, vals, n, failures, cases)
  end block
  block
    type(sn_cn_dn_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_cn_dn_any_m_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_any_m_f32', st, vals, n, failures, cases)
  end block
  block
    type(sn_cn_dn_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_cn_dn_any_m_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%sn, dp)
      n = n + 1
      vals(n) = real(out%cn, dp)
      n = n + 1
      vals(n) = real(out%dn, dp)
    end if
    call compare(unit, 'jacobi_sn_cn_dn_any_m_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_any_m(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_sn_any_m', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_any_m(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_sn_any_m:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_any_m_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_sn_any_m_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_sn_any_m_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_sn_any_m_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_cn_any_m(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_cn_any_m', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_cn_any_m(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_cn_any_m:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_cn_any_m_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_cn_any_m_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_cn_any_m_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_cn_any_m_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_dn_any_m(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_dn_any_m', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_dn_any_m(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_dn_any_m:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_dn_any_m_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_dn_any_m_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_dn_any_m_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_dn_any_m_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arcsn(0.8_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arcsn', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arcsn(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arcsn:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arcsn_f32(0.8_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arcsn_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arcsn_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arcsn_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arccn(0.8_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arccn', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arccn(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arccn:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arccn_f32(0.8_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arccn_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arccn_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arccn_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arcdn(0.8_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arcdn', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arcdn(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arcdn:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arcdn_f32(0.8_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arcdn_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_arcdn_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_arcdn_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_epsilon(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_epsilon', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_epsilon(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_epsilon:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_epsilon_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_epsilon_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_epsilon_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_epsilon_f32:bad', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_zeta(0.7_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_zeta', st, vals, n, failures, cases)
  end block
  block
    real(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_zeta(nan_dp, 0.5_dp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_zeta:bad', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_zeta_f32(0.7_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_zeta_f32', st, vals, n, failures, cases)
  end block
  block
    real(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    call jacobi_zeta_f32(nan_sp, 0.5_sp, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
    end if
    call compare(unit, 'jacobi_zeta_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta1_prime(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta1_prime', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta1_prime(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta1_prime:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta1_prime_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta1_prime_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta1_prime_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta1_prime_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta2_prime(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta2_prime', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta2_prime(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta2_prime:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta2_prime_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta2_prime_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta2_prime_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta2_prime_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta3_prime(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta3_prime', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta3_prime(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta3_prime:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta3_prime_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta3_prime_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta3_prime_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta3_prime_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta4_prime(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta4_prime', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: q_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    q_ = cmplx(0.1_dp, 0.05_dp, dp)
    call theta4_prime(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta4_prime:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta4_prime_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta4_prime_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: q_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    q_ = cmplx(0.1_sp, 0.05_sp, sp)
    call theta4_prime_f32(z_, q_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'theta4_prime_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    type(theta_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call theta_tau(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%theta1, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta1), dp)
      n = n + 1
      vals(n) = real(out%theta2, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta2), dp)
      n = n + 1
      vals(n) = real(out%theta3, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta3), dp)
      n = n + 1
      vals(n) = real(out%theta4, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta4), dp)
    end if
    call compare(unit, 'theta_tau', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    type(theta_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call theta_tau(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%theta1, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta1), dp)
      n = n + 1
      vals(n) = real(out%theta2, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta2), dp)
      n = n + 1
      vals(n) = real(out%theta3, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta3), dp)
      n = n + 1
      vals(n) = real(out%theta4, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta4), dp)
    end if
    call compare(unit, 'theta_tau:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    type(theta_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call theta_tau_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%theta1, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta1), dp)
      n = n + 1
      vals(n) = real(out%theta2, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta2), dp)
      n = n + 1
      vals(n) = real(out%theta3, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta3), dp)
      n = n + 1
      vals(n) = real(out%theta4, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta4), dp)
    end if
    call compare(unit, 'theta_tau_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    type(theta_f32_t) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call theta_tau_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out%theta1, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta1), dp)
      n = n + 1
      vals(n) = real(out%theta2, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta2), dp)
      n = n + 1
      vals(n) = real(out%theta3, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta3), dp)
      n = n + 1
      vals(n) = real(out%theta4, dp)
      n = n + 1
      vals(n) = real(aimag(out%theta4), dp)
    end if
    call compare(unit, 'theta_tau_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_zeta(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_zeta', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_zeta(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_zeta:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_zeta_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_zeta_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_zeta_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_zeta_f32:bad', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_sigma(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_sigma', st, vals, n, failures, cases)
  end block
  block
    complex(dp) :: z_
    complex(dp) :: tau_
    complex(dp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_dp, 0.2_dp, dp)
    tau_ = cmplx(0.2_dp, 1.1_dp, dp)
    call weierstrass_sigma(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_sigma:bad', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(0.3_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_sigma_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_sigma_f32', st, vals, n, failures, cases)
  end block
  block
    complex(sp) :: z_
    complex(sp) :: tau_
    complex(sp) :: out
    integer(c_int32_t) :: st
    real(dp) :: vals(32)
    integer :: n
    z_ = cmplx(nan_sp, 0.2_sp, sp)
    tau_ = cmplx(0.2_sp, 1.1_sp, sp)
    call weierstrass_sigma_f32(z_, tau_, out, st)
    n = 0
    vals = 0
    if (st == 0) then
      n = n + 1
      vals(n) = real(out, dp)
      n = n + 1
      vals(n) = real(aimag(out), dp)
    end if
    call compare(unit, 'weierstrass_sigma_f32:bad', st, vals, n, failures, cases)
  end block
  close (unit)
  print '(a,i0,a,i0,a)', 'cases: ', cases, ', failures: ', failures, ''
  if (failures > 0 .or. cases /= 216) stop 1
contains
  subroutine compare(unit, label, st, vals, n, failures, cases)
    use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
    integer, intent(in) :: unit, n
    character(len=*), intent(in) :: label
    integer(c_int32_t), intent(in) :: st
    real(dp), intent(in) :: vals(:)
    integer, intent(inout) :: failures, cases
    character(len=4096) :: line
    character(len=64) :: word
    integer :: ios, code, i, p
    real(dp) :: want(32)
    cases = cases + 1
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) then
      failures = failures + 1
      print '(2a)', 'no reference line for ', label
      return
    end if
    p = index(line, ' ')
    word = line(1:p - 1)
    if (trim(word) /= label) then
      failures = failures + 1
      print '(4a)', 'reference has ', trim(word), ' where the test has ', label
      return
    end if
    read (line(p + 1:), *, iostat=ios) code
    if (ios /= 0 .or. code /= st) then
      failures = failures + 1
      print '(2a,2i4)', 'status differs: ', label, code, st
      return
    end if
    if (st /= 0) then
      if (error_name(st) == '') then
        failures = failures + 1
        print '(2a)', 'no error name for ', label
      end if
      return
    end if
    want = 0
    read (line(p + 1:), *, iostat=ios) code, (want(i), i=1, n)
    if (ios /= 0) then
      failures = failures + 1
      print '(2a)', 'cannot read the reference values of ', label
      return
    end if
    do i = 1, n
      if (.not. (abs(vals(i) - want(i)) <= 0.0_dp .or. (ieee_is_nan(vals(i)) .and. ieee_is_nan(want(i))))) then
        failures = failures + 1
        print '(2a,i0,2es26.17e3)', 'value differs: ', label // ' #', i, vals(i), want(i)
        return
      end if
    end do
  end subroutine compare
end program check
