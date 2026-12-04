function result = ellipe_incomplete(phi, m)
% ELLIPE_INCOMPLETE C library ellipe_incomplete.
% Usage: result = ricemath.ellipticmodular.ellipe_incomplete(phi, m)
% Inputs: phi: real array; m: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('ellipe_incomplete', phi, m);
end
