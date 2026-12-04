function result = automorphy_factor(r, tau)
% AUTOMORPHY_FACTOR C library automorphy_factor.
% Usage: result = ricemath.ellipticmodular.automorphy_factor(r, tau)
% Inputs: r: C-field struct; tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('automorphy_factor', r, tau);
end
