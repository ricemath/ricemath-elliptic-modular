function result = curve_add(a, b, p, p1, p2)
% CURVE_ADD C library curve_add.
% Usage: result = ricemath.ellipticmodular.curve_add(a, b, p, p1, p2)
% Inputs: a: C-field struct; b: C-field struct; p: C-field struct; p1: C-field struct; p2: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('curve_add', a, b, p, p1, p2);
end
