using System;
using System.Runtime.InteropServices;

namespace RiceMath.EllipticModular;

internal static partial class Native
{
    internal const string Library = "ricemath_elliptic_modular_capi";

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipk")]
    internal static partial int Ellipk(double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipk_f32")]
    internal static partial int EllipkF32(float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipe")]
    internal static partial int Ellipe(double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipe_f32")]
    internal static partial int EllipeF32(float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_nome")]
    internal static partial int Nome(double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_nome_f32")]
    internal static partial int NomeF32(float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_parameter_from_nome")]
    internal static partial int ParameterFromNome(double q, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_parameter_from_nome_f32")]
    internal static partial int ParameterFromNomeF32(float q, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn")]
    internal static partial int JacobiSn(double u, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_f32")]
    internal static partial int JacobiSnF32(float u, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_cn")]
    internal static partial int JacobiCn(double u, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_cn_f32")]
    internal static partial int JacobiCnF32(float u, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_dn")]
    internal static partial int JacobiDn(double u, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_dn_f32")]
    internal static partial int JacobiDnF32(float u, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_am")]
    internal static partial int JacobiAm(double u, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_am_f32")]
    internal static partial int JacobiAmF32(float u, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_cn_dn")]
    internal static partial int JacobiSnCnDn(double u, double m, out SnCnDn result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_cn_dn_f32")]
    internal static partial int JacobiSnCnDnF32(float u, float m, out SnCnDnF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_complex")]
    internal static partial int JacobiSnComplex(Complex z, double m, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_complex_f32")]
    internal static partial int JacobiSnComplexF32(ComplexF32 z, float m, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_cn_complex")]
    internal static partial int JacobiCnComplex(Complex z, double m, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_cn_complex_f32")]
    internal static partial int JacobiCnComplexF32(ComplexF32 z, float m, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_dn_complex")]
    internal static partial int JacobiDnComplex(Complex z, double m, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_dn_complex_f32")]
    internal static partial int JacobiDnComplexF32(ComplexF32 z, float m, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_cn_dn_complex")]
    internal static partial int JacobiSnCnDnComplex(Complex z, double m, out SnCnDnComplex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_cn_dn_complex_f32")]
    internal static partial int JacobiSnCnDnComplexF32(ComplexF32 z, float m, out SnCnDnComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta1")]
    internal static partial int Theta1(Complex z, Complex q, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta1_f32")]
    internal static partial int Theta1F32(ComplexF32 z, ComplexF32 q, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta2")]
    internal static partial int Theta2(Complex z, Complex q, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta2_f32")]
    internal static partial int Theta2F32(ComplexF32 z, ComplexF32 q, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta3")]
    internal static partial int Theta3(Complex z, Complex q, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta3_f32")]
    internal static partial int Theta3F32(ComplexF32 z, ComplexF32 q, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta4")]
    internal static partial int Theta4(Complex z, Complex q, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta4_f32")]
    internal static partial int Theta4F32(ComplexF32 z, ComplexF32 q, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_dedekind_eta")]
    internal static partial int DedekindEta(Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_dedekind_eta_f32")]
    internal static partial int DedekindEtaF32(ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_eisenstein_e2")]
    internal static partial int EisensteinE2(Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_eisenstein_e2_f32")]
    internal static partial int EisensteinE2F32(ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_eisenstein_e4")]
    internal static partial int EisensteinE4(Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_eisenstein_e4_f32")]
    internal static partial int EisensteinE4F32(ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_eisenstein_e6")]
    internal static partial int EisensteinE6(Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_eisenstein_e6_f32")]
    internal static partial int EisensteinE6F32(ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_modular_discriminant")]
    internal static partial int ModularDiscriminant(Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_modular_discriminant_f32")]
    internal static partial int ModularDiscriminantF32(ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_klein_j")]
    internal static partial int KleinJ(Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_klein_j_f32")]
    internal static partial int KleinJF32(ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_g2")]
    internal static partial int WeierstrassG2(Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_g2_f32")]
    internal static partial int WeierstrassG2F32(ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_g3")]
    internal static partial int WeierstrassG3(Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_g3_f32")]
    internal static partial int WeierstrassG3F32(ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_p")]
    internal static partial int WeierstrassP(Complex z, Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_p_f32")]
    internal static partial int WeierstrassPF32(ComplexF32 z, ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_p_prime")]
    internal static partial int WeierstrassPPrime(Complex z, Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_p_prime_f32")]
    internal static partial int WeierstrassPPrimeF32(ComplexF32 z, ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_reduce_tau")]
    internal static partial int ReduceTau(Complex tau, out Reduced result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_reduce_tau_f32")]
    internal static partial int ReduceTauF32(ComplexF32 tau, out ReducedF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_automorphy_factor")]
    internal static partial int AutomorphyFactor(in Reduced r, Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_automorphy_factor_f32")]
    internal static partial int AutomorphyFactorF32(in ReducedF32 r, ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rf")]
    internal static partial int CarlsonRf(double x, double y, double z, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rf_f32")]
    internal static partial int CarlsonRfF32(float x, float y, float z, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rd")]
    internal static partial int CarlsonRd(double x, double y, double z, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rd_f32")]
    internal static partial int CarlsonRdF32(float x, float y, float z, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rc")]
    internal static partial int CarlsonRc(double x, double y, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rc_f32")]
    internal static partial int CarlsonRcF32(float x, float y, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipf")]
    internal static partial int Ellipf(double phi, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipf_f32")]
    internal static partial int EllipfF32(float phi, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipe_incomplete")]
    internal static partial int EllipeIncomplete(double phi, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipe_incomplete_f32")]
    internal static partial int EllipeIncompleteF32(float phi, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rj")]
    internal static partial int CarlsonRj(double x, double y, double z, double p, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rj_f32")]
    internal static partial int CarlsonRjF32(float x, float y, float z, float p, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rg")]
    internal static partial int CarlsonRg(double x, double y, double z, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rg_f32")]
    internal static partial int CarlsonRgF32(float x, float y, float z, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellippi")]
    internal static partial int Ellippi(double n, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellippi_f32")]
    internal static partial int EllippiF32(float n, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellippi_incomplete")]
    internal static partial int EllippiIncomplete(double n, double phi, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellippi_incomplete_f32")]
    internal static partial int EllippiIncompleteF32(float n, float phi, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_cn_dn_any_m")]
    internal static partial int JacobiSnCnDnAnyM(double u, double m, out SnCnDn result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_cn_dn_any_m_f32")]
    internal static partial int JacobiSnCnDnAnyMF32(float u, float m, out SnCnDnF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_any_m")]
    internal static partial int JacobiSnAnyM(double u, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_any_m_f32")]
    internal static partial int JacobiSnAnyMF32(float u, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_cn_any_m")]
    internal static partial int JacobiCnAnyM(double u, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_cn_any_m_f32")]
    internal static partial int JacobiCnAnyMF32(float u, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_dn_any_m")]
    internal static partial int JacobiDnAnyM(double u, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_dn_any_m_f32")]
    internal static partial int JacobiDnAnyMF32(float u, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_arcsn")]
    internal static partial int JacobiArcsn(double x, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_arcsn_f32")]
    internal static partial int JacobiArcsnF32(float x, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_arccn")]
    internal static partial int JacobiArccn(double x, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_arccn_f32")]
    internal static partial int JacobiArccnF32(float x, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_arcdn")]
    internal static partial int JacobiArcdn(double x, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_arcdn_f32")]
    internal static partial int JacobiArcdnF32(float x, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_epsilon")]
    internal static partial int JacobiEpsilon(double u, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_epsilon_f32")]
    internal static partial int JacobiEpsilonF32(float u, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_zeta")]
    internal static partial int JacobiZeta(double u, double m, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_zeta_f32")]
    internal static partial int JacobiZetaF32(float u, float m, out float result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta1_prime")]
    internal static partial int Theta1Prime(Complex z, Complex q, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta1_prime_f32")]
    internal static partial int Theta1PrimeF32(ComplexF32 z, ComplexF32 q, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta2_prime")]
    internal static partial int Theta2Prime(Complex z, Complex q, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta2_prime_f32")]
    internal static partial int Theta2PrimeF32(ComplexF32 z, ComplexF32 q, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta3_prime")]
    internal static partial int Theta3Prime(Complex z, Complex q, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta3_prime_f32")]
    internal static partial int Theta3PrimeF32(ComplexF32 z, ComplexF32 q, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta4_prime")]
    internal static partial int Theta4Prime(Complex z, Complex q, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta4_prime_f32")]
    internal static partial int Theta4PrimeF32(ComplexF32 z, ComplexF32 q, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta_tau")]
    internal static partial int ThetaTau(Complex z, Complex tau, out Theta result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta_tau_f32")]
    internal static partial int ThetaTauF32(ComplexF32 z, ComplexF32 tau, out ThetaF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_zeta")]
    internal static partial int WeierstrassZeta(Complex z, Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_zeta_f32")]
    internal static partial int WeierstrassZetaF32(ComplexF32 z, ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_sigma")]
    internal static partial int WeierstrassSigma(Complex z, Complex tau, out Complex result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_weierstrass_sigma_f32")]
    internal static partial int WeierstrassSigmaF32(ComplexF32 z, ComplexF32 tau, out ComplexF32 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_discriminant")]
    internal static partial int CurveDiscriminant(long a, long b, out I128 result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_j_invariant")]
    internal static partial int CurveJInvariant(long a, long b, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_j_invariant_fraction")]
    internal static partial int CurveJInvariantFraction(long a, long b, out Fraction result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_is_on_curve")]
    internal static partial int CurveIsOnCurve(long a, long b, ulong p, Point pt, out int result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_neg")]
    internal static partial int CurveNeg(long a, long b, ulong p, Point pt, out Point result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_add")]
    internal static partial int CurveAdd(long a, long b, ulong p, Point p1, Point p2, out Point result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_double")]
    internal static partial int CurveDouble(long a, long b, ulong p, Point pt, out Point result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_scalar_mul")]
    internal static partial int CurveScalarMul(long a, long b, ulong p, Point pt, ulong k, out Point result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_point_count")]
    internal static partial int CurvePointCount(long a, long b, ulong p, Span<ulong> work, nuint work_len, out ulong result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_point_count_legendre")]
    internal static partial int CurvePointCountLegendre(long a, long b, ulong p, out ulong result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_point_count_bsgs")]
    internal static partial int CurvePointCountBsgs(long a, long b, ulong p, Span<ulong> work, nuint work_len, out ulong result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_frobenius_trace")]
    internal static partial int FrobeniusTrace(ulong p, ulong count, out long result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_sato_tate_angle")]
    internal static partial int SatoTateAngle(long a_p, ulong p, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_euler_factor")]
    internal static partial int EulerFactor(long a_p, ulong p, int good, double s, out double result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_point_count_work_len")]
    internal static partial nuint CurvePointCountWorkLen(ulong p);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_curve_is_prime")]
    internal static partial int CurveIsPrime(ulong n);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_l_coefficients")]
    internal static partial int LCoefficients(ReadOnlySpan<long> ap, ReadOnlySpan<byte> bad, nuint n, Span<long> output, nuint out_len, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_l_series")]
    internal static partial int LSeries(ReadOnlySpan<long> coeffs, nuint n, double s, out LValue result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_l_value_at_1")]
    internal static partial int LValueAt1(ReadOnlySpan<long> coeffs, nuint n, ulong conductor, int root_number, out LValue result, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_theta_q_max")]
    internal static partial double ThetaQMax();

    [LibraryImport(Library, EntryPoint = "rm_elliptic_reduce_max_steps")]
    internal static partial nuint ReduceMaxSteps();

    [LibraryImport(Library, EntryPoint = "rm_elliptic_error_kind")]
    internal static partial int ErrorKind(int code);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_error_kind_name")]
    internal static partial nint ErrorKindName(int code);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_version")]
    internal static partial nint Version();

}
