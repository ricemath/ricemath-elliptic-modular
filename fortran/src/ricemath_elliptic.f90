! Fortran binding of the C library (capi/include/ricemath_elliptic.h).
! Each function is a subroutine: call name(inputs, out, status). status is 0 on success.
! The names ending in _f32 work in single precision. Generated from the header; the text is plain Fortran 2008.
module ricemath_elliptic
  use, intrinsic :: iso_c_binding
  implicit none
  private
  integer, parameter, public :: dp = c_double
  integer, parameter, public :: sp = c_float
  integer(c_int32_t), parameter, public :: ELLIPTIC_OK = 0
  integer(c_int32_t), parameter, public :: ELLIPTIC_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: ELLIPTIC_UNSUPPORTED = 2
  integer(c_int32_t), parameter, public :: ELLIPTIC_NO_VALUE = 3
  integer(c_int32_t), parameter, public :: ELLIPTIC_NO_CONVERGENCE = 4
  integer(c_int32_t), parameter, public :: ELLIPTIC_NULL_POINTER = 5
  integer(c_int32_t), parameter, public :: ELLIPTIC_PANIC = 6
  integer(c_int32_t), parameter, public :: ELLIPTIC_UNKNOWN_ERROR = 7

  type, bind(C) :: c_complex
    real(c_double) :: re, im
  end type c_complex
  type, bind(C) :: c_complex_f32
    real(c_float) :: re, im
  end type c_complex_f32
  type, bind(C) :: c_sn_cn_dn_t
    real(c_double) :: sn
    real(c_double) :: cn
    real(c_double) :: dn
  end type c_sn_cn_dn_t
  type, bind(C) :: c_sn_cn_dn_f32_t
    real(c_float) :: sn
    real(c_float) :: cn
    real(c_float) :: dn
  end type c_sn_cn_dn_f32_t
  type, bind(C) :: c_sn_cn_dn_complex_t
    type(c_complex) :: sn
    type(c_complex) :: cn
    type(c_complex) :: dn
  end type c_sn_cn_dn_complex_t
  type, bind(C) :: c_sn_cn_dn_complex_f32_t
    type(c_complex_f32) :: sn
    type(c_complex_f32) :: cn
    type(c_complex_f32) :: dn
  end type c_sn_cn_dn_complex_f32_t
  type, bind(C) :: c_theta_t
    type(c_complex) :: theta1
    type(c_complex) :: theta2
    type(c_complex) :: theta3
    type(c_complex) :: theta4
  end type c_theta_t
  type, bind(C) :: c_theta_f32_t
    type(c_complex_f32) :: theta1
    type(c_complex_f32) :: theta2
    type(c_complex_f32) :: theta3
    type(c_complex_f32) :: theta4
  end type c_theta_f32_t
  type, bind(C) :: c_reduced_t
    type(c_complex) :: tau
    integer(c_int64_t) :: a
    integer(c_int64_t) :: b
    integer(c_int64_t) :: c
    integer(c_int64_t) :: d
    integer(c_int8_t) :: eta_root
  end type c_reduced_t
  type, bind(C) :: c_reduced_f32_t
    type(c_complex_f32) :: tau
    integer(c_int64_t) :: a
    integer(c_int64_t) :: b
    integer(c_int64_t) :: c
    integer(c_int64_t) :: d
    integer(c_int8_t) :: eta_root
  end type c_reduced_f32_t

  type, public :: sn_cn_dn_t
    real(dp) :: sn = 0
    real(dp) :: cn = 0
    real(dp) :: dn = 0
  end type sn_cn_dn_t
  type, public :: sn_cn_dn_f32_t
    real(sp) :: sn = 0
    real(sp) :: cn = 0
    real(sp) :: dn = 0
  end type sn_cn_dn_f32_t
  type, public :: sn_cn_dn_complex_t
    complex(dp) :: sn = (0, 0)
    complex(dp) :: cn = (0, 0)
    complex(dp) :: dn = (0, 0)
  end type sn_cn_dn_complex_t
  type, public :: sn_cn_dn_complex_f32_t
    complex(sp) :: sn = (0, 0)
    complex(sp) :: cn = (0, 0)
    complex(sp) :: dn = (0, 0)
  end type sn_cn_dn_complex_f32_t
  type, public :: theta_t
    complex(dp) :: theta1 = (0, 0)
    complex(dp) :: theta2 = (0, 0)
    complex(dp) :: theta3 = (0, 0)
    complex(dp) :: theta4 = (0, 0)
  end type theta_t
  type, public :: theta_f32_t
    complex(sp) :: theta1 = (0, 0)
    complex(sp) :: theta2 = (0, 0)
    complex(sp) :: theta3 = (0, 0)
    complex(sp) :: theta4 = (0, 0)
  end type theta_f32_t
  type, public :: reduced_t
    complex(dp) :: tau = (0, 0)
    integer(c_int64_t) :: a = 0
    integer(c_int64_t) :: b = 0
    integer(c_int64_t) :: c = 0
    integer(c_int64_t) :: d = 0
    integer(c_int8_t) :: eta_root = 0
  end type reduced_t
  type, public :: reduced_f32_t
    complex(sp) :: tau = (0, 0)
    integer(c_int64_t) :: a = 0
    integer(c_int64_t) :: b = 0
    integer(c_int64_t) :: c = 0
    integer(c_int64_t) :: d = 0
    integer(c_int8_t) :: eta_root = 0
  end type reduced_f32_t

  ! Curve types: x and y hold the bits of a 64-bit unsigned value in a signed integer.
  type, bind(C), public :: point_t
    integer(c_int32_t) :: infinity = 0
    integer(c_int64_t) :: x = 0
    integer(c_int64_t) :: y = 0
  end type point_t
  type, bind(C), public :: i128_t
    integer(c_int64_t) :: lo = 0
    integer(c_int64_t) :: hi = 0
  end type i128_t
  type, bind(C), public :: fraction_t
    type(i128_t) :: num
    type(i128_t) :: den
  end type fraction_t
  type, bind(C), public :: l_value_t
    real(c_double) :: value = 0
    real(c_double) :: tail_bound = 0
  end type l_value_t

  public :: curve_discriminant, curve_j_invariant, curve_j_invariant_fraction
  public :: curve_is_on_curve, curve_neg, curve_add, curve_double, curve_scalar_mul
  public :: curve_point_count, curve_point_count_legendre, curve_point_count_bsgs
  public :: frobenius_trace, sato_tate_angle, euler_factor, curve_is_prime
  public :: l_coefficients, l_series, l_value_at_1

  public :: ellipk
  public :: ellipk_f32
  public :: ellipe
  public :: ellipe_f32
  public :: nome
  public :: nome_f32
  public :: parameter_from_nome
  public :: parameter_from_nome_f32
  public :: jacobi_sn
  public :: jacobi_sn_f32
  public :: jacobi_cn
  public :: jacobi_cn_f32
  public :: jacobi_dn
  public :: jacobi_dn_f32
  public :: jacobi_am
  public :: jacobi_am_f32
  public :: jacobi_sn_cn_dn
  public :: jacobi_sn_cn_dn_f32
  public :: jacobi_sn_complex
  public :: jacobi_sn_complex_f32
  public :: jacobi_cn_complex
  public :: jacobi_cn_complex_f32
  public :: jacobi_dn_complex
  public :: jacobi_dn_complex_f32
  public :: jacobi_sn_cn_dn_complex
  public :: jacobi_sn_cn_dn_complex_f32
  public :: theta1
  public :: theta1_f32
  public :: theta2
  public :: theta2_f32
  public :: theta3
  public :: theta3_f32
  public :: theta4
  public :: theta4_f32
  public :: dedekind_eta
  public :: dedekind_eta_f32
  public :: eisenstein_e2
  public :: eisenstein_e2_f32
  public :: eisenstein_e4
  public :: eisenstein_e4_f32
  public :: eisenstein_e6
  public :: eisenstein_e6_f32
  public :: modular_discriminant
  public :: modular_discriminant_f32
  public :: klein_j
  public :: klein_j_f32
  public :: weierstrass_g2
  public :: weierstrass_g2_f32
  public :: weierstrass_g3
  public :: weierstrass_g3_f32
  public :: weierstrass_p
  public :: weierstrass_p_f32
  public :: weierstrass_p_prime
  public :: weierstrass_p_prime_f32
  public :: reduce_tau
  public :: reduce_tau_f32
  public :: automorphy_factor
  public :: automorphy_factor_f32
  public :: carlson_rf
  public :: carlson_rf_f32
  public :: carlson_rd
  public :: carlson_rd_f32
  public :: carlson_rc
  public :: carlson_rc_f32
  public :: ellipf
  public :: ellipf_f32
  public :: ellipe_incomplete
  public :: ellipe_incomplete_f32
  public :: carlson_rj
  public :: carlson_rj_f32
  public :: carlson_rg
  public :: carlson_rg_f32
  public :: ellippi
  public :: ellippi_f32
  public :: ellippi_incomplete
  public :: ellippi_incomplete_f32
  public :: jacobi_sn_cn_dn_any_m
  public :: jacobi_sn_cn_dn_any_m_f32
  public :: jacobi_sn_any_m
  public :: jacobi_sn_any_m_f32
  public :: jacobi_cn_any_m
  public :: jacobi_cn_any_m_f32
  public :: jacobi_dn_any_m
  public :: jacobi_dn_any_m_f32
  public :: jacobi_arcsn
  public :: jacobi_arcsn_f32
  public :: jacobi_arccn
  public :: jacobi_arccn_f32
  public :: jacobi_arcdn
  public :: jacobi_arcdn_f32
  public :: jacobi_epsilon
  public :: jacobi_epsilon_f32
  public :: jacobi_zeta
  public :: jacobi_zeta_f32
  public :: theta1_prime
  public :: theta1_prime_f32
  public :: theta2_prime
  public :: theta2_prime_f32
  public :: theta3_prime
  public :: theta3_prime_f32
  public :: theta4_prime
  public :: theta4_prime_f32
  public :: theta_tau
  public :: theta_tau_f32
  public :: weierstrass_zeta
  public :: weierstrass_zeta_f32
  public :: weierstrass_sigma
  public :: weierstrass_sigma_f32
  public :: theta_q_max, reduce_max_steps, error_name, version

  interface
    function c_curve_discriminant(a, b, out, detail) bind(C, name='rm_elliptic_curve_discriminant') result(code)
      import
      integer(c_int64_t), value :: a, b
      type(i128_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_discriminant
    function c_curve_j_invariant(a, b, out, detail) bind(C, name='rm_elliptic_curve_j_invariant') result(code)
      import
      integer(c_int64_t), value :: a, b
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_j_invariant
    function c_curve_j_invariant_fraction(a, b, out, detail) &
        bind(C, name='rm_elliptic_curve_j_invariant_fraction') result(code)
      import
      integer(c_int64_t), value :: a, b
      type(fraction_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_j_invariant_fraction
    function c_curve_is_on_curve(a, b, p, pt, out, detail) bind(C, name='rm_elliptic_curve_is_on_curve') result(code)
      import
      integer(c_int64_t), value :: a, b, p
      type(point_t), value :: pt
      integer(c_int32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_is_on_curve
    function c_curve_neg(a, b, p, pt, out, detail) bind(C, name='rm_elliptic_curve_neg') result(code)
      import
      integer(c_int64_t), value :: a, b, p
      type(point_t), value :: pt
      type(point_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_neg
    function c_curve_add(a, b, p, p1, p2, out, detail) bind(C, name='rm_elliptic_curve_add') result(code)
      import
      integer(c_int64_t), value :: a, b, p
      type(point_t), value :: p1, p2
      type(point_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_add
    function c_curve_double(a, b, p, pt, out, detail) bind(C, name='rm_elliptic_curve_double') result(code)
      import
      integer(c_int64_t), value :: a, b, p
      type(point_t), value :: pt
      type(point_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_double
    function c_curve_scalar_mul(a, b, p, pt, k, out, detail) bind(C, name='rm_elliptic_curve_scalar_mul') result(code)
      import
      integer(c_int64_t), value :: a, b, p, k
      type(point_t), value :: pt
      type(point_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_scalar_mul
    function c_curve_point_count(a, b, p, work, work_len, out, detail) bind(C, name='rm_elliptic_curve_point_count') result(code)
      import
      integer(c_int64_t), value :: a, b, p
      integer(c_int64_t), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int64_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_point_count
    function c_curve_point_count_legendre(a, b, p, out, detail) &
        bind(C, name='rm_elliptic_curve_point_count_legendre') result(code)
      import
      integer(c_int64_t), value :: a, b, p
      integer(c_int64_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_point_count_legendre
    function c_curve_point_count_bsgs(a, b, p, work, work_len, out, detail) &
        bind(C, name='rm_elliptic_curve_point_count_bsgs') result(code)
      import
      integer(c_int64_t), value :: a, b, p
      integer(c_int64_t), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_int64_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_curve_point_count_bsgs
    function c_frobenius_trace(p, count, out, detail) bind(C, name='rm_elliptic_frobenius_trace') result(code)
      import
      integer(c_int64_t), value :: p, count
      integer(c_int64_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_frobenius_trace
    function c_sato_tate_angle(a_p, p, out, detail) bind(C, name='rm_elliptic_sato_tate_angle') result(code)
      import
      integer(c_int64_t), value :: a_p, p
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_sato_tate_angle
    function c_euler_factor(a_p, p, good, s, out, detail) bind(C, name='rm_elliptic_euler_factor') result(code)
      import
      integer(c_int64_t), value :: a_p, p
      integer(c_int32_t), value :: good
      real(c_double), value :: s
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_euler_factor
    function c_curve_point_count_work_len(p) bind(C, name='rm_elliptic_curve_point_count_work_len') result(n)
      import
      integer(c_int64_t), value :: p
      integer(c_size_t) :: n
    end function c_curve_point_count_work_len
    function c_curve_is_prime(n) bind(C, name='rm_elliptic_curve_is_prime') result(r)
      import
      integer(c_int64_t), value :: n
      integer(c_int32_t) :: r
    end function c_curve_is_prime
    function c_l_coefficients(ap, bad, n, out, out_len, detail) bind(C, name='rm_elliptic_l_coefficients') result(code)
      import
      integer(c_int64_t), intent(in) :: ap(*)
      integer(c_int8_t), intent(in) :: bad(*)
      integer(c_size_t), value :: n
      integer(c_int64_t), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_l_coefficients
    function c_l_series(coeffs, n, s, out, detail) bind(C, name='rm_elliptic_l_series') result(code)
      import
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: n
      real(c_double), value :: s
      type(l_value_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_l_series
    function c_l_value_at_1(coeffs, n, conductor, root_number, out, detail) bind(C, name='rm_elliptic_l_value_at_1') result(code)
      import
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: n
      integer(c_int64_t), value :: conductor
      integer(c_int32_t), value :: root_number
      type(l_value_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_l_value_at_1
  end interface

  interface
    function c_ellipk(m, out, detail) bind(C, name='rm_elliptic_ellipk') result(code)
      import
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellipk
    function c_ellipk_f32(m, out, detail) bind(C, name='rm_elliptic_ellipk_f32') result(code)
      import
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellipk_f32
    function c_ellipe(m, out, detail) bind(C, name='rm_elliptic_ellipe') result(code)
      import
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellipe
    function c_ellipe_f32(m, out, detail) bind(C, name='rm_elliptic_ellipe_f32') result(code)
      import
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellipe_f32
    function c_nome(m, out, detail) bind(C, name='rm_elliptic_nome') result(code)
      import
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_nome
    function c_nome_f32(m, out, detail) bind(C, name='rm_elliptic_nome_f32') result(code)
      import
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_nome_f32
    function c_parameter_from_nome(q, out, detail) bind(C, &
      & name='rm_elliptic_parameter_from_nome') result(code)
      import
      real(c_double), value :: q
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_parameter_from_nome
    function c_parameter_from_nome_f32(q, out, detail) bind(C, &
      & name='rm_elliptic_parameter_from_nome_f32') result(code)
      import
      real(c_float), value :: q
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_parameter_from_nome_f32
    function c_jacobi_sn(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_sn') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn
    function c_jacobi_sn_f32(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_sn_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_f32
    function c_jacobi_cn(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_cn') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_cn
    function c_jacobi_cn_f32(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_cn_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_cn_f32
    function c_jacobi_dn(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_dn') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_dn
    function c_jacobi_dn_f32(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_dn_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_dn_f32
    function c_jacobi_am(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_am') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_am
    function c_jacobi_am_f32(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_am_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_am_f32
    function c_jacobi_sn_cn_dn(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_sn_cn_dn') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      type(c_sn_cn_dn_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_cn_dn
    function c_jacobi_sn_cn_dn_f32(u, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_sn_cn_dn_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      type(c_sn_cn_dn_f32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_cn_dn_f32
    function c_jacobi_sn_complex(z, m, out, detail) bind(C, name='rm_elliptic_jacobi_sn_complex') result(code)
      import
      type(c_complex), value :: z
      real(c_double), value :: m
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_complex
    function c_jacobi_sn_complex_f32(z, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_sn_complex_f32') result(code)
      import
      type(c_complex_f32), value :: z
      real(c_float), value :: m
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_complex_f32
    function c_jacobi_cn_complex(z, m, out, detail) bind(C, name='rm_elliptic_jacobi_cn_complex') result(code)
      import
      type(c_complex), value :: z
      real(c_double), value :: m
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_cn_complex
    function c_jacobi_cn_complex_f32(z, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_cn_complex_f32') result(code)
      import
      type(c_complex_f32), value :: z
      real(c_float), value :: m
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_cn_complex_f32
    function c_jacobi_dn_complex(z, m, out, detail) bind(C, name='rm_elliptic_jacobi_dn_complex') result(code)
      import
      type(c_complex), value :: z
      real(c_double), value :: m
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_dn_complex
    function c_jacobi_dn_complex_f32(z, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_dn_complex_f32') result(code)
      import
      type(c_complex_f32), value :: z
      real(c_float), value :: m
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_dn_complex_f32
    function c_jacobi_sn_cn_dn_complex(z, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_sn_cn_dn_complex') result(code)
      import
      type(c_complex), value :: z
      real(c_double), value :: m
      type(c_sn_cn_dn_complex_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_cn_dn_complex
    function c_jacobi_sn_cn_dn_complex_f32(z, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_sn_cn_dn_complex_f32') result(code)
      import
      type(c_complex_f32), value :: z
      real(c_float), value :: m
      type(c_sn_cn_dn_complex_f32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_cn_dn_complex_f32
    function c_theta1(z, q, out, detail) bind(C, name='rm_elliptic_theta1') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: q
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta1
    function c_theta1_f32(z, q, out, detail) bind(C, name='rm_elliptic_theta1_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: q
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta1_f32
    function c_theta2(z, q, out, detail) bind(C, name='rm_elliptic_theta2') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: q
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta2
    function c_theta2_f32(z, q, out, detail) bind(C, name='rm_elliptic_theta2_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: q
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta2_f32
    function c_theta3(z, q, out, detail) bind(C, name='rm_elliptic_theta3') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: q
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta3
    function c_theta3_f32(z, q, out, detail) bind(C, name='rm_elliptic_theta3_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: q
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta3_f32
    function c_theta4(z, q, out, detail) bind(C, name='rm_elliptic_theta4') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: q
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta4
    function c_theta4_f32(z, q, out, detail) bind(C, name='rm_elliptic_theta4_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: q
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta4_f32
    function c_dedekind_eta(tau, out, detail) bind(C, name='rm_elliptic_dedekind_eta') result(code)
      import
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_dedekind_eta
    function c_dedekind_eta_f32(tau, out, detail) bind(C, name='rm_elliptic_dedekind_eta_f32') result(code)
      import
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_dedekind_eta_f32
    function c_eisenstein_e2(tau, out, detail) bind(C, name='rm_elliptic_eisenstein_e2') result(code)
      import
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_eisenstein_e2
    function c_eisenstein_e2_f32(tau, out, detail) bind(C, name='rm_elliptic_eisenstein_e2_f32') result(code)
      import
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_eisenstein_e2_f32
    function c_eisenstein_e4(tau, out, detail) bind(C, name='rm_elliptic_eisenstein_e4') result(code)
      import
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_eisenstein_e4
    function c_eisenstein_e4_f32(tau, out, detail) bind(C, name='rm_elliptic_eisenstein_e4_f32') result(code)
      import
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_eisenstein_e4_f32
    function c_eisenstein_e6(tau, out, detail) bind(C, name='rm_elliptic_eisenstein_e6') result(code)
      import
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_eisenstein_e6
    function c_eisenstein_e6_f32(tau, out, detail) bind(C, name='rm_elliptic_eisenstein_e6_f32') result(code)
      import
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_eisenstein_e6_f32
    function c_modular_discriminant(tau, out, detail) bind(C, &
      & name='rm_elliptic_modular_discriminant') result(code)
      import
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_modular_discriminant
    function c_modular_discriminant_f32(tau, out, detail) bind(C, &
      & name='rm_elliptic_modular_discriminant_f32') result(code)
      import
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_modular_discriminant_f32
    function c_klein_j(tau, out, detail) bind(C, name='rm_elliptic_klein_j') result(code)
      import
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_klein_j
    function c_klein_j_f32(tau, out, detail) bind(C, name='rm_elliptic_klein_j_f32') result(code)
      import
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_klein_j_f32
    function c_weierstrass_g2(tau, out, detail) bind(C, name='rm_elliptic_weierstrass_g2') result(code)
      import
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_g2
    function c_weierstrass_g2_f32(tau, out, detail) bind(C, &
      & name='rm_elliptic_weierstrass_g2_f32') result(code)
      import
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_g2_f32
    function c_weierstrass_g3(tau, out, detail) bind(C, name='rm_elliptic_weierstrass_g3') result(code)
      import
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_g3
    function c_weierstrass_g3_f32(tau, out, detail) bind(C, &
      & name='rm_elliptic_weierstrass_g3_f32') result(code)
      import
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_g3_f32
    function c_weierstrass_p(z, tau, out, detail) bind(C, name='rm_elliptic_weierstrass_p') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_p
    function c_weierstrass_p_f32(z, tau, out, detail) bind(C, &
      & name='rm_elliptic_weierstrass_p_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_p_f32
    function c_weierstrass_p_prime(z, tau, out, detail) bind(C, &
      & name='rm_elliptic_weierstrass_p_prime') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_p_prime
    function c_weierstrass_p_prime_f32(z, tau, out, detail) bind(C, &
      & name='rm_elliptic_weierstrass_p_prime_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_p_prime_f32
    function c_reduce_tau(tau, out, detail) bind(C, name='rm_elliptic_reduce_tau') result(code)
      import
      type(c_complex), value :: tau
      type(c_reduced_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_reduce_tau
    function c_reduce_tau_f32(tau, out, detail) bind(C, name='rm_elliptic_reduce_tau_f32') result(code)
      import
      type(c_complex_f32), value :: tau
      type(c_reduced_f32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_reduce_tau_f32
    function c_automorphy_factor(r, tau, out, detail) bind(C, &
      & name='rm_elliptic_automorphy_factor') result(code)
      import
      type(c_reduced_t), intent(in) :: r
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_automorphy_factor
    function c_automorphy_factor_f32(r, tau, out, detail) bind(C, &
      & name='rm_elliptic_automorphy_factor_f32') result(code)
      import
      type(c_reduced_f32_t), intent(in) :: r
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_automorphy_factor_f32
    function c_carlson_rf(x, y, z, out, detail) bind(C, name='rm_elliptic_carlson_rf') result(code)
      import
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), value :: z
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rf
    function c_carlson_rf_f32(x, y, z, out, detail) bind(C, name='rm_elliptic_carlson_rf_f32') result(code)
      import
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), value :: z
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rf_f32
    function c_carlson_rd(x, y, z, out, detail) bind(C, name='rm_elliptic_carlson_rd') result(code)
      import
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), value :: z
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rd
    function c_carlson_rd_f32(x, y, z, out, detail) bind(C, name='rm_elliptic_carlson_rd_f32') result(code)
      import
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), value :: z
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rd_f32
    function c_carlson_rc(x, y, out, detail) bind(C, name='rm_elliptic_carlson_rc') result(code)
      import
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rc
    function c_carlson_rc_f32(x, y, out, detail) bind(C, name='rm_elliptic_carlson_rc_f32') result(code)
      import
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rc_f32
    function c_ellipf(phi, m, out, detail) bind(C, name='rm_elliptic_ellipf') result(code)
      import
      real(c_double), value :: phi
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellipf
    function c_ellipf_f32(phi, m, out, detail) bind(C, name='rm_elliptic_ellipf_f32') result(code)
      import
      real(c_float), value :: phi
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellipf_f32
    function c_ellipe_incomplete(phi, m, out, detail) bind(C, &
      & name='rm_elliptic_ellipe_incomplete') result(code)
      import
      real(c_double), value :: phi
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellipe_incomplete
    function c_ellipe_incomplete_f32(phi, m, out, detail) bind(C, &
      & name='rm_elliptic_ellipe_incomplete_f32') result(code)
      import
      real(c_float), value :: phi
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellipe_incomplete_f32
    function c_carlson_rj(x, y, z, p, out, detail) bind(C, name='rm_elliptic_carlson_rj') result(code)
      import
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), value :: z
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rj
    function c_carlson_rj_f32(x, y, z, p, out, detail) bind(C, name='rm_elliptic_carlson_rj_f32') result(code)
      import
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), value :: z
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rj_f32
    function c_carlson_rg(x, y, z, out, detail) bind(C, name='rm_elliptic_carlson_rg') result(code)
      import
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), value :: z
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rg
    function c_carlson_rg_f32(x, y, z, out, detail) bind(C, name='rm_elliptic_carlson_rg_f32') result(code)
      import
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), value :: z
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_carlson_rg_f32
    function c_ellippi(n, m, out, detail) bind(C, name='rm_elliptic_ellippi') result(code)
      import
      real(c_double), value :: n
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellippi
    function c_ellippi_f32(n, m, out, detail) bind(C, name='rm_elliptic_ellippi_f32') result(code)
      import
      real(c_float), value :: n
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellippi_f32
    function c_ellippi_incomplete(n, phi, m, out, detail) bind(C, &
      & name='rm_elliptic_ellippi_incomplete') result(code)
      import
      real(c_double), value :: n
      real(c_double), value :: phi
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellippi_incomplete
    function c_ellippi_incomplete_f32(n, phi, m, out, detail) bind(C, &
      & name='rm_elliptic_ellippi_incomplete_f32') result(code)
      import
      real(c_float), value :: n
      real(c_float), value :: phi
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_ellippi_incomplete_f32
    function c_jacobi_sn_cn_dn_any_m(u, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_sn_cn_dn_any_m') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      type(c_sn_cn_dn_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_cn_dn_any_m
    function c_jacobi_sn_cn_dn_any_m_f32(u, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_sn_cn_dn_any_m_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      type(c_sn_cn_dn_f32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_cn_dn_any_m_f32
    function c_jacobi_sn_any_m(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_sn_any_m') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_any_m
    function c_jacobi_sn_any_m_f32(u, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_sn_any_m_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_sn_any_m_f32
    function c_jacobi_cn_any_m(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_cn_any_m') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_cn_any_m
    function c_jacobi_cn_any_m_f32(u, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_cn_any_m_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_cn_any_m_f32
    function c_jacobi_dn_any_m(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_dn_any_m') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_dn_any_m
    function c_jacobi_dn_any_m_f32(u, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_dn_any_m_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_dn_any_m_f32
    function c_jacobi_arcsn(x, m, out, detail) bind(C, name='rm_elliptic_jacobi_arcsn') result(code)
      import
      real(c_double), value :: x
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_arcsn
    function c_jacobi_arcsn_f32(x, m, out, detail) bind(C, name='rm_elliptic_jacobi_arcsn_f32') result(code)
      import
      real(c_float), value :: x
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_arcsn_f32
    function c_jacobi_arccn(x, m, out, detail) bind(C, name='rm_elliptic_jacobi_arccn') result(code)
      import
      real(c_double), value :: x
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_arccn
    function c_jacobi_arccn_f32(x, m, out, detail) bind(C, name='rm_elliptic_jacobi_arccn_f32') result(code)
      import
      real(c_float), value :: x
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_arccn_f32
    function c_jacobi_arcdn(x, m, out, detail) bind(C, name='rm_elliptic_jacobi_arcdn') result(code)
      import
      real(c_double), value :: x
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_arcdn
    function c_jacobi_arcdn_f32(x, m, out, detail) bind(C, name='rm_elliptic_jacobi_arcdn_f32') result(code)
      import
      real(c_float), value :: x
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_arcdn_f32
    function c_jacobi_epsilon(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_epsilon') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_epsilon
    function c_jacobi_epsilon_f32(u, m, out, detail) bind(C, &
      & name='rm_elliptic_jacobi_epsilon_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_epsilon_f32
    function c_jacobi_zeta(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_zeta') result(code)
      import
      real(c_double), value :: u
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_zeta
    function c_jacobi_zeta_f32(u, m, out, detail) bind(C, name='rm_elliptic_jacobi_zeta_f32') result(code)
      import
      real(c_float), value :: u
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_zeta_f32
    function c_theta1_prime(z, q, out, detail) bind(C, name='rm_elliptic_theta1_prime') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: q
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta1_prime
    function c_theta1_prime_f32(z, q, out, detail) bind(C, name='rm_elliptic_theta1_prime_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: q
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta1_prime_f32
    function c_theta2_prime(z, q, out, detail) bind(C, name='rm_elliptic_theta2_prime') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: q
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta2_prime
    function c_theta2_prime_f32(z, q, out, detail) bind(C, name='rm_elliptic_theta2_prime_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: q
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta2_prime_f32
    function c_theta3_prime(z, q, out, detail) bind(C, name='rm_elliptic_theta3_prime') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: q
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta3_prime
    function c_theta3_prime_f32(z, q, out, detail) bind(C, name='rm_elliptic_theta3_prime_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: q
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta3_prime_f32
    function c_theta4_prime(z, q, out, detail) bind(C, name='rm_elliptic_theta4_prime') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: q
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta4_prime
    function c_theta4_prime_f32(z, q, out, detail) bind(C, name='rm_elliptic_theta4_prime_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: q
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta4_prime_f32
    function c_theta_tau(z, tau, out, detail) bind(C, name='rm_elliptic_theta_tau') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: tau
      type(c_theta_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta_tau
    function c_theta_tau_f32(z, tau, out, detail) bind(C, name='rm_elliptic_theta_tau_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: tau
      type(c_theta_f32_t), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_theta_tau_f32
    function c_weierstrass_zeta(z, tau, out, detail) bind(C, name='rm_elliptic_weierstrass_zeta') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_zeta
    function c_weierstrass_zeta_f32(z, tau, out, detail) bind(C, &
      & name='rm_elliptic_weierstrass_zeta_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_zeta_f32
    function c_weierstrass_sigma(z, tau, out, detail) bind(C, &
      & name='rm_elliptic_weierstrass_sigma') result(code)
      import
      type(c_complex), value :: z
      type(c_complex), value :: tau
      type(c_complex), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_sigma
    function c_weierstrass_sigma_f32(z, tau, out, detail) bind(C, &
      & name='rm_elliptic_weierstrass_sigma_f32') result(code)
      import
      type(c_complex_f32), value :: z
      type(c_complex_f32), value :: tau
      type(c_complex_f32), intent(out) :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: code
    end function c_weierstrass_sigma_f32
    function c_theta_q_max() bind(C, name='rm_elliptic_theta_q_max') result(r)
      import
      real(c_double) :: r
    end function c_theta_q_max
    function c_reduce_max_steps() bind(C, name='rm_elliptic_reduce_max_steps') result(r)
      import
      integer(c_size_t) :: r
    end function c_reduce_max_steps
    function c_error_kind_name(code) bind(C, name='rm_elliptic_error_kind_name') result(p)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: p
    end function c_error_kind_name
    function c_version() bind(C, name='rm_elliptic_version') result(p)
      import
      type(c_ptr) :: p
    end function c_version
  end interface

contains

  function theta_q_max() result(r)
    real(dp) :: r
    r = c_theta_q_max()
  end function theta_q_max

  function reduce_max_steps() result(r)
    integer(c_size_t) :: r
    r = c_reduce_max_steps()
  end function reduce_max_steps

  function from_c_string(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, chars, [256])
    n = 0
    do while (n < 256)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(chars(1:n), s)
  end function from_c_string

  function error_name(status) result(s)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: s
    s = from_c_string(c_error_kind_name(status))
  end function error_name

  function version() result(s)
    character(len=:), allocatable :: s
    s = from_c_string(c_version())
  end function version

  subroutine ellipk(m, out, status)
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellipk(m, out, c_null_ptr)
  end subroutine ellipk

  subroutine ellipk_f32(m, out, status)
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellipk_f32(m, out, c_null_ptr)
  end subroutine ellipk_f32

  subroutine ellipe(m, out, status)
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellipe(m, out, c_null_ptr)
  end subroutine ellipe

  subroutine ellipe_f32(m, out, status)
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellipe_f32(m, out, c_null_ptr)
  end subroutine ellipe_f32

  subroutine nome(m, out, status)
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_nome(m, out, c_null_ptr)
  end subroutine nome

  subroutine nome_f32(m, out, status)
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_nome_f32(m, out, c_null_ptr)
  end subroutine nome_f32

  subroutine parameter_from_nome(q, out, status)
    real(dp), intent(in) :: q
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_parameter_from_nome(q, out, c_null_ptr)
  end subroutine parameter_from_nome

  subroutine parameter_from_nome_f32(q, out, status)
    real(sp), intent(in) :: q
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_parameter_from_nome_f32(q, out, c_null_ptr)
  end subroutine parameter_from_nome_f32

  subroutine jacobi_sn(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn(u, m, out, c_null_ptr)
  end subroutine jacobi_sn

  subroutine jacobi_sn_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_f32(u, m, out, c_null_ptr)
  end subroutine jacobi_sn_f32

  subroutine jacobi_cn(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_cn(u, m, out, c_null_ptr)
  end subroutine jacobi_cn

  subroutine jacobi_cn_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_cn_f32(u, m, out, c_null_ptr)
  end subroutine jacobi_cn_f32

  subroutine jacobi_dn(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_dn(u, m, out, c_null_ptr)
  end subroutine jacobi_dn

  subroutine jacobi_dn_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_dn_f32(u, m, out, c_null_ptr)
  end subroutine jacobi_dn_f32

  subroutine jacobi_am(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_am(u, m, out, c_null_ptr)
  end subroutine jacobi_am

  subroutine jacobi_am_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_am_f32(u, m, out, c_null_ptr)
  end subroutine jacobi_am_f32

  subroutine jacobi_sn_cn_dn(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    type(sn_cn_dn_t), intent(out) :: out
    type(c_sn_cn_dn_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_cn_dn(u, m, cout, c_null_ptr)
    if (status /= 0) return
    out%sn = cout%sn
    out%cn = cout%cn
    out%dn = cout%dn
  end subroutine jacobi_sn_cn_dn

  subroutine jacobi_sn_cn_dn_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    type(sn_cn_dn_f32_t), intent(out) :: out
    type(c_sn_cn_dn_f32_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_cn_dn_f32(u, m, cout, c_null_ptr)
    if (status /= 0) return
    out%sn = cout%sn
    out%cn = cout%cn
    out%dn = cout%dn
  end subroutine jacobi_sn_cn_dn_f32

  subroutine jacobi_sn_complex(z, m, out, status)
    complex(dp), intent(in) :: z
    real(dp), intent(in) :: m
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_complex(c_complex(real(z, dp), aimag(z)), m, cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine jacobi_sn_complex

  subroutine jacobi_sn_complex_f32(z, m, out, status)
    complex(sp), intent(in) :: z
    real(sp), intent(in) :: m
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_complex_f32(c_complex_f32(real(z, sp), aimag(z)), m, cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine jacobi_sn_complex_f32

  subroutine jacobi_cn_complex(z, m, out, status)
    complex(dp), intent(in) :: z
    real(dp), intent(in) :: m
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_cn_complex(c_complex(real(z, dp), aimag(z)), m, cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine jacobi_cn_complex

  subroutine jacobi_cn_complex_f32(z, m, out, status)
    complex(sp), intent(in) :: z
    real(sp), intent(in) :: m
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_cn_complex_f32(c_complex_f32(real(z, sp), aimag(z)), m, cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine jacobi_cn_complex_f32

  subroutine jacobi_dn_complex(z, m, out, status)
    complex(dp), intent(in) :: z
    real(dp), intent(in) :: m
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_dn_complex(c_complex(real(z, dp), aimag(z)), m, cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine jacobi_dn_complex

  subroutine jacobi_dn_complex_f32(z, m, out, status)
    complex(sp), intent(in) :: z
    real(sp), intent(in) :: m
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_dn_complex_f32(c_complex_f32(real(z, sp), aimag(z)), m, cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine jacobi_dn_complex_f32

  subroutine jacobi_sn_cn_dn_complex(z, m, out, status)
    complex(dp), intent(in) :: z
    real(dp), intent(in) :: m
    type(sn_cn_dn_complex_t), intent(out) :: out
    type(c_sn_cn_dn_complex_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_cn_dn_complex(c_complex(real(z, dp), aimag(z)), m, cout, c_null_ptr)
    if (status /= 0) return
    out%sn = cmplx(cout%sn%re, cout%sn%im, dp)
    out%cn = cmplx(cout%cn%re, cout%cn%im, dp)
    out%dn = cmplx(cout%dn%re, cout%dn%im, dp)
  end subroutine jacobi_sn_cn_dn_complex

  subroutine jacobi_sn_cn_dn_complex_f32(z, m, out, status)
    complex(sp), intent(in) :: z
    real(sp), intent(in) :: m
    type(sn_cn_dn_complex_f32_t), intent(out) :: out
    type(c_sn_cn_dn_complex_f32_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_cn_dn_complex_f32(c_complex_f32(real(z, sp), aimag(z)), m, cout, c_null_ptr)
    if (status /= 0) return
    out%sn = cmplx(cout%sn%re, cout%sn%im, sp)
    out%cn = cmplx(cout%cn%re, cout%cn%im, sp)
    out%dn = cmplx(cout%dn%re, cout%dn%im, sp)
  end subroutine jacobi_sn_cn_dn_complex_f32

  subroutine theta1(z, q, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: q
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta1(c_complex(real(z, dp), aimag(z)), c_complex(real(q, dp), aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine theta1

  subroutine theta1_f32(z, q, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: q
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta1_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(q, sp), &
      & aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine theta1_f32

  subroutine theta2(z, q, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: q
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta2(c_complex(real(z, dp), aimag(z)), c_complex(real(q, dp), aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine theta2

  subroutine theta2_f32(z, q, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: q
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta2_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(q, sp), &
      & aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine theta2_f32

  subroutine theta3(z, q, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: q
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta3(c_complex(real(z, dp), aimag(z)), c_complex(real(q, dp), aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine theta3

  subroutine theta3_f32(z, q, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: q
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta3_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(q, sp), &
      & aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine theta3_f32

  subroutine theta4(z, q, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: q
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta4(c_complex(real(z, dp), aimag(z)), c_complex(real(q, dp), aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine theta4

  subroutine theta4_f32(z, q, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: q
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta4_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(q, sp), &
      & aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine theta4_f32

  subroutine dedekind_eta(tau, out, status)
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_dedekind_eta(c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine dedekind_eta

  subroutine dedekind_eta_f32(tau, out, status)
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_dedekind_eta_f32(c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine dedekind_eta_f32

  subroutine eisenstein_e2(tau, out, status)
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_eisenstein_e2(c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine eisenstein_e2

  subroutine eisenstein_e2_f32(tau, out, status)
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_eisenstein_e2_f32(c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine eisenstein_e2_f32

  subroutine eisenstein_e4(tau, out, status)
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_eisenstein_e4(c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine eisenstein_e4

  subroutine eisenstein_e4_f32(tau, out, status)
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_eisenstein_e4_f32(c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine eisenstein_e4_f32

  subroutine eisenstein_e6(tau, out, status)
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_eisenstein_e6(c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine eisenstein_e6

  subroutine eisenstein_e6_f32(tau, out, status)
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_eisenstein_e6_f32(c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine eisenstein_e6_f32

  subroutine modular_discriminant(tau, out, status)
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_modular_discriminant(c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine modular_discriminant

  subroutine modular_discriminant_f32(tau, out, status)
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_modular_discriminant_f32(c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine modular_discriminant_f32

  subroutine klein_j(tau, out, status)
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_klein_j(c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine klein_j

  subroutine klein_j_f32(tau, out, status)
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_klein_j_f32(c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine klein_j_f32

  subroutine weierstrass_g2(tau, out, status)
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_g2(c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine weierstrass_g2

  subroutine weierstrass_g2_f32(tau, out, status)
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_g2_f32(c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine weierstrass_g2_f32

  subroutine weierstrass_g3(tau, out, status)
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_g3(c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine weierstrass_g3

  subroutine weierstrass_g3_f32(tau, out, status)
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_g3_f32(c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine weierstrass_g3_f32

  subroutine weierstrass_p(z, tau, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_p(c_complex(real(z, dp), aimag(z)), c_complex(real(tau, dp), &
      & aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine weierstrass_p

  subroutine weierstrass_p_f32(z, tau, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_p_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(tau, sp), &
      & aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine weierstrass_p_f32

  subroutine weierstrass_p_prime(z, tau, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_p_prime(c_complex(real(z, dp), aimag(z)), c_complex(real(tau, dp), &
      & aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine weierstrass_p_prime

  subroutine weierstrass_p_prime_f32(z, tau, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_p_prime_f32(c_complex_f32(real(z, sp), aimag(z)), &
      & c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine weierstrass_p_prime_f32

  subroutine reduce_tau(tau, out, status)
    complex(dp), intent(in) :: tau
    type(reduced_t), intent(out) :: out
    type(c_reduced_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_reduce_tau(c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out%tau = cmplx(cout%tau%re, cout%tau%im, dp)
    out%a = cout%a
    out%b = cout%b
    out%c = cout%c
    out%d = cout%d
    out%eta_root = cout%eta_root
  end subroutine reduce_tau

  subroutine reduce_tau_f32(tau, out, status)
    complex(sp), intent(in) :: tau
    type(reduced_f32_t), intent(out) :: out
    type(c_reduced_f32_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_reduce_tau_f32(c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out%tau = cmplx(cout%tau%re, cout%tau%im, sp)
    out%a = cout%a
    out%b = cout%b
    out%c = cout%c
    out%d = cout%d
    out%eta_root = cout%eta_root
  end subroutine reduce_tau_f32

  subroutine automorphy_factor(r, tau, out, status)
    type(reduced_t), intent(in) :: r
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    type(c_reduced_t) :: cin
    cin%tau = c_complex(real(r%tau, dp), aimag(r%tau))
    cin%a = r%a
    cin%b = r%b
    cin%c = r%c
    cin%d = r%d
    cin%eta_root = r%eta_root
    status = c_automorphy_factor(cin, c_complex(real(tau, dp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine automorphy_factor

  subroutine automorphy_factor_f32(r, tau, out, status)
    type(reduced_f32_t), intent(in) :: r
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    type(c_reduced_f32_t) :: cin
    cin%tau = c_complex_f32(real(r%tau, sp), aimag(r%tau))
    cin%a = r%a
    cin%b = r%b
    cin%c = r%c
    cin%d = r%d
    cin%eta_root = r%eta_root
    status = c_automorphy_factor_f32(cin, c_complex_f32(real(tau, sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine automorphy_factor_f32

  subroutine carlson_rf(x, y, z, out, status)
    real(dp), intent(in) :: x
    real(dp), intent(in) :: y
    real(dp), intent(in) :: z
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rf(x, y, z, out, c_null_ptr)
  end subroutine carlson_rf

  subroutine carlson_rf_f32(x, y, z, out, status)
    real(sp), intent(in) :: x
    real(sp), intent(in) :: y
    real(sp), intent(in) :: z
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rf_f32(x, y, z, out, c_null_ptr)
  end subroutine carlson_rf_f32

  subroutine carlson_rd(x, y, z, out, status)
    real(dp), intent(in) :: x
    real(dp), intent(in) :: y
    real(dp), intent(in) :: z
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rd(x, y, z, out, c_null_ptr)
  end subroutine carlson_rd

  subroutine carlson_rd_f32(x, y, z, out, status)
    real(sp), intent(in) :: x
    real(sp), intent(in) :: y
    real(sp), intent(in) :: z
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rd_f32(x, y, z, out, c_null_ptr)
  end subroutine carlson_rd_f32

  subroutine carlson_rc(x, y, out, status)
    real(dp), intent(in) :: x
    real(dp), intent(in) :: y
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rc(x, y, out, c_null_ptr)
  end subroutine carlson_rc

  subroutine carlson_rc_f32(x, y, out, status)
    real(sp), intent(in) :: x
    real(sp), intent(in) :: y
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rc_f32(x, y, out, c_null_ptr)
  end subroutine carlson_rc_f32

  subroutine ellipf(phi, m, out, status)
    real(dp), intent(in) :: phi
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellipf(phi, m, out, c_null_ptr)
  end subroutine ellipf

  subroutine ellipf_f32(phi, m, out, status)
    real(sp), intent(in) :: phi
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellipf_f32(phi, m, out, c_null_ptr)
  end subroutine ellipf_f32

  subroutine ellipe_incomplete(phi, m, out, status)
    real(dp), intent(in) :: phi
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellipe_incomplete(phi, m, out, c_null_ptr)
  end subroutine ellipe_incomplete

  subroutine ellipe_incomplete_f32(phi, m, out, status)
    real(sp), intent(in) :: phi
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellipe_incomplete_f32(phi, m, out, c_null_ptr)
  end subroutine ellipe_incomplete_f32

  subroutine carlson_rj(x, y, z, p, out, status)
    real(dp), intent(in) :: x
    real(dp), intent(in) :: y
    real(dp), intent(in) :: z
    real(dp), intent(in) :: p
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rj(x, y, z, p, out, c_null_ptr)
  end subroutine carlson_rj

  subroutine carlson_rj_f32(x, y, z, p, out, status)
    real(sp), intent(in) :: x
    real(sp), intent(in) :: y
    real(sp), intent(in) :: z
    real(sp), intent(in) :: p
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rj_f32(x, y, z, p, out, c_null_ptr)
  end subroutine carlson_rj_f32

  subroutine carlson_rg(x, y, z, out, status)
    real(dp), intent(in) :: x
    real(dp), intent(in) :: y
    real(dp), intent(in) :: z
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rg(x, y, z, out, c_null_ptr)
  end subroutine carlson_rg

  subroutine carlson_rg_f32(x, y, z, out, status)
    real(sp), intent(in) :: x
    real(sp), intent(in) :: y
    real(sp), intent(in) :: z
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_carlson_rg_f32(x, y, z, out, c_null_ptr)
  end subroutine carlson_rg_f32

  subroutine ellippi(n, m, out, status)
    real(dp), intent(in) :: n
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellippi(n, m, out, c_null_ptr)
  end subroutine ellippi

  subroutine ellippi_f32(n, m, out, status)
    real(sp), intent(in) :: n
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellippi_f32(n, m, out, c_null_ptr)
  end subroutine ellippi_f32

  subroutine ellippi_incomplete(n, phi, m, out, status)
    real(dp), intent(in) :: n
    real(dp), intent(in) :: phi
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellippi_incomplete(n, phi, m, out, c_null_ptr)
  end subroutine ellippi_incomplete

  subroutine ellippi_incomplete_f32(n, phi, m, out, status)
    real(sp), intent(in) :: n
    real(sp), intent(in) :: phi
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_ellippi_incomplete_f32(n, phi, m, out, c_null_ptr)
  end subroutine ellippi_incomplete_f32

  subroutine jacobi_sn_cn_dn_any_m(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    type(sn_cn_dn_t), intent(out) :: out
    type(c_sn_cn_dn_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_cn_dn_any_m(u, m, cout, c_null_ptr)
    if (status /= 0) return
    out%sn = cout%sn
    out%cn = cout%cn
    out%dn = cout%dn
  end subroutine jacobi_sn_cn_dn_any_m

  subroutine jacobi_sn_cn_dn_any_m_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    type(sn_cn_dn_f32_t), intent(out) :: out
    type(c_sn_cn_dn_f32_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_cn_dn_any_m_f32(u, m, cout, c_null_ptr)
    if (status /= 0) return
    out%sn = cout%sn
    out%cn = cout%cn
    out%dn = cout%dn
  end subroutine jacobi_sn_cn_dn_any_m_f32

  subroutine jacobi_sn_any_m(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_any_m(u, m, out, c_null_ptr)
  end subroutine jacobi_sn_any_m

  subroutine jacobi_sn_any_m_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_sn_any_m_f32(u, m, out, c_null_ptr)
  end subroutine jacobi_sn_any_m_f32

  subroutine jacobi_cn_any_m(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_cn_any_m(u, m, out, c_null_ptr)
  end subroutine jacobi_cn_any_m

  subroutine jacobi_cn_any_m_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_cn_any_m_f32(u, m, out, c_null_ptr)
  end subroutine jacobi_cn_any_m_f32

  subroutine jacobi_dn_any_m(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_dn_any_m(u, m, out, c_null_ptr)
  end subroutine jacobi_dn_any_m

  subroutine jacobi_dn_any_m_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_dn_any_m_f32(u, m, out, c_null_ptr)
  end subroutine jacobi_dn_any_m_f32

  subroutine jacobi_arcsn(x, m, out, status)
    real(dp), intent(in) :: x
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_arcsn(x, m, out, c_null_ptr)
  end subroutine jacobi_arcsn

  subroutine jacobi_arcsn_f32(x, m, out, status)
    real(sp), intent(in) :: x
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_arcsn_f32(x, m, out, c_null_ptr)
  end subroutine jacobi_arcsn_f32

  subroutine jacobi_arccn(x, m, out, status)
    real(dp), intent(in) :: x
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_arccn(x, m, out, c_null_ptr)
  end subroutine jacobi_arccn

  subroutine jacobi_arccn_f32(x, m, out, status)
    real(sp), intent(in) :: x
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_arccn_f32(x, m, out, c_null_ptr)
  end subroutine jacobi_arccn_f32

  subroutine jacobi_arcdn(x, m, out, status)
    real(dp), intent(in) :: x
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_arcdn(x, m, out, c_null_ptr)
  end subroutine jacobi_arcdn

  subroutine jacobi_arcdn_f32(x, m, out, status)
    real(sp), intent(in) :: x
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_arcdn_f32(x, m, out, c_null_ptr)
  end subroutine jacobi_arcdn_f32

  subroutine jacobi_epsilon(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_epsilon(u, m, out, c_null_ptr)
  end subroutine jacobi_epsilon

  subroutine jacobi_epsilon_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_epsilon_f32(u, m, out, c_null_ptr)
  end subroutine jacobi_epsilon_f32

  subroutine jacobi_zeta(u, m, out, status)
    real(dp), intent(in) :: u
    real(dp), intent(in) :: m
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_zeta(u, m, out, c_null_ptr)
  end subroutine jacobi_zeta

  subroutine jacobi_zeta_f32(u, m, out, status)
    real(sp), intent(in) :: u
    real(sp), intent(in) :: m
    real(sp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_jacobi_zeta_f32(u, m, out, c_null_ptr)
  end subroutine jacobi_zeta_f32

  subroutine theta1_prime(z, q, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: q
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta1_prime(c_complex(real(z, dp), aimag(z)), c_complex(real(q, dp), aimag(q)), &
      & cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine theta1_prime

  subroutine theta1_prime_f32(z, q, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: q
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta1_prime_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(q, sp), &
      & aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine theta1_prime_f32

  subroutine theta2_prime(z, q, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: q
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta2_prime(c_complex(real(z, dp), aimag(z)), c_complex(real(q, dp), aimag(q)), &
      & cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine theta2_prime

  subroutine theta2_prime_f32(z, q, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: q
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta2_prime_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(q, sp), &
      & aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine theta2_prime_f32

  subroutine theta3_prime(z, q, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: q
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta3_prime(c_complex(real(z, dp), aimag(z)), c_complex(real(q, dp), aimag(q)), &
      & cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine theta3_prime

  subroutine theta3_prime_f32(z, q, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: q
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta3_prime_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(q, sp), &
      & aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine theta3_prime_f32

  subroutine theta4_prime(z, q, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: q
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta4_prime(c_complex(real(z, dp), aimag(z)), c_complex(real(q, dp), aimag(q)), &
      & cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine theta4_prime

  subroutine theta4_prime_f32(z, q, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: q
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta4_prime_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(q, sp), &
      & aimag(q)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine theta4_prime_f32

  subroutine theta_tau(z, tau, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: tau
    type(theta_t), intent(out) :: out
    type(c_theta_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta_tau(c_complex(real(z, dp), aimag(z)), c_complex(real(tau, dp), aimag(tau)), &
      & cout, c_null_ptr)
    if (status /= 0) return
    out%theta1 = cmplx(cout%theta1%re, cout%theta1%im, dp)
    out%theta2 = cmplx(cout%theta2%re, cout%theta2%im, dp)
    out%theta3 = cmplx(cout%theta3%re, cout%theta3%im, dp)
    out%theta4 = cmplx(cout%theta4%re, cout%theta4%im, dp)
  end subroutine theta_tau

  subroutine theta_tau_f32(z, tau, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: tau
    type(theta_f32_t), intent(out) :: out
    type(c_theta_f32_t) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_theta_tau_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(tau, sp), &
      & aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out%theta1 = cmplx(cout%theta1%re, cout%theta1%im, sp)
    out%theta2 = cmplx(cout%theta2%re, cout%theta2%im, sp)
    out%theta3 = cmplx(cout%theta3%re, cout%theta3%im, sp)
    out%theta4 = cmplx(cout%theta4%re, cout%theta4%im, sp)
  end subroutine theta_tau_f32

  subroutine weierstrass_zeta(z, tau, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_zeta(c_complex(real(z, dp), aimag(z)), c_complex(real(tau, dp), &
      & aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine weierstrass_zeta

  subroutine weierstrass_zeta_f32(z, tau, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_zeta_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(tau, &
      & sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine weierstrass_zeta_f32

  subroutine weierstrass_sigma(z, tau, out, status)
    complex(dp), intent(in) :: z
    complex(dp), intent(in) :: tau
    complex(dp), intent(out) :: out
    type(c_complex) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_sigma(c_complex(real(z, dp), aimag(z)), c_complex(real(tau, dp), &
      & aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, dp)
  end subroutine weierstrass_sigma

  subroutine weierstrass_sigma_f32(z, tau, out, status)
    complex(sp), intent(in) :: z
    complex(sp), intent(in) :: tau
    complex(sp), intent(out) :: out
    type(c_complex_f32) :: cout
    integer(c_int32_t), intent(out) :: status
    status = c_weierstrass_sigma_f32(c_complex_f32(real(z, sp), aimag(z)), c_complex_f32(real(tau, &
      & sp), aimag(tau)), cout, c_null_ptr)
    if (status /= 0) return
    out = cmplx(cout%re, cout%im, sp)
  end subroutine weierstrass_sigma_f32

  ! Elliptic curves over a prime field. Unsigned 64-bit values (p, k, counts, point
  ! coordinates) are passed in integer(c_int64_t) with the same bits.
  subroutine curve_discriminant(a, b, out, status)
    integer(c_int64_t), intent(in) :: a, b
    type(i128_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_curve_discriminant(a, b, out, c_null_ptr)
  end subroutine curve_discriminant

  subroutine curve_j_invariant(a, b, out, status)
    integer(c_int64_t), intent(in) :: a, b
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_curve_j_invariant(a, b, out, c_null_ptr)
  end subroutine curve_j_invariant

  subroutine curve_j_invariant_fraction(a, b, out, status)
    integer(c_int64_t), intent(in) :: a, b
    type(fraction_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_curve_j_invariant_fraction(a, b, out, c_null_ptr)
  end subroutine curve_j_invariant_fraction

  subroutine curve_is_on_curve(a, b, p, pt, out, status)
    integer(c_int64_t), intent(in) :: a, b, p
    type(point_t), intent(in) :: pt
    integer(c_int32_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_curve_is_on_curve(a, b, p, pt, out, c_null_ptr)
  end subroutine curve_is_on_curve

  subroutine curve_neg(a, b, p, pt, out, status)
    integer(c_int64_t), intent(in) :: a, b, p
    type(point_t), intent(in) :: pt
    type(point_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_curve_neg(a, b, p, pt, out, c_null_ptr)
  end subroutine curve_neg

  subroutine curve_add(a, b, p, p1, p2, out, status)
    integer(c_int64_t), intent(in) :: a, b, p
    type(point_t), intent(in) :: p1, p2
    type(point_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_curve_add(a, b, p, p1, p2, out, c_null_ptr)
  end subroutine curve_add

  subroutine curve_double(a, b, p, pt, out, status)
    integer(c_int64_t), intent(in) :: a, b, p
    type(point_t), intent(in) :: pt
    type(point_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_curve_double(a, b, p, pt, out, c_null_ptr)
  end subroutine curve_double

  subroutine curve_scalar_mul(a, b, p, pt, k, out, status)
    integer(c_int64_t), intent(in) :: a, b, p, k
    type(point_t), intent(in) :: pt
    type(point_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_curve_scalar_mul(a, b, p, pt, k, out, c_null_ptr)
  end subroutine curve_scalar_mul

  subroutine curve_point_count(a, b, p, out, status)
    integer(c_int64_t), intent(in) :: a, b, p
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    integer(c_int64_t), allocatable :: work(:)
    integer(c_size_t) :: n
    n = c_curve_point_count_work_len(p)
    allocate (work(max(n, 1_c_size_t)))
    status = c_curve_point_count(a, b, p, work, n, out, c_null_ptr)
  end subroutine curve_point_count

  subroutine curve_point_count_legendre(a, b, p, out, status)
    integer(c_int64_t), intent(in) :: a, b, p
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_curve_point_count_legendre(a, b, p, out, c_null_ptr)
  end subroutine curve_point_count_legendre

  subroutine curve_point_count_bsgs(a, b, p, out, status)
    integer(c_int64_t), intent(in) :: a, b, p
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    integer(c_int64_t), allocatable :: work(:)
    integer(c_size_t) :: n
    n = c_curve_point_count_work_len(p)
    allocate (work(max(n, 1_c_size_t)))
    status = c_curve_point_count_bsgs(a, b, p, work, n, out, c_null_ptr)
  end subroutine curve_point_count_bsgs

  subroutine frobenius_trace(p, count, out, status)
    integer(c_int64_t), intent(in) :: p, count
    integer(c_int64_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_frobenius_trace(p, count, out, c_null_ptr)
  end subroutine frobenius_trace

  subroutine sato_tate_angle(a_p, p, out, status)
    integer(c_int64_t), intent(in) :: a_p, p
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_sato_tate_angle(a_p, p, out, c_null_ptr)
  end subroutine sato_tate_angle

  subroutine euler_factor(a_p, p, good, s, out, status)
    integer(c_int64_t), intent(in) :: a_p, p
    integer(c_int32_t), intent(in) :: good
    real(dp), intent(in) :: s
    real(dp), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_euler_factor(a_p, p, good, s, out, c_null_ptr)
  end subroutine euler_factor

  ! Result 1 when n is prime, else 0.
  function curve_is_prime(n) result(r)
    integer(c_int64_t), intent(in) :: n
    integer(c_int32_t) :: r
    r = c_curve_is_prime(n)
  end function curve_is_prime

  subroutine l_coefficients(ap, bad, out, status)
    integer(c_int64_t), intent(in) :: ap(:)
    integer(c_int8_t), intent(in) :: bad(:)
    integer(c_int64_t), intent(out) :: out(:)
    integer(c_int32_t), intent(out) :: status
    status = c_l_coefficients(ap, bad, int(size(ap), c_size_t), out, int(size(out), c_size_t), c_null_ptr)
  end subroutine l_coefficients

  subroutine l_series(coeffs, s, out, status)
    integer(c_int64_t), intent(in) :: coeffs(:)
    real(dp), intent(in) :: s
    type(l_value_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_l_series(coeffs, int(size(coeffs), c_size_t), s, out, c_null_ptr)
  end subroutine l_series

  subroutine l_value_at_1(coeffs, conductor, root_number, out, status)
    integer(c_int64_t), intent(in) :: coeffs(:)
    integer(c_int64_t), intent(in) :: conductor
    integer(c_int32_t), intent(in) :: root_number
    type(l_value_t), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    status = c_l_value_at_1(coeffs, int(size(coeffs), c_size_t), conductor, root_number, out, c_null_ptr)
  end subroutine l_value_at_1

end module ricemath_elliptic
