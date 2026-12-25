function result = curve_j_invariant_fraction(a, b)
% CURVE_J_INVARIANT_FRACTION C library curve_j_invariant_fraction.
% Usage: result = ricemath.ellipticmodular.curve_j_invariant_fraction(a, b)
% Inputs: a: C-field struct; b: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('curve_j_invariant_fraction', a, b);
end
