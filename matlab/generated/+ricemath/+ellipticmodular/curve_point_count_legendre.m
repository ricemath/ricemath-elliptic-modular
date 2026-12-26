function result = curve_point_count_legendre(a, b, p)
% CURVE_POINT_COUNT_LEGENDRE C library curve_point_count_legendre.
% Usage: result = ricemath.ellipticmodular.curve_point_count_legendre(a, b, p)
% Inputs: a: C-field struct; b: C-field struct; p: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('curve_point_count_legendre', a, b, p);
end
