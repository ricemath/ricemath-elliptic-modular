function result = ellipf(phi, m)
% ELLIPF C library ellipf.
% Usage: result = ricemath.ellipticmodular.ellipf(phi, m)
% Inputs: phi: real array; m: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('ellipf', phi, m);
end
