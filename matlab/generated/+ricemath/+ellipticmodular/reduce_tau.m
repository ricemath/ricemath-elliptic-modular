function result = reduce_tau(tau)
% REDUCE_TAU C library reduce_tau.
% Usage: result = ricemath.ellipticmodular.reduce_tau(tau)
% Inputs: tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('reduce_tau', tau);
end
