function result = jacobi_arcsn(x, m)
% JACOBI_ARCSN C library jacobi_arcsn.
% Usage: result = ricemath.ellipticmodular.jacobi_arcsn(x, m)
% Inputs: x: real array; m: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('jacobi_arcsn', x, m);
end
