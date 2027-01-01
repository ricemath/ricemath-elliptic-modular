function result = l_series(coeffs, s)
% L_SERIES C library l_series.
% Usage: result = ricemath.ellipticmodular.l_series(coeffs, s)
% Inputs: exact integer arrays; L-series vectors and scalar parameters.
% Output: double struct fields value and tail_bound. No f32 variant.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('l_series', coeffs, s);
end
