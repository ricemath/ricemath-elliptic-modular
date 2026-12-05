function result = eisenstein_e2(tau)
% EISENSTEIN_E2 C library eisenstein_e2.
% Usage: result = ricemath.ellipticmodular.eisenstein_e2(tau)
% Inputs: tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('eisenstein_e2', tau);
end
