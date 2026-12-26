function result = curve_is_on_curve(a, b, p, pt)
% CURVE_IS_ON_CURVE C library curve_is_on_curve.
% Usage: result = ricemath.ellipticmodular.curve_is_on_curve(a, b, p, pt)
% Inputs: a: C-field struct; b: C-field struct; p: C-field struct; pt: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('curve_is_on_curve', a, b, p, pt);
end
