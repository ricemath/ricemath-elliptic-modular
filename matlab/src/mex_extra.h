/* Array and direct-return C adapters. Copyright (c) 2026 Kevin J. Rice */
static mwSize element_count(mwSize nd, const mwSize *dims) {
    mwSize count = 1;
    for (mwSize d = 0; d < nd; ++d) { count *= dims[d]; }
    return count;
}
static mxArray *count_points(const mxArray *const *args, mwSize nd, const mwSize *dims,
                             int bsgs) {
    mxArray *result = make_uint64_t(nd, dims);
    const mwSize count = element_count(nd, dims);
    for (mwSize i = 0; i < count; ++i) {
        const int64_t a = read_int64_t(args[0], i, nd, dims);
        const int64_t b = read_int64_t(args[1], i, nd, dims);
        const uint64_t p = read_uint64_t(args[2], i, nd, dims);
        const size_t len = rm_elliptic_curve_point_count_work_len(p);
        if (len > SIZE_MAX / sizeof(uint64_t)) { invalid("scratch size overflow"); }
        uint64_t *work = mxCalloc(len == 0 ? 1 : len, sizeof(*work));
        uint64_t value = 0;
        rm_elliptic_error_detail detail;
        const int32_t status = bsgs ?
            rm_elliptic_curve_point_count_bsgs(a, b, p, work, len, &value, &detail) :
            rm_elliptic_curve_point_count(a, b, p, work, len, &value, &detail);
        mxFree(work);
        check(status, &detail);
        put_uint64_t(result, i, value);
    }
    return result;
}
static mxArray *call_curve_point_count(const mxArray *const *args, int narrow,
                                       mwSize nd, const mwSize *dims) {
    (void)narrow;
    return count_points(args, nd, dims, 0);
}
static mxArray *call_curve_point_count_bsgs(const mxArray *const *args, int narrow,
                                            mwSize nd, const mwSize *dims) {
    (void)narrow;
    return count_points(args, nd, dims, 1);
}
static mxArray *call_curve_is_prime(const mxArray *const *args, int narrow,
                                   mwSize nd, const mwSize *dims) {
    (void)narrow;
    mxArray *result = make_int32_t(nd, dims);
    const mwSize count = element_count(nd, dims);
    for (mwSize i = 0; i < count; ++i) {
        put_int32_t(result, i, rm_elliptic_curve_is_prime(read_uint64_t(args[0], i, nd, dims)));
    }
    return result;
}
static mxArray *call_curve_point_count_work_len(const mxArray *const *args, int narrow,
                                               mwSize nd, const mwSize *dims) {
    (void)narrow;
    mxArray *result = make_uint64_t(nd, dims);
    const mwSize count = element_count(nd, dims);
    for (mwSize i = 0; i < count; ++i) {
        put_uint64_t(result, i,
            (uint64_t)rm_elliptic_curve_point_count_work_len(read_uint64_t(args[0], i, nd, dims)));
    }
    return result;
}
static mxArray *call_theta_q_max(const mxArray *const *args, int narrow,
                               mwSize nd, const mwSize *dims) {
    (void)args; (void)narrow;
    mxArray *result = make_double(nd, dims);
    put_double(result, 0, rm_elliptic_theta_q_max());
    return result;
}
static mxArray *call_reduce_max_steps(const mxArray *const *args, int narrow,
                                     mwSize nd, const mwSize *dims) {
    (void)args; (void)narrow;
    mxArray *result = make_uint64_t(nd, dims);
    put_uint64_t(result, 0, (uint64_t)rm_elliptic_reduce_max_steps());
    return result;
}
static void scalar_input(const mxArray *a) {
    mwSize dims[] = {1, 1};
    int narrow = 0;
    if (mxGetNumberOfElements(a) != 1 || mxIsStruct(a)) { invalid("expected numeric scalar"); }
    shape(a, dims, &narrow);
}
static mxArray *integer_vector(const mxArray *a, int flags) {
    mwSize dims[] = {1, 1};
    int narrow = 0;
    if (mxIsStruct(a) || mxGetNumberOfDimensions(a) > 2 ||
        (mxGetM(a) > 1 && mxGetN(a) > 1)) { invalid("expected numeric vector"); }
    shape(a, dims, &narrow);
    const mwSize nd = mxGetNumberOfDimensions(a);
    const mwSize *ad = mxGetDimensions(a);
    const mwSize count = (mwSize)mxGetNumberOfElements(a);
    mxArray *result = flags ? make_uint8_t(nd, ad) : make_int64_t(nd, ad);
    for (mwSize i = 0; i < count; ++i) {
        if (flags) { put_uint8_t(result, i, read_uint8_t(a, i, nd, ad)); }
        else { put_int64_t(result, i, read_int64_t(a, i, nd, ad)); }
    }
    return result;
}
static mxArray *call_l_coefficients(const mxArray *const *args, int narrow,
                                   mwSize nd, const mwSize *dims) {
    (void)narrow; (void)nd; (void)dims;
    mxArray *ap = integer_vector(args[0], 0);
    mxArray *bad = integer_vector(args[1], 1);
    const size_t n = (size_t)mxGetNumberOfElements(ap);
    if (n != (size_t)mxGetNumberOfElements(bad)) { invalid("ap and bad need the same length"); }
    mxArray *result = make_int64_t(mxGetNumberOfDimensions(ap), mxGetDimensions(ap));
    rm_elliptic_error_detail detail;
    const int32_t status = rm_elliptic_l_coefficients(mxGetData(ap), mxGetData(bad), n,
                                                    mxGetData(result), n, &detail);
    mxDestroyArray(ap);
    mxDestroyArray(bad);
    check(status, &detail);
    return result;
}
static mxArray *sum_l_series(const mxArray *const *args, mwSize nd, const mwSize *dims,
                            int at_one) {
    mxArray *coeffs = integer_vector(args[0], 0);
    scalar_input(args[1]);
    rm_elliptic_l_value value;
    rm_elliptic_error_detail detail;
    const size_t n = (size_t)mxGetNumberOfElements(coeffs);
    int32_t status;
    if (at_one) {
        scalar_input(args[2]);
        const int64_t root = read_int64_t(args[2], 0, nd, dims);
        if (root != -1 && root != 1) { invalid("root_number must be +1 or -1"); }
        status = rm_elliptic_l_value_at_1(mxGetData(coeffs), n,
                    read_uint64_t(args[1], 0, nd, dims), (int32_t)root, &value, &detail);
    } else {
        status = rm_elliptic_l_series(mxGetData(coeffs), n,
                                    read_double(args[1], 0, nd, dims), &value, &detail);
    }
    mxDestroyArray(coeffs);
    check(status, &detail);
    mxArray *result = make_rm_elliptic_l_value(nd, dims);
    put_rm_elliptic_l_value(result, 0, value);
    return result;
}
static mxArray *call_l_series(const mxArray *const *args, int narrow,
                             mwSize nd, const mwSize *dims) {
    (void)narrow;
    return sum_l_series(args, nd, dims, 0);
}
static mxArray *call_l_value_at_1(const mxArray *const *args, int narrow,
                                 mwSize nd, const mwSize *dims) {
    (void)narrow;
    return sum_l_series(args, nd, dims, 1);
}
