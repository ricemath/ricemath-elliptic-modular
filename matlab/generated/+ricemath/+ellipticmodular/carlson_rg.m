function result = carlson_rg(x, y, z)
% CARLSON_RG C library carlson_rg.
% Usage: result = ricemath.ellipticmodular.carlson_rg(x, y, z)
% Inputs: x: real array; y: real array; z: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('carlson_rg', x, y, z);
end
