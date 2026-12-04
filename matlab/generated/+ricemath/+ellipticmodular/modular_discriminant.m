function result = modular_discriminant(tau)
% MODULAR_DISCRIMINANT C library modular_discriminant.
% Usage: result = ricemath.ellipticmodular.modular_discriminant(tau)
% Inputs: tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('modular_discriminant', tau);
end
