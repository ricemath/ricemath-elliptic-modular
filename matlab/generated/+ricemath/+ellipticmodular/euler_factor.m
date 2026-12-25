function result = euler_factor(a_p, p, good, s)
% EULER_FACTOR C library euler_factor.
% Usage: result = ricemath.ellipticmodular.euler_factor(a_p, p, good, s)
% Inputs: a_p: C-field struct; p: C-field struct; good: C-field struct; s: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('euler_factor', a_p, p, good, s);
end
