function result = carlson_rd(x, y, z)
% CARLSON_RD C library carlson_rd.
% Usage: result = ricemath.ellipticmodular.carlson_rd(x, y, z)
% Inputs: x: real array; y: real array; z: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('carlson_rd', x, y, z);
end
