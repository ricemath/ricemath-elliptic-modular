function result = jacobi_sn_cn_dn_complex(z, m)
% JACOBI_SN_CN_DN_COMPLEX C library jacobi_sn_cn_dn_complex.
% Usage: result = ricemath.ellipticmodular.jacobi_sn_cn_dn_complex(z, m)
% Inputs: z: C-field struct; m: real array. Units: dimensionless; phi and u use radians.
% Output: real array or struct retaining C field names; single selects f32.
% Errors: ricemath:ellipticmodular:<C kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('jacobi_sn_cn_dn_complex', z, m);
end
