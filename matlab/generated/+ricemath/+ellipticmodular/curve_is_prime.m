function result = curve_is_prime(n)
% CURVE_IS_PRIME C library curve_is_prime.
% Usage: result = ricemath.ellipticmodular.curve_is_prime(n)
% Inputs: exact integer arrays; L-series vectors and scalar parameters.
% Output: int32 array: 1 for prime, 0 otherwise. No f32 variant.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('curve_is_prime', n);
end
