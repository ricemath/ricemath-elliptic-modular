function result = ellippi_incomplete(n, phi, m)
% ELLIPPI_INCOMPLETE C library ellippi_incomplete.
% Usage: result = ricemath.ellipticmodular.ellippi_incomplete(n, phi, m)
% Inputs: n: real array; phi: real array; m: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('ellippi_incomplete', n, phi, m);
end
