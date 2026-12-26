function result = sato_tate_angle(a_p, p)
% SATO_TATE_ANGLE C library sato_tate_angle.
% Usage: result = ricemath.ellipticmodular.sato_tate_angle(a_p, p)
% Inputs: a_p: C-field struct; p: C-field struct. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('sato_tate_angle', a_p, p);
end
