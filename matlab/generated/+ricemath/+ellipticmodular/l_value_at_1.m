function result = l_value_at_1(coeffs, conductor, root_number)
% L_VALUE_AT_1 C library l_value_at_1.
% Usage: result = ricemath.ellipticmodular.l_value_at_1(coeffs, conductor, root_number)
% Inputs: exact integer arrays; L-series vectors and scalar parameters.
% Output: double struct fields value and tail_bound. No f32 variant.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('l_value_at_1', coeffs, conductor, root_number);
end
