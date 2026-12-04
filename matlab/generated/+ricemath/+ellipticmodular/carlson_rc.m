function result = carlson_rc(x, y)
% CARLSON_RC C library carlson_rc.
% Usage: result = ricemath.ellipticmodular.carlson_rc(x, y)
% Inputs: x: real array; y: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('carlson_rc', x, y);
end
