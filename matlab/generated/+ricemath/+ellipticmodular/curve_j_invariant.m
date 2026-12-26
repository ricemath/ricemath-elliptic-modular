function result = curve_j_invariant(a, b)
% CURVE_J_INVARIANT C library curve_j_invariant.
% Usage: result = ricemath.ellipticmodular.curve_j_invariant(a, b)
% Inputs: a: C-field struct; b: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('curve_j_invariant', a, b);
end
