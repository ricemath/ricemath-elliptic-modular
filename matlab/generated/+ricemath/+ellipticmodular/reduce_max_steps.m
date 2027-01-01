function result = reduce_max_steps()
% REDUCE_MAX_STEPS C library reduce_max_steps.
% Usage: result = ricemath.ellipticmodular.reduce_max_steps()
% Inputs: exact integer arrays; L-series vectors and scalar parameters.
% Output: uint64 reduction step limit. No f32 variant.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('reduce_max_steps');
end
