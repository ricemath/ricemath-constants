function test_random()
% test_random: checks the package against a table of new random inputs (run under Octave by the gate).
%
% Environment: RICEMATH_RANDOM_TABLE (the file that `python3 -I tools/random_check.py --table FILE`
% writes; its first line is `# seed N`), RICEMATH_ROOT (the repository), RICEMATH_RANDOM_REQUIRED
% (1 in the gate: a missing table, or a table with no case for this package, is a failure).
% To repeat a failed run, make the table again with RICEMATH_RANDOM_SEED=<seed>.
%
% Each case is compared (a) with the result of the Rust library in the table, with the same bits, and
% (b) with the plain function of this package at the same inputs.
  NATIVE_REL_LIMIT = 1e-4;   % limit for a form that is not the plain result rounded one time
  MAX_PRINTED = 20;          % failures shown in full
  required = strcmp(getenv('RICEMATH_RANDOM_REQUIRED'), '1');
  path = getenv('RICEMATH_RANDOM_TABLE');
  if isempty(path)
    if required, error('test_random: RICEMATH_RANDOM_REQUIRED=1 and RICEMATH_RANDOM_TABLE is not set'); end
    printf('random-input test skipped: RICEMATH_RANDOM_TABLE is not set\n');
    return;
  end
  if exist(path, 'file') ~= 2
    error('test_random: table not found: %s', path);
  end
  root = getenv('RICEMATH_ROOT');
  if isempty(root), root = fullfile(fileparts(mfilename('fullpath')), '..', '..'); end
  gateway = fileread(fullfile(root, 'matlab', 'ricemath_constants_mex.c'));
  lines = strsplit(strtrim(fileread(path)), "\n");
  tok = regexp(lines{1}, '^# seed (\d+)$', 'tokens');
  if isempty(tok), error('test_random: first line of the table is not "# seed N"'); end
  seed = tok{1}{1};
  cases = 0; failures = 0; skipped = {};
  for li = 2:numel(lines)
    if isempty(lines{li}) || lines{li}(1) == '#', continue; end
    f = strsplit(lines{li}, "\t");
    name = f{1};
    has_m = exist(fullfile(root, 'matlab/+ricemath/+constants', [name '.m']), 'file') == 2;
    if ~has_m && isempty(strfind(gateway, ['{"' name '",']))
      if ~any(strcmp(skipped, name)), skipped{end + 1} = name; end  %#ok<AGROW>
      continue;
    end
    cases = cases + 1;
    inputs = cellfun(@decode, f(2:end-1), 'UniformOutput', false);
    inputs = cellfun(@(x, t) cast_input(x, t), inputs, cellfun(@(s) s(1), f(2:end-1), 'UniformOutput', false), 'UniformOutput', false);
    want = decode(f{end});
    msg = check_case(name, inputs, want, has_m, NATIVE_REL_LIMIT);
    if ~isempty(msg)
      failures = failures + 1;
      if failures <= MAX_PRINTED
        printf('FAIL seed %s function %s inputs %s\n  %s\n', seed, name, strjoin(f(2:end-1), ' '), msg);
      end
    end
  end
  if cases == 0
    if required, error('test_random: the table has no case for matlab/'); end
    printf('random-input test: the table has no case for this package\n');
    return;
  end
  if failures > 0
    printf('repeat with RICEMATH_RANDOM_SEED=%s\n', seed);
    error('test_random: %d of %d cases failed (seed %s)', failures, cases, seed);
  end
  printf('random-input test: seed %s, %d cases, %d functions not in this package, 0 failures\n', seed, cases, numel(skipped));
end

function v = decode(cell_text)
% One cell of the table: i:N whole number, d:HEX double, f:HEX single, u:A,B a pair.
  kind = cell_text(1);
  body = cell_text(3:end);
  switch kind
    case 'i', v = str2double(body);
    case 'd', v = hex2num(body);
    case 'f', v = double(hex2num(body, 'single'));  % a single is exact as a double
    case 'u'
      parts = strsplit(body, ',');
      v = [decode(parts{1}), decode(parts{2})];
    otherwise, error('test_random: unknown cell %s', cell_text);
  end
end

function out = call(name, has_m, inputs, nout)
  out = cell(1, nout);
  if has_m
    fn = str2func(['ricemath.constants.' name]);
    [out{:}] = fn(inputs{:});
  else
    [out{:}] = ricemath_constants_mex(name, inputs{:});
  end
end

function msg = check_case(name, inputs, want, has_m, native_limit)
  msg = '';
  nout = numel(want);
  got = call(name, has_m, inputs, nout);
  gotv = cellfun(@double, got);
  % (a) the bits of the Rust result
  same = arrayfun(@(a, b) strcmp(num2hex(a), num2hex(b)) || (isnan(a) && isnan(b)), gotv, want);
  if ~all(same)
    msg = sprintf('octave result %s, rust result %s', mat2str(gotv, 17), mat2str(want, 17));
    return;
  end
  is_f32 = numel(name) > 4 && strcmp(name(end-3:end), '_f32');
  if is_f32 && ~all(cellfun(@(x) isa(x, 'single'), got))
    msg = 'an _f32 form must give single';
    return;
  end
  % (b) the plain function at the same inputs
  is_u = numel(name) > 2 && strcmp(name(end-1:end), '_u');
  if ~is_f32 && ~is_u, return; end
  if is_f32, base = name(1:end-4); else, base = name(1:end-2); end
  plain_has_m = exist(fullfile(fileparts(mfilename('fullpath')), '..', '+ricemath/+constants', [base '.m']), 'file') == 2;
  plain_nout = nout;
  if is_u, plain_nout = 1; end   % the plain getter gives the value only
  plain = call(base, plain_has_m, cellfun(@double, inputs, 'UniformOutput', false), plain_nout);
  plainv = cellfun(@double, plain);
  if is_f32
    expected = double(single(plainv));
    if ~isequal(gotv, expected)
      msg = sprintf('octave %s, plain function rounded to single %s', mat2str(gotv, 17), mat2str(expected, 17));
    end
  else
    rel = abs(gotv(1) - plainv(1)) / max(abs(plainv(1)), realmin);
    if rel > native_limit
      msg = sprintf('octave %s, plain function %s, relative difference %g', mat2str(gotv, 17), mat2str(plainv, 17), rel);
    end
  end
end

function x = cast_input(x, kind)
% An input of the kind f: is a single.
  if kind == 'f', x = single(x); end
end
