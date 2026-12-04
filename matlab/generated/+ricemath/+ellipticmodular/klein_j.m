function result = klein_j(tau)
% KLEIN_J C library klein_j.
% Usage: result = ricemath.ellipticmodular.klein_j(tau)
% Inputs: tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('klein_j', tau);
end
