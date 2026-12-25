function r = uncertainty(c)
% UNCERTAINTY  The standard uncertainty of a constant.
%
%   r = ricemath.constants.uncertainty(c)
%
% Inputs:
%   c - A constant: its index (0-based number) or its key, symbol or name as text. A cell array of text or an array of numbers works element by element.
% Outputs:
%   Standard uncertainty, in the unit that unit gives; 0 when exact.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   uncertainty('planck')
%   % ans = 0
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('uncertainty', c);
end
