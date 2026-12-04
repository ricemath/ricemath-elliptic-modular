function result = weierstrass_zeta(z, tau)
% WEIERSTRASS_ZETA C library weierstrass_zeta.
% Usage: result = ricemath.ellipticmodular.weierstrass_zeta(z, tau)
% Inputs: z: C-field struct; tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('weierstrass_zeta', z, tau);
end
