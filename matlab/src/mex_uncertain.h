/* Uncertain calls of the MEX gateway: a table of the propagate functions of the C library.
   Not generated. Copyright (c) 2026 Kevin J. Rice */
#ifndef RICEMATH_MEX_UNCERTAIN_H
#define RICEMATH_MEX_UNCERTAIN_H
#include "ricemath_elliptic_uncertain.h"

typedef int32_t (*Propagate)(const double *, const double *, const double *, double *, double *,
                             int32_t *, double *, rm_elliptic_error_detail *);
typedef struct { const char *name; int inputs; int outputs; Propagate call; } PropagateEntry;
static const PropagateEntry propagate_entries[] = {
    {"ellipk", 1, 1, rm_elliptic_ellipk_propagate},
    {"ellipe", 1, 1, rm_elliptic_ellipe_propagate},
    {"nome", 1, 1, rm_elliptic_nome_propagate},
    {"parameter_from_nome", 1, 1, rm_elliptic_parameter_from_nome_propagate},
    {"jacobi_sn", 2, 1, rm_elliptic_jacobi_sn_propagate},
    {"jacobi_cn", 2, 1, rm_elliptic_jacobi_cn_propagate},
    {"jacobi_dn", 2, 1, rm_elliptic_jacobi_dn_propagate},
    {"jacobi_am", 2, 1, rm_elliptic_jacobi_am_propagate},
    {"jacobi_sn_cn_dn", 2, 3, rm_elliptic_jacobi_sn_cn_dn_propagate},
    {"carlson_rf", 3, 1, rm_elliptic_carlson_rf_propagate},
    {"carlson_rd", 3, 1, rm_elliptic_carlson_rd_propagate},
    {"carlson_rc", 2, 1, rm_elliptic_carlson_rc_propagate},
    {"ellipf", 2, 1, rm_elliptic_ellipf_propagate},
    {"ellipe_incomplete", 2, 1, rm_elliptic_ellipe_incomplete_propagate},
    {"carlson_rj", 4, 1, rm_elliptic_carlson_rj_propagate},
    {"carlson_rg", 3, 1, rm_elliptic_carlson_rg_propagate},
    {"ellippi", 2, 1, rm_elliptic_ellippi_propagate},
    {"ellippi_incomplete", 3, 1, rm_elliptic_ellippi_incomplete_propagate},
    {"jacobi_sn_cn_dn_any_m", 2, 3, rm_elliptic_jacobi_sn_cn_dn_any_m_propagate},
    {"jacobi_sn_any_m", 2, 1, rm_elliptic_jacobi_sn_any_m_propagate},
    {"jacobi_cn_any_m", 2, 1, rm_elliptic_jacobi_cn_any_m_propagate},
    {"jacobi_dn_any_m", 2, 1, rm_elliptic_jacobi_dn_any_m_propagate},
    {"jacobi_arcsn", 2, 1, rm_elliptic_jacobi_arcsn_propagate},
    {"jacobi_arccn", 2, 1, rm_elliptic_jacobi_arccn_propagate},
    {"jacobi_arcdn", 2, 1, rm_elliptic_jacobi_arcdn_propagate},
    {"jacobi_epsilon", 2, 1, rm_elliptic_jacobi_epsilon_propagate},
    {"jacobi_zeta", 2, 1, rm_elliptic_jacobi_zeta_propagate},
};

/* Command 'propagate': (name, values, std_devs) with scalar double inputs. The result is a
   matrix with one row per output: value, std_dev, note, then the partial derivatives. A note is
   the code of the C library: kind + 256 * (input position + 1). */
static mxArray *propagate_command(const mxArray *const *args, int count) {
    char name[128];
    if (count != 3 || !mxIsChar(args[0]) || mxGetString(args[0], name, sizeof(name)) != 0) {
        invalid("propagate takes a name, values and std_devs");
    }
    for (size_t k = 0; k < sizeof(propagate_entries) / sizeof(propagate_entries[0]); ++k) {
        const PropagateEntry *e = &propagate_entries[k];
        if (strcmp(e->name, name) != 0) { continue; }
        const size_t n = (size_t)e->inputs, outs = (size_t)e->outputs;
        for (int j = 1; j < 3; ++j) {
            if (!mxIsDouble(args[j]) || mxIsComplex(args[j]) || mxIsSparse(args[j]) ||
                mxGetNumberOfElements(args[j]) != n) { invalid("expected scalar real double inputs"); }
        }
        double value[3], std_dev[3], grad[12];
        int32_t note[3];
        rm_elliptic_error_detail detail;
        check(e->call(mxGetPr(args[1]), mxGetPr(args[2]), NULL, value, std_dev, note, grad, &detail),
              &detail);
        mxArray *result = mxCreateDoubleMatrix((mwSize)outs, (mwSize)(3 + n), mxREAL);
        double *data = mxGetPr(result);
        for (size_t o = 0; o < outs; ++o) {
            data[o] = value[o];
            data[outs + o] = std_dev[o];
            data[2 * outs + o] = (double)note[o];
            for (size_t j = 0; j < n; ++j) { data[(3 + j) * outs + o] = grad[o * n + j]; }
        }
        return result;
    }
    invalid("function has no uncertain form");
    return NULL;
}
#endif
