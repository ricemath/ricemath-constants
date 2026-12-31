--  Replays the fixtures of tests/data against the Ada library and compares each result with the
--  Rust result. Usage: replay <data folder> <file made by the Rust example rust_results>.
--  The Rust file holds the bits of each number, so the comparison there is exact.

with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ada.Unchecked_Conversion;
with Ricemath_Constants;       use Ricemath_Constants;

procedure Replay is

   Test_Failure : exception;

   Checks : Natural := 0;

   procedure Fail (Text : String) is
   begin
      Ada.Text_IO.Put_Line ("FAILED: " & Text);
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
      raise Test_Failure with Text;
   end Fail;

   procedure Check (Ok : Boolean; Text : String) is
   begin
      Checks := Checks + 1;
      if not Ok then
         Fail (Text);
      end if;
   end Check;

   --  Field N (from 1) of a line with tab separators.
   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = N then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = N then Line (First .. Line'Last) else "");
   end Field;

   function To_Real is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Real);

   function From_Bits (Hex : String) return Real is
      use type Interfaces.Unsigned_64;
      V : Interfaces.Unsigned_64 := 0;
   begin
      for Ch of Hex loop
         V := V * 16 + Interfaces.Unsigned_64 (Character'Pos (Ch) -
           (if Ch <= '9' then Character'Pos ('0') else Character'Pos ('a') - 10));
      end loop;
      return To_Real (V);
   end From_Bits;

   function Id (I : Natural) return Constant_Id is (Constant_Id'Val (I));

   --  The same tolerances as the Rust tests and the Node replay.
   function Near (Got : Real; Want : Real; Tol : Real) return Boolean is (abs (Got - Want) <= Tol);

   --  A call that must raise Constants_Error whose message starts with the kind.
   function Raises_Out_Of_Range (Row : Natural; Year : Integer; Kind : Character) return Boolean is
   begin
      case Kind is
         when 'v' =>
            if Value_In (Id (Row), Year) = 0.0 then
               return False;
            end if;
         when 'm' =>
            if Measured_In (Id (Row), Year).Number = 0.0 then
               return False;
            end if;
         when others =>
            if Is_Exact_In (Id (Row), Year) then
               return False;
            end if;
      end case;
      return False;
   exception
      when E : Constants_Error =>
         return Ada.Strings.Fixed.Index (Ada.Exceptions.Exception_Message (E), "OutOfRange") = 1;
   end Raises_Out_Of_Range;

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
            Check (Ada.Strings.Fixed.Index (Msg, " " & Input & ":") > 0, Text & ": argument in " & Msg);
         end;
   end Expect_Error;

   --  Runs Each on every data line of a file, without the header.
   procedure For_Each_Line (Path : String; Each : not null access procedure (Line : String)) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      if not Ada.Text_IO.End_Of_File (File) then
         declare
            Header : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Check (Header'Length > 0, "header of " & Path);
         end;
      end if;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 then
               Each.all (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end For_Each_Line;

   procedure Named_Row (Line : String) is
      C    : constant Constant_Id := Find (Field (Line, 2));
      Want : constant Real := Real'Value (Field (Line, 3));
   begin
      Check (Near (Value (C), Want, 1.0e-15 * abs Want), "named " & Field (Line, 1));
      Check (Uncertainty (C) = Real'Value (Field (Line, 4)), "named sd " & Field (Line, 1));
   end Named_Row;

   procedure Relation_Row (Line : String) is
   begin
      Check (Key (From_Key (Field (Line, 1))) = Field (Line, 1), "table " & Field (Line, 1));
   end Relation_Row;

   Year_Rows : Natural := 0;

   procedure Year_Row (Line : String) is
      C    : constant Constant_Id := Find (Field (Line, 2));
      Year : constant Integer := Integer'Value (Field (Line, 3));
      From : constant Integer := Integer'Value (Field (Line, 4));
      Want : constant Real := Real'Value (Field (Line, 5));
   begin
      Year_Rows := Year_Rows + 1;
      if Field (Line, 1) = "value" then
         Check (Near (Value_In (C, Year), Want, 1.0e-15 * abs Want), "year value " & Field (Line, 2));
      else
         declare
            M   : constant Measured_Number := Measured_In (C, From);
            Tol : constant Real := 3.0e-16 * abs M.Number / M.Std_Dev + 1.0e-12 * abs Want;
         begin
            Check (Near (Change_In_Sigma (C, From, Year), Want, Tol), "sigma " & Field (Line, 2));
         end;
      end if;
   end Year_Row;

   procedure Rust_Row (Line : String) is
      Kind : constant String := Field (Line, 1);
   begin
      if Kind = "constant" then
         declare
            C : constant Constant_Id := Id (Natural'Value (Field (Line, 2)));
         begin
            Check (Key (C) = Field (Line, 3), "key " & Field (Line, 3));
            Check (Value (C) = From_Bits (Field (Line, 4)), "bits value " & Key (C));
            Check (Uncertainty (C) = From_Bits (Field (Line, 5)), "bits sd " & Key (C));
            Check (Relative_Uncertainty (C) = From_Bits (Field (Line, 6)), "bits relative " & Key (C));
            Check (Is_Exact (C) = (Field (Line, 7) = "1"), "exact " & Key (C));
            Check (Unit (C) = Field (Line, 8), "unit " & Key (C));
            Check (Name (C) = Field (Line, 9), "name " & Key (C));
         end;
      elsif Kind = "year" then
         declare
            I    : constant Natural := Natural'Value (Field (Line, 2));
            Year : constant Integer := Integer'Value (Field (Line, 3));
         begin
            if Field (Line, 4) = "err" then
               Check (Raises_Out_Of_Range (I, Year, 'v'), "error value_in " & Field (Line, 2));
               Check (Raises_Out_Of_Range (I, Year, 'm'), "error measured_in " & Field (Line, 2));
               Check (Raises_Out_Of_Range (I, Year, 'e'), "error is_exact_in " & Field (Line, 2));
            else
               Check (Value_In (Id (I), Year) = From_Bits (Field (Line, 4)), "bits value_in");
               Check (Measured_In (Id (I), Year).Std_Dev = From_Bits (Field (Line, 5)), "bits measured_in");
               Check (Is_Exact_In (Id (I), Year) = (Field (Line, 6) = "1"), "bits is_exact_in");
            end if;
         end;
      elsif Kind = "sigma" then
         declare
            I : constant Natural := Natural'Value (Field (Line, 2));
            A : constant Integer := Integer'Value (Field (Line, 3));
            B : constant Integer := Integer'Value (Field (Line, 4));
         begin
            if Field (Line, 5) = "err" then
               declare
                  Dummy : Real;
               begin
                  Dummy := Change_In_Sigma (Id (I), A, B);
                  Check (Dummy /= Dummy, "error sigma " & Field (Line, 2));
               exception
                  when Constants_Error => Checks := Checks + 1;
               end;
            else
               Check (Change_In_Sigma (Id (I), A, B) = From_Bits (Field (Line, 5)), "bits sigma");
            end if;
         end;
      elsif Kind = "year_main" then
         Check (Codata_Year = Integer'Value (Field (Line, 2)), "codata year");
      end if;
   end Rust_Row;

   procedure Bad_Year is
      V : constant Real := Value_In (Id (0), 2018);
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

   procedure Bad_Order is
      S : constant Real := Change_In_Sigma (Find ("planck"), 2022, 2018);
   begin
      Ada.Text_IO.Put_Line (Real'Image (S));
   end Bad_Order;

begin
   if Ada.Command_Line.Argument_Count /= 2 then
      Ada.Text_IO.Put_Line ("usage: replay <data folder> <rust results file>");
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
      return;
   end if;
   declare
      Dir : constant String := Ada.Command_Line.Argument (1);
   begin
      For_Each_Line (Dir & "/named_constants.tsv", Named_Row'Access);
      For_Each_Line (Dir & "/codata_relations.tsv", Relation_Row'Access);
      For_Each_Line (Dir & "/earlier_years.tsv", Year_Row'Access);
   end;
   declare
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ada.Command_Line.Argument (2));
      while not Ada.Text_IO.End_Of_File (File) loop
         Rust_Row (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
   end;
   Expect_Error ("OutOfRange", "Year", "year", Bad_Year'Access);
   Expect_Error ("NotFound", "Text", "find", Bad_Text'Access);
   Expect_Error ("NotFound", "Key_Text", "from_key", Bad_Key'Access);
   Expect_Error ("OutOfRange", "To_Year", "order", Bad_Order'Access);
   Check (Year_Rows > 0, "year rows");
   Ada.Text_IO.Put_Line ("replay ok:" & Natural'Image (Checks) & " checks");
end Replay;
