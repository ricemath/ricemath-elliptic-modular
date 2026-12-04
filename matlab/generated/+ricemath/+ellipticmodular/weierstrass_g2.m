function result = weierstrass_g2(tau)
% WEIERSTRASS_G2 C library weierstrass_g2.
% Usage: result = ricemath.ellipticmodular.weierstrass_g2(tau)
% Inputs: tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('weierstrass_g2', tau);
end
