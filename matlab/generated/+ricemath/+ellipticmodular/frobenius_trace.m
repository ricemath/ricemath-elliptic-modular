function result = frobenius_trace(p, count)
% FROBENIUS_TRACE C library frobenius_trace.
% Usage: result = ricemath.ellipticmodular.frobenius_trace(p, count)
% Inputs: p: C-field struct; count: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('frobenius_trace', p, count);
end
