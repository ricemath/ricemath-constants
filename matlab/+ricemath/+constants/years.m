function r = years()
% YEARS  The years of the adjustments that the library has, oldest first.
%
%   r = ricemath.constants.years()
%
% Inputs:
%   none
% Outputs:
%   Row vector of years.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   years()
%   % ans = 2010 2014 2022
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('years');
end
