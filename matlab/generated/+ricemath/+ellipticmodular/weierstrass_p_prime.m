function result = weierstrass_p_prime(z, tau)
% WEIERSTRASS_P_PRIME C library weierstrass_p_prime.
% Usage: result = ricemath.ellipticmodular.weierstrass_p_prime(z, tau)
% Inputs: z: C-field struct; tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('weierstrass_p_prime', z, tau);
end
