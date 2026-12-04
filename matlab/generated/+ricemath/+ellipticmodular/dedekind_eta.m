function result = dedekind_eta(tau)
% DEDEKIND_ETA C library dedekind_eta.
% Usage: result = ricemath.ellipticmodular.dedekind_eta(tau)
% Inputs: tau: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('dedekind_eta', tau);
end
