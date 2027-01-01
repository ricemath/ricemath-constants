function r = elementary_charge_f32()
% ELEMENTARY_CHARGE_F32  The value of a named constant as single precision (key elementary_charge).
%
%   r = ricemath.constants.elementary_charge_f32()
%
% Inputs:
%   none
% Outputs:
%   A single: the value rounded one time.
% Errors:
%   ricemath:constants:invalid_input (not a number, not a whole number, not text, or no such constant), ricemath:constants:overflow (a number outside the range of its type), ricemath:constants:length, ricemath:constants:null_pointer, ricemath:constants:internal. The message is '<argument>: <reason>'.
% Example:
%   class(elementary_charge_f32())
%   % ans = single
%
% Written by tools/gen_matlab.py from capi/include/ricemath_constants.h; do not edit by hand.
    r = ricemath_constants_mex('elementary_charge_f32');
end
