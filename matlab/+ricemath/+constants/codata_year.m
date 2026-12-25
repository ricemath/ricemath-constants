function r = codata_year()
% CODATA_YEAR  The year of the CODATA adjustment of the main table.
%
%   r = ricemath.constants.codata_year()
%
% Inputs:
%   none
% Outputs:
%   A whole number.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   codata_year()
%   % ans = 2022
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('codata_year');
end
