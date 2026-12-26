function [result, err] = ricemath_ellipticmodular_call(name, varargin)
    % Dispatch a generated wrapper through the elementwise MEX gateway.
    % One output: a C status throws ricemath:ellipticmodular:<kind name>.
    % Two outputs: a C status never throws; result is [] and err is a struct
    % with status, kind_name, message, field and reason ([] on success).
    % Copyright (c) 2026 Kevin J. Rice
    prefix = 'ricemath:ellipticmodular:';
    err = [];
    try
        % The plain path first: a record is looked for only after a struct argument is found.
        if any(cellfun(@isstruct, varargin)) && is_uncertain(varargin)
            result = uncertain_call(name, varargin);
            return
        end
        result = ricemath_ellipticmodular_mex(name, varargin{:});
    catch fault
        % Octave adds the MEX function name to errors raised by the gateway.
        message = regexprep(fault.message, '^ricemath_ellipticmodular_mex: ', '');
        % Keep the delimiter in the capture so an empty field remains a token.
        parts = regexp(message, '^([^:]*: )(.*) \(code (\d+)\)$', 'tokens', 'once');
        if isempty(parts) || ~strncmp(fault.identifier, prefix, numel(prefix))
            rethrow(fault);
        end
        field = parts{1}(1:end - 2);
        if isempty(field)
            field = '';
        end
        kind = fault.identifier(numel(prefix) + 1:end);
        text = describe_status(kind, field, parts{2});
        if nargout < 2
            error(fault.identifier, '%s (code %s)', text, parts{3});
        end
        result = [];
        err = struct('status', str2double(parts{3}), 'kind_name', kind, ...
                     'message', text, 'field', field, 'reason', parts{2});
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

function flag = is_uncertain(args)
    % True when an argument is a record with the fields value and std_dev.
    flag = false;
    for k = 1:numel(args)
        a = args{k};
        if isstruct(a) && isfield(a, 'value') && isfield(a, 'std_dev')
            if numel(a) ~= 1
                error('ricemath:ellipticmodular:invalid_input', ...
                      ['an array of structs is not supported: ', ...
                       'pass scalar value and std_dev records']);
            end
            flag = true;
        end
    end
end

function result = uncertain_call(name, args)
    % Call the C propagate function. Plain numbers are exact; the inputs are independent.
    n = numel(args);
    values = zeros(1, n);
    deviations = zeros(1, n);
    for k = 1:n
        a = args{k};
        if isstruct(a)
            if ~(isfield(a, 'value') && isfield(a, 'std_dev'))
                error('ricemath:ellipticmodular:invalid_input', ...
                      'a record needs the fields value and std_dev');
            end
            values(k) = double(a.value);
            deviations(k) = double(a.std_dev);
        else
            values(k) = double(a);
        end
    end
    raw = ricemath_ellipticmodular_mex('propagate', name, values, deviations);
    outputs = {'value'};
    if size(raw, 1) == 3
        outputs = {'sn', 'cn', 'dn'};
    end
    result = struct();
    unavailable = struct();
    for k = 1:size(raw, 1)
        [record, reason] = one_output(raw(k, :), n);
        if ~isempty(reason)
            unavailable.(outputs{k}) = reason;
        end
        result.(outputs{k}) = record;
    end
    if numel(outputs) == 1
        result = result.value;
    end
    result.unavailable = unavailable;
end

function [record, reason] = one_output(row, n)
    % Build the record of one output from a row of the MEX result; warn on near_limit.
    note = row(3);
    kind = mod(note, 256);
    position = floor(note / 256);
    reason = '';
    record = struct('value', row(1), 'std_dev', row(2), 'gradient', row(4:3 + n));
    if kind == 1
        warning('ricemath:ellipticmodular:near_limit', ...
                'near_limit: input %d is within 2 standard deviations of its limit', position);
    elseif kind == 2
        reason = sprintf('unavailable: step at a seam near input %d', position);
    end
end
