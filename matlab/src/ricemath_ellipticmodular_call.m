function result = ricemath_ellipticmodular_call(name, varargin)
    % Dispatch a generated wrapper through the elementwise MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_ellipticmodular_mex(name, varargin{:});
end
