function r = list()
% LIST  The indexes of all constants, in the order of the table.
%
%   r = ricemath.constants.list()
%
% Inputs:
%   none
% Outputs:
%   Row vector of indexes.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   list()(1:2)
%   % ans = 0 1
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('list');
end
