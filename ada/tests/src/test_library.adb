--  Checks of the behaviour of the library that need no outside data: the replay of the fixtures
--  of tests/data is another task. A failed check raises an exception and the program stops.

with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Constants;       use Ricemath_Constants;
with Ricemath_Constants.Named;
with Random_Names;
with Ricemath_Constants_Table;
use all type Ricemath_Constants_Table.Constant_Id;

procedure Test_Library is

   use type Real_32;

   Test_Failure : exception;

   Checks : Natural := 0;

   procedure Check (Ok : Boolean; Text : String) is
   begin
      Checks := Checks + 1;
      if not Ok then
         Ada.Text_IO.Put_Line ("FAILED: " & Text);
         raise Test_Failure with Text;
      end if;
   end Check;

   --  Calls a function that must raise Constants_Error; the message must hold both words.
   procedure Expect_Error (Kind : String; Input : String; Text : String; Call : access procedure) is
   begin
      Call.all;
      Check (False, Text & ": no exception");
   exception
      when E : Constants_Error =>
         declare
            Msg : constant String := Ada.Exceptions.Exception_Message (E);
         begin
            Check (Ada.Strings.Fixed.Index (Msg, Kind) = Msg'First, Text & ": kind in " & Msg);
            Check (Ada.Strings.Fixed.Index (Msg, Input) > 0, Text & ": argument in " & Msg);
         end;
   end Expect_Error;

   procedure Bad_Year is
      V : constant Real := Value_In (C_Planck, 2018);
   begin
      Ada.Text_IO.Put_Line (Real'Image (V));
   end Bad_Year;

   procedure Bad_Text is
      C : constant Constant_Id := Find ("no such constant");
   begin
      Ada.Text_IO.Put_Line (Constant_Id'Image (C));
   end Bad_Text;

   procedure Bad_Key is
      C : constant Constant_Id := From_Key ("Planck");
   begin
      Ada.Text_IO.Put_Line (Constant_Id'Image (C));
   end Bad_Key;

   procedure Exact_Divide is
      S : constant Real := Change_In_Sigma (C_Planck, 2022, 2022);
   begin
      Ada.Text_IO.Put_Line (Real'Image (S));
   end Exact_Divide;

   procedure Too_Large is
      Ignored : constant Real_32 := Round_To_F32 (1.0E300);
   begin
      Ada.Text_IO.Put_Line (Real_32'Image (Ignored));
   end Too_Large;

   All_Ids : constant Constant_Array := List;
   Found   : Constant_Array (1 .. 40);
   N       : Natural;

begin
   Check (All_Ids'Length = Ricemath_Constants_Table.Count, "list has every constant");
   Check (Codata_Year = 2022 and then Years = [2010, 2014, 2022], "years");
   Check (Find ("c") = C_Speed_Of_Light, "symbol c");
   Check (Find ("PLANCK") = C_Planck, "key without case");
   Check (From_Key ("planck") = C_Planck, "exact key");
   Check (Key (C_Planck) = "planck", "key text");
   Check (Name (C_Speed_Of_Light) = "speed of light in vacuum", "name text");
   Check (Unit (C_Speed_Of_Light) = "m s-1", "unit text");
   Check (Is_Exact (C_Planck) and then Uncertainty (C_Planck) = 0.0, "planck is exact");
   Check (not Is_Exact (C_Electron_Mass) and then Uncertainty (C_Electron_Mass) > 0.0, "mass is measured");
   Check (Relative_Uncertainty (C_Planck) = 0.0, "no relative uncertainty for exact");
   Check (Measured (C_Electron_Mass).Std_Dev = Uncertainty (C_Electron_Mass), "measured deviation");
   Check (Ricemath_Constants.Named.Planck = Value (C_Planck), "named value");
   Check (Ricemath_Constants.Named.Planck_U = Measured (C_Planck), "named measured");
   Check (Value_In (C_Planck, 2022) = Value (C_Planck), "value in 2022");
   Check (Is_Exact_In (C_Planck, 2022) and then not Is_Exact_In (C_Planck, 2014), "exact in years");
   Check (Measured_In (C_Planck, 2014).Std_Dev > 0.0, "measured in 2014");
   Check (Change_In_Sigma (C_Planck, 2010, 2014) /= 0.0, "change in sigma");
   N := Search ("neutron mass", Found);
   Check (N in 1 .. 40, "search finds");
   Check ((for some I in 1 .. N => Found (I) = C_Neutron_Mass), "search has neutron mass");
   Check (Search ("", Found (1 .. 0)) = 0, "search with no room");
   Expect_Error ("OutOfRange", "Year", "bad year", Bad_Year'Access);
   Expect_Error ("NotFound", "Text", "bad text", Bad_Text'Access);
   Expect_Error ("NotFound", "Key_Text", "bad key", Bad_Key'Access);
   Expect_Error ("OutOfRange", "From_Year", "exact divisor", Exact_Divide'Access);
   --  The single-precision forms: the plain result rounded one time; a number above the range is an error.
   for K in 1 .. Random_Names.Count loop
      declare
         Plain_Result : constant Real := Random_Names.Plain (K).all;
      begin
         Check (Random_Names.Single (K).all = Real_32 (Plain_Result), "f32 form of named constant" & Integer'Image (K));
         Check (Random_Names.Uncertain (K).all.Number = Plain_Result, "uncertain form of named constant" & Integer'Image (K));
      end;
   end loop;
   Check (Value_In_F32 (C_Planck, 2014) = Real_32 (Value_In (C_Planck, 2014)), "value_in_f32");
   Check (Measured_In_F32 (C_Planck, 2014).Std_Dev = Real_32 (Measured_In (C_Planck, 2014).Std_Dev), "measured_in_f32");
   Check (Change_In_Sigma_F32 (C_Planck, 2010, 2014) = Real_32 (Change_In_Sigma (C_Planck, 2010, 2014)),
          "change_in_sigma_f32");
   Check (Round_To_F32 (0.1) = 0.1, "one rounding of 0.1");
   Expect_Error ("OutOfRange", "Number", "above the single range", Too_Large'Access);
   Ada.Text_IO.Put_Line ("test_library:" & Natural'Image (Checks) & " checks passed");
end Test_Library;
