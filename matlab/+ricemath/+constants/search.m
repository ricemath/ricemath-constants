function r = search(text)
% SEARCH  The indexes of the constants that match a text.
%
%   r = ricemath.constants.search(text)
%
% Inputs:
%   text - Text to search for. Empty text matches every constant.
% Outputs:
%   Row vector of indexes, in the order of the table.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   isequal(search(''), list())
%   % ans = 1
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('search', text);
end
