function r = find(text)
% FIND  The index of the constant that matches a text.
%
%   r = ricemath.constants.find(text)
%
% Inputs:
%   text - A key, symbol or name as text, or a cell array of such text.
% Outputs:
%   Index (0-based number), same size as the cell array.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   find('speed_of_light')
%   % ans = 0
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('find', text);
end
