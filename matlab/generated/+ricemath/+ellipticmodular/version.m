function result = version()
% VERSION C library version string.
% Usage: result = ricemath.ellipticmodular.version()
% Inputs: none. Output: version string. Errors: none.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_call('version');
end
