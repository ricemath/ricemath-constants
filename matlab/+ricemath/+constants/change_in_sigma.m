function r = change_in_sigma(c, from_year, to_year)
% CHANGE_IN_SIGMA  The change of a constant between two adjustments, in units of the earlier standard uncertainty.
%
%   r = ricemath.constants.change_in_sigma(c, from_year, to_year)
%
% Inputs:
%   c - A constant: its index (0-based number) or its key, symbol or name as text. A cell array of text or an array of numbers works element by element.
%   from_year - A year of an adjustment (a whole number, see years).
%   to_year - A year of an adjustment (a whole number, see years).
% Outputs:
%   Change, with no unit.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   change_in_sigma('electron_mass', 2014, 2022) > 0
%   % ans = 1
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('change_in_sigma', c, from_year, to_year);
end
