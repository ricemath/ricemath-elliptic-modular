using System.Runtime.InteropServices;

namespace RiceMath.EllipticModular;

internal static partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipk_propagate")]
    internal static partial int EllipkPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipe_propagate")]
    internal static partial int EllipePropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_nome_propagate")]
    internal static partial int NomePropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_parameter_from_nome_propagate")]
    internal static partial int ParameterFromNomePropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_propagate")]
    internal static partial int JacobiSnPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_cn_propagate")]
    internal static partial int JacobiCnPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_dn_propagate")]
    internal static partial int JacobiDnPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_am_propagate")]
    internal static partial int JacobiAmPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_cn_dn_propagate")]
    internal static partial int JacobiSnCnDnPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rf_propagate")]
    internal static partial int CarlsonRfPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rd_propagate")]
    internal static partial int CarlsonRdPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rc_propagate")]
    internal static partial int CarlsonRcPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipf_propagate")]
    internal static partial int EllipfPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellipe_incomplete_propagate")]
    internal static partial int EllipeIncompletePropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rj_propagate")]
    internal static partial int CarlsonRjPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_carlson_rg_propagate")]
    internal static partial int CarlsonRgPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellippi_propagate")]
    internal static partial int EllippiPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_ellippi_incomplete_propagate")]
    internal static partial int EllippiIncompletePropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_cn_dn_any_m_propagate")]
    internal static partial int JacobiSnCnDnAnyMPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_sn_any_m_propagate")]
    internal static partial int JacobiSnAnyMPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_cn_any_m_propagate")]
    internal static partial int JacobiCnAnyMPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_dn_any_m_propagate")]
    internal static partial int JacobiDnAnyMPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_arcsn_propagate")]
    internal static partial int JacobiArcsnPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_arccn_propagate")]
    internal static partial int JacobiArccnPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_arcdn_propagate")]
    internal static partial int JacobiArcdnPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_epsilon_propagate")]
    internal static partial int JacobiEpsilonPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_elliptic_jacobi_zeta_propagate")]
    internal static partial int JacobiZetaPropagate(in double value, in double stdDev, in double corr, ref double outValue, ref double outStdDev, ref int outNote, ref double outGrad, ref NativeDetail detail);

}
