function result = theta2_prime(z, q)
% THETA2_PRIME C library theta2_prime.
% Usage: result = ricemath.ellipticmodular.theta2_prime(z, q)
% Inputs: z: C-field struct; q: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('theta2_prime', z, q);
end
