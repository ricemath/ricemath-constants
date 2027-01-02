--  Physical constants of the CODATA adjustments, each with its standard uncertainty, its unit and
--  a flag that says if it is exact. A function with an invalid input raises Constants_Error.
--  Its message starts with the kind (NotFound, Ambiguous or OutOfRange) and the argument name.
--  The names of the common constants are in the child package Ricemath_Constants.Named.

with Interfaces;
with Ricemath_Constants_Table;

package Ricemath_Constants is

   subtype Real is Long_Float;
   subtype Constant_Id is Ricemath_Constants_Table.Constant_Id;
   type Constant_Array is array (Positive range <>) of Constant_Id;
   type Year_Array is array (Positive range <>) of Integer;

   --  A measured number: a value and its standard deviation. An exact number has a deviation of 0.
   type Measured_Number is record
      Number  : Real;
      Std_Dev : Real;
   end record;

   --  The single-precision form: a 32-bit IEEE number.
   subtype Real_32 is Interfaces.IEEE_Float_32;

   type Measured_Number_F32 is record
      Number  : Real_32;
      Std_Dev : Real_32;
   end record;

   Constants_Error : exception;

   --  One rounding of a double to single precision (to nearest, ties to even).
   --  Raises Constants_Error (OutOfRange, argument Number) when the result is above the single range.
   function Round_To_F32 (Number : Real) return Real_32;

   function Value (C : Constant_Id) return Real;
   function Uncertainty (C : Constant_Id) return Real;
   --  Uncertainty / |value|, with no unit; 0 for an exact constant.
   function Relative_Uncertainty (C : Constant_Id) return Real;
   --  The unit in ASCII (J Hz-1); a number with no unit gives 1.
   function Unit (C : Constant_Id) return String;
   function Is_Exact (C : Constant_Id) return Boolean;
   function Measured (C : Constant_Id) return Measured_Number;
   function Name (C : Constant_Id) return String;
   function Key (C : Constant_Id) return String;

   --  By key, then symbol, then name, without regard to case.
   --  Raises Constants_Error (NotFound or Ambiguous, argument Text).
   function Find (Text : String) return Constant_Id;
   --  By exact key, case-sensitive. Raises Constants_Error (NotFound, argument Text).
   function From_Key (Key_Text : String) return Constant_Id;
   --  Writes the constants whose key, name or alias contains Text into Found, from Found'First.
   --  It gives the number written and stops when Found is full.
   function Search (Text : String; Found : in out Constant_Array) return Natural;
   function List return Constant_Array;
   function Codata_Year return Integer is (2022);

   function Years return Year_Array is ([2010, 2014, 2022]);
   --  The functions with a year raise Constants_Error (OutOfRange, argument Year or C) when the
   --  library has no such adjustment or the adjustment has no such constant.
   function Value_In (C : Constant_Id; Year : Integer) return Real;
   function Measured_In (C : Constant_Id; Year : Integer) return Measured_Number;
   function Is_Exact_In (C : Constant_Id; Year : Integer) return Boolean;
   --  (value in To_Year - value in From_Year) / uncertainty in From_Year; no unit.
   function Change_In_Sigma (C : Constant_Id; From_Year : Integer; To_Year : Integer) return Real;

   --  The single-precision forms: the double result is rounded one time to single precision.
   --  They raise Constants_Error (OutOfRange, argument Number) when a result is above the single range.
   function Value_In_F32 (C : Constant_Id; Year : Integer) return Real_32;
   function Measured_In_F32 (C : Constant_Id; Year : Integer) return Measured_Number_F32;
   function Change_In_Sigma_F32 (C : Constant_Id; From_Year : Integer; To_Year : Integer) return Real_32;

end Ricemath_Constants;
