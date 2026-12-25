function r = from_key(text)
% FROM_KEY  The index of the constant with an exact key.
%
%   r = ricemath.constants.from_key(text)
%
% Inputs:
%   text - A key as text (case-sensitive), or a cell array of keys.
% Outputs:
%   Index (0-based number), same size as the cell array.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   from_key('speed_of_light')
%   % ans = 0
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('from_key', text);
end
