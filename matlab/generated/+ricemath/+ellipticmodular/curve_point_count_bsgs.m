function result = curve_point_count_bsgs(a, b, p)
% CURVE_POINT_COUNT_BSGS C library curve_point_count_bsgs.
% Usage: result = ricemath.ellipticmodular.curve_point_count_bsgs(a, b, p)
% Inputs: exact integer arrays; L-series vectors and scalar parameters.
% Output: uint64 point counts; scratch allocated internally. No f32 variant.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('curve_point_count_bsgs', a, b, p);
end
