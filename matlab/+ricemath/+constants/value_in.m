function r = value_in(c, year)
% VALUE_IN  The value of a constant in the adjustment of a year.
%
%   r = ricemath.constants.value_in(c, year)
%
% Inputs:
%   c - A constant: its index (0-based number) or its key, symbol or name as text. A cell array of text or an array of numbers works element by element.
%   year - A year of an adjustment (a whole number, see years).
% Outputs:
%   Value, in the unit that unit gives.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   value_in('speed_of_light', 2014)
%   % ans = 299792458
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('value_in', c, year);
end
