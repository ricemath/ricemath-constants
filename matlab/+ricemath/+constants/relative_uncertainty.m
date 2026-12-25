function r = relative_uncertainty(c)
% RELATIVE_UNCERTAINTY  The relative standard uncertainty of a constant.
%
%   r = ricemath.constants.relative_uncertainty(c)
%
% Inputs:
%   c - A constant: its index (0-based number) or its key, symbol or name as text. A cell array of text or an array of numbers works element by element.
% Outputs:
%   Uncertainty divided by the absolute value, with no unit; 0 when exact.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   relative_uncertainty('fine_structure_constant') < 1e-9
%   % ans = 1
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('relative_uncertainty', c);
end
