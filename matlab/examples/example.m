% Typical calls through the MATLAB/Octave C-library binding.
% Copyright (c) 2026 Kevin J. Rice
fprintf('ellipk: %.12g\n', ricemath.ellipticmodular.ellipk(0.5));
fprintf('nome: %.12g\n', ricemath.ellipticmodular.nome(0.5));
values = ricemath.ellipticmodular.jacobi_sn_cn_dn(0.3, 0.5);
fprintf('jacobi_sn_cn_dn: %.12g %.12g %.12g\n', values.sn, values.cn, values.dn);
z = struct('re', 0.2, 'im', 0.1);
q = struct('re', 0.1, 'im', 0);
value = ricemath.ellipticmodular.theta3(z, q);
fprintf('theta3: %.12g %.12g\n', value.re, value.im);
value = ricemath.ellipticmodular.klein_j(struct('re', 0, 'im', 1));
fprintf('klein_j: %.12g %.12g\n', value.re, value.im);
[result, err] = ricemath_ellipticmodular_call('ellipk', 1);
assert(isempty(result));
fprintf('ellipk error: %.12g %s\n', err.status, err.kind_name);
