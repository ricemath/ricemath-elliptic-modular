function result = theta_q_max()
% THETA_Q_MAX C library theta_q_max.
% Usage: result = ricemath.ellipticmodular.theta_q_max()
% Inputs: exact integer arrays; L-series vectors and scalar parameters.
% Output: double maximum theta nome modulus. No f32 variant.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('theta_q_max');
end
