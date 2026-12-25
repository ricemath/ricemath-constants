function r = is_exact_in(c, year)
% IS_EXACT_IN  True when a constant is exact in the adjustment of a year.
%
%   r = ricemath.constants.is_exact_in(c, year)
%
% Inputs:
%   c - A constant: its index (0-based number) or its key, symbol or name as text. A cell array of text or an array of numbers works element by element.
%   year - A year of an adjustment (a whole number, see years).
% Outputs:
%   Logical array.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   is_exact_in('speed_of_light', 2010)
%   % ans = 1
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('is_exact_in', c, year);
end
