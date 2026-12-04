function [result, err] = ricemath_ellipticmodular_call(name, varargin)
    % Dispatch a generated wrapper through the elementwise MEX gateway.
    % One output: a C status throws ricemath:ellipticmodular:<kind name>.
    % Two outputs: a C status never throws; result is [] and err is a struct
    % with status, kind_name, message, field and reason ([] on success).
    % Copyright (c) 2026 Kevin J. Rice
    prefix = 'ricemath:ellipticmodular:';
    err = [];
    try
        result = ricemath_ellipticmodular_mex(name, varargin{:});
    catch fault
        % Octave adds the MEX function name to errors raised by the gateway.
        message = regexprep(fault.message, '^ricemath_ellipticmodular_mex: ', '');
        parts = regexp(message, '^([^:]*): (.*) \(code (\d+)\)$', 'tokens', 'once');
        if isempty(parts) || ~strncmp(fault.identifier, prefix, numel(prefix))
            rethrow(fault);
        end
        kind = fault.identifier(numel(prefix) + 1:end);
        text = describe_status(kind, parts{1}, parts{2});
        if nargout < 2
            error(fault.identifier, '%s (code %s)', text, parts{3});
        end
        result = [];
        err = struct('status', str2double(parts{3}), 'kind_name', kind, ...
                     'message', text, 'field', parts{1}, 'reason', parts{2});
    end
end

function text = describe_status(kind, field, reason)
    % Words of the Rust Display text of the core error.
    switch kind
        case 'invalid_input'
            text = sprintf('invalid input %s: %s', field, reason);
        case 'unsupported'
            text = sprintf('unsupported input %s: %s', field, reason);
        case 'no_value'
            text = sprintf('no value: %s', reason);
        case 'no_convergence'
            text = sprintf('no convergence: %s', reason);
        otherwise
            text = sprintf('%s: %s', kind, reason);
    end
end
