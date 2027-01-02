function build(library, outdir)
% BUILD  Build the MEX file of the package ricemath constants.
%
%   build(library)
%   build(library, outdir)
%
% Inputs:
%   library - Path of the C library (libricemath_constants_capi.a), as text.
%   outdir  - Folder for the MEX file, as text. Default: this folder.
% Outputs:
%   none. The file ricemath_constants_mex is written to outdir.
% Errors:
%   An error of the compiler stops the build.
% Example:
%   build('libricemath_constants_capi.a')
%   addpath(pwd)

  here = fileparts(mfilename('fullpath'));
  if nargin < 2
    outdir = here;
  end
  source = fullfile(here, 'ricemath_constants_mex.c');
  include = ['-I' fullfile(here, '..', 'capi', 'include')];
  if exist('OCTAVE_VERSION', 'builtin')
    % The mkoctfile of some machines adds -flto=auto, and the link step then fails
    % with an internal compiler error. Switch LTO off; this changes no result.
    cmd = sprintf('CFLAGS="-fno-lto" LDFLAGS="-fno-lto" mkoctfile --mex -o "%s" "%s" "%s" "%s" -lpthread -ldl -lm', ...
                  fullfile(outdir, 'ricemath_constants_mex'), source, include, library);
    [status, text] = system(cmd);
    if status ~= 0
      error('ricemath:constants:internal', 'build: %s', text);
    end
  else
    mex('-outdir', outdir, '-output', 'ricemath_constants_mex', include, source, library, ...
        '-lpthread', '-ldl', '-lm');
  end
end
