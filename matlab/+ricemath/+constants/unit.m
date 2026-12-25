function r = unit(c)
% UNIT  The unit of a constant as text.
%
%   r = ricemath.constants.unit(c)
%
% Inputs:
%   c - A constant: its index (0-based number) or its key, symbol or name as text. A cell array of text or an array of numbers works element by element.
% Outputs:
%   Text such as 'm s-1'; '1' when the number has no unit. A cell array when c has more than one element.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   unit('speed_of_light')
%   % ans = m s-1
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('unit', c);
end
