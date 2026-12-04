function result = weierstrass_g3(tau)
% WEIERSTRASS_G3 C library weierstrass_g3.
% Usage: result = ricemath.ellipticmodular.weierstrass_g3(tau)
% Inputs: tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('weierstrass_g3', tau);
end
