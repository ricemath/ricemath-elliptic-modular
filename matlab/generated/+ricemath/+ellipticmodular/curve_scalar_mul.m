function result = curve_scalar_mul(a, b, p, pt, k)
% CURVE_SCALAR_MUL C library curve_scalar_mul.
% Usage: result = ricemath.ellipticmodular.curve_scalar_mul(a, b, p, pt, k)
% Inputs: a: C-field struct; b: C-field struct; p: C-field struct; pt: C-field struct; k: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('curve_scalar_mul', a, b, p, pt, k);
end
