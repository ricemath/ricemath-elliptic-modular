function result = parameter_from_nome(q)
% PARAMETER_FROM_NOME C library parameter_from_nome.
% Usage: result = ricemath.ellipticmodular.parameter_from_nome(q)
% Inputs: q: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('parameter_from_nome', q);
end
