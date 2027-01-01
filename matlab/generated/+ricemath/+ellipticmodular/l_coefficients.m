function result = l_coefficients(ap, bad)
% L_COEFFICIENTS C library l_coefficients.
% Usage: result = ricemath.ellipticmodular.l_coefficients(ap, bad)
% Inputs: exact integer arrays; L-series vectors and scalar parameters.
% Output: int64 coefficient vector, same shape as ap. No f32 variant.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('l_coefficients', ap, bad);
end
