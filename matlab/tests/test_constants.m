% test_constants: the tests of the MATLAB and Octave package (run under Octave by tools/gate.sh).
%
% Environment: RICEMATH_ROOT (the repository), RUST_RESULTS (the file that
% `cargo run -p ricemath-constants-wasm --example rust_results` prints). The MEX file and
% matlab/ must be on the path; tools/gate.sh does both.
root = getenv('RICEMATH_ROOT');
rc = 'ricemath.constants';
checks = 0;

% --- coverage: each C function has an .m file or is named on the README page
header = fileread(fullfile(root, 'capi/include/ricemath_constants.h'));
c_names = regexp(header, 'int32_t rm_constants_(\w+)\(', 'tokens');
readme = fileread(fullfile(root, 'matlab/README.md'));
assert(numel(c_names) >= 40, 'header parsed');
for i = 1:numel(c_names)
  n = c_names{i}{1};
  if exist(fullfile(root, 'matlab/+ricemath/+constants', [n '.m']), 'file') ~= 2
    assert(~isempty(strfind(readme, ['`' n '`'])), ['no .m file and no reason on the page: ' n]);
  end
  checks = checks + 1;
end

% --- every .m file has the help text parts
files = dir(fullfile(root, 'matlab/+ricemath/+constants/*.m'));
assert(numel(files) == 41, 'number of .m files');
for i = 1:numel(files)
  text = fileread(fullfile(files(i).folder, files(i).name));
  for part = {'Inputs:', 'Outputs:', 'Errors:', 'Example:'}
    assert(~isempty(strfind(text, part{1})), [files(i).name ' lacks ' part{1}]);
  end
  checks = checks + 1;
end

% --- replay of the Rust results, bit for bit
path = getenv('RUST_RESULTS');
assert(~isempty(path), 'RUST_RESULTS is not set (tools/gate.sh sets it)');
lines = strsplit(strtrim(fileread(path)), "\n");
for li = 1:numel(lines)
  r = strsplit(lines{li}, "\t");
  switch r{1}
    case 'constant'
      i = str2double(r{2});
      [v, s] = ricemath.constants.measured(i);
      assert(strcmp(hexof(v), r{4}) && strcmp(hexof(s), r{5}), r{3});
      assert(strcmp(hexof(ricemath.constants.value(i)), r{4}));
      assert(strcmp(hexof(ricemath.constants.uncertainty(i)), r{5}));
      assert(strcmp(hexof(ricemath.constants.relative_uncertainty(i)), r{6}));
      assert(ricemath.constants.is_exact(i) == (r{7} == '1'));
      assert(strcmp(ricemath.constants.unit(i), r{8}));
      assert(strcmp(ricemath.constants.name(i), r{9}));
      assert(strcmp(ricemath.constants.key(i), r{3}));
      assert(ricemath.constants.from_key(r{3}) == i);
      assert(ricemath.constants.find(r{3}) == i);
    case 'year'
      i = str2double(r{2}); y = str2double(r{3});
      if strcmp(r{4}, 'err')
        assert(strcmp(error_id(@() ricemath.constants.value_in(i, y)), 'ricemath:constants:invalid_input'));
        assert(strcmp(error_id(@() ricemath.constants.measured_in(i, y)), 'ricemath:constants:invalid_input'));
      else
        [v, s] = ricemath.constants.measured_in(i, y);
        assert(strcmp(hexof(v), r{4}) && strcmp(hexof(s), r{5}));
        assert(strcmp(hexof(ricemath.constants.value_in(i, y)), r{4}));
        assert(ricemath.constants.is_exact_in(i, y) == (r{6} == '1'));
      end
    case 'sigma'
      i = str2double(r{2}); a = str2double(r{3}); b = str2double(r{4});
      if strcmp(r{5}, 'err')
        assert(strcmp(error_id(@() ricemath.constants.change_in_sigma(i, a, b)), 'ricemath:constants:invalid_input'));
      else
        assert(strcmp(hexof(ricemath.constants.change_in_sigma(i, a, b)), r{5}));
      end
    case 'named'
      assert(strcmp(hexof(ricemath_constants_mex(r{2})), r{3}), r{2});
      [v, s] = ricemath_constants_mex([r{2} '_u']);
      assert(strcmp(hexof(v), r{3}) && strcmp(hexof(s), r{4}), r{2});
    case 'year_main'
      assert(ricemath.constants.codata_year() == str2double(r{2}));
    case 'years'
      assert(isequal(ricemath.constants.years(), str2num(strrep(strrep(r{2}, '[', ''), ']', ''))));  %#ok<ST2NM>
  end
  checks = checks + 1;
end
assert(checks > 1000, 'too few replay rows');

% --- oracle fixtures of the named constants (tolerance of the other bindings: 1e-15 relative)
rows = strsplit(strtrim(fileread(fullfile(root, 'tests/data/named_constants.tsv'))), "\n");
for li = 2:numel(rows)
  f = strsplit(rows{li}, "\t");
  want = str2double(f{3});
  got = ricemath_constants_mex(f{1});
  assert(abs(got - want) <= 1e-15 * abs(want), f{1});
  [~, s] = ricemath.constants.measured(f{2});
  assert(s == str2double(f{4}), f{1});
  assert(got == ricemath.constants.value(f{2}), f{1});
end

% --- arrays work element by element, text and numbers
assert(isequal(ricemath.constants.value([0 1]), [ricemath.constants.value(0) ricemath.constants.value(1)]));
assert(isequal(size(ricemath.constants.value(zeros(2, 3))), [2 3]));
assert(isequal(ricemath.constants.value({'speed_of_light'; 'mu_0'}), [ricemath.constants.value(0); ricemath.constants.value(1)]));
assert(iscellstr(ricemath.constants.key([0 1])));
assert(islogical(ricemath.constants.is_exact([0 1])));
assert(isequal(ricemath.constants.value_in(0, [2010 2014]), ricemath.constants.value(0) * [1 1]));
assert(isequal(ricemath.constants.search(''), ricemath.constants.list()));
assert(strcmp(error_id(@() ricemath.constants.value_in([0 1 2], [2010 2014])), 'ricemath:constants:length'));

% --- errors: identifier by kind, message with the argument name
assert(strcmp(error_id(@() ricemath.constants.value('no such constant')), 'ricemath:constants:invalid_input'));
assert(strcmp(error_id(@() ricemath.constants.value(1.5)), 'ricemath:constants:invalid_input'));
assert(strcmp(error_id(@() ricemath.constants.value(-1)), 'ricemath:constants:overflow'));
assert(strcmp(error_id(@() ricemath.constants.value(1e6)), 'ricemath:constants:invalid_input'));
assert(strcmp(error_id(@() ricemath.constants.value_in(0, 70000)), 'ricemath:constants:overflow'));
assert(strcmp(error_id(@() ricemath.constants.value({1})), 'ricemath:constants:invalid_input'));
assert(strcmp(error_id(@() ricemath.constants.find(5)), 'ricemath:constants:invalid_input'));
try
  ricemath.constants.value_in(0, 2000);
  error('test: no error');
catch err
  assert(~isempty(strfind(err.message, 'year')), err.message);
end
try
  ricemath.constants.change_in_sigma(0, 2010, 1999);
  error('test: no error');
catch err
  assert(~isempty(strfind(err.message, 'to_year')), err.message);
end

% --- single-precision forms: the plain result rounded one time, class single, one call of each form
named = {'speed_of_light', 'planck', 'reduced_planck', 'elementary_charge', 'boltzmann', 'avogadro', 'gas_constant', ...
         'gravitation', 'electron_mass', 'proton_mass', 'neutron_mass', 'atomic_mass_constant', 'fine_structure', ...
         'vacuum_permittivity', 'vacuum_permeability', 'stefan_boltzmann', 'rydberg', 'bohr_radius', 'bohr_magneton', 'faraday'};
for i = 1:numel(named)
  g = feval(['ricemath.constants.' named{i} '_f32']);
  assert(isa(g, 'single') && g == single(ricemath_constants_mex(named{i})), named{i});
  checks = checks + 1;
end
assert(ricemath.constants.speed_of_light_f32() == single(299792458));
assert(isa(ricemath.constants.value_in_f32('planck', 2014), 'single'));
assert(ricemath.constants.value_in_f32('planck', 2014) == single(ricemath.constants.value_in('planck', 2014)));
[v32, s32] = ricemath.constants.measured_in_f32('electron_mass', 2014);
[v64, s64] = ricemath.constants.measured_in('electron_mass', 2014);
assert(isa(v32, 'single') && isa(s32, 'single') && v32 == single(v64) && s32 == single(s64));
assert(ricemath.constants.change_in_sigma_f32('electron_mass', 2014, 2022) == single(ricemath.constants.change_in_sigma('electron_mass', 2014, 2022)));
assert(strcmp(error_id(@() ricemath.constants.value_in_f32(0, 2000)), 'ricemath:constants:invalid_input'));

printf('matlab tests: %d checks passed\n', checks);
