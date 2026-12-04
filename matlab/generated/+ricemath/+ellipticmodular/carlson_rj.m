function result = carlson_rj(x, y, z, p)
% CARLSON_RJ C library carlson_rj.
% Usage: result = ricemath.ellipticmodular.carlson_rj(x, y, z, p)
% Inputs: x: real array; y: real array; z: real array; p: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('carlson_rj', x, y, z, p);
end
