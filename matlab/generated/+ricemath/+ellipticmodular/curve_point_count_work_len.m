function result = curve_point_count_work_len(p)
% CURVE_POINT_COUNT_WORK_LEN C library curve_point_count_work_len.
% Usage: result = ricemath.ellipticmodular.curve_point_count_work_len(p)
% Inputs: exact integer arrays; L-series vectors and scalar parameters.
% Output: uint64 number of scratch values. No f32 variant.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('curve_point_count_work_len', p);
end
