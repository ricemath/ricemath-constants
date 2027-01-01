function [v, s] = measured_in_f32(c, year)
% MEASURED_IN_F32  The value and standard uncertainty of a constant in the adjustment of a year, as single precision.
%
%   [v, s] = ricemath.constants.measured_in_f32(c, year)
%
% Inputs:
%   c - A constant: its index (0-based number) or its key, symbol or name as text. A cell array of text or an array of numbers works element by element.
%   year - A year of an adjustment (a whole number, see years).
% Outputs:
%   [v, s]: two singles, each rounded one time.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   [v, s] = measured_in_f32('electron_mass', 2014); class(v)
%   % ans = single
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    [v, s] = ricemath_constants_mex('measured_in_f32', c, year);
end
