function [v, s] = measured(c)
% MEASURED  The value and standard uncertainty of a constant.
%
%   [v, s] = ricemath.constants.measured(c)
%
% Inputs:
%   c - A constant: its index (0-based number) or its key, symbol or name as text. A cell array of text or an array of numbers works element by element.
% Outputs:
%   [v, s]: v is the value and s the standard uncertainty, both in the unit that unit gives.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   [v, s] = measured('electron_mass'); s > 0
%   % ans = 1
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    [v, s] = ricemath_constants_mex('measured', c);
end
