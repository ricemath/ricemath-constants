--  Reads the table of random cases that tools/random_check.py writes (the file named by
--  RICEMATH_RANDOM_TABLE) and calls each function of the table that ada/ has, by its name.
--  Each result is compared with the Rust result of the table and with the plain function.
--  With RICEMATH_RANDOM_REQUIRED=1 a missing table or a table with no case for ada/ is a failure.
--  With no table variable the program prints one line and passes.

with Ada.Command_Line;
with Ada.Environment_Variables;
with Ada.Exceptions;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with Random_Names;
with Ricemath_Constants;       use Ricemath_Constants;

procedure Random_Check is

   use type Interfaces.Unsigned_64;
   use type Real_32;

   --  The port gives the same bits as the Rust function for each plain function, so the limit is 0.
   Rust_Limit : constant Real := 0.0;
   --  A form of the single-precision kind is the plain result rounded one time: the same bits.
   Form_Limit : constant Real_32 := 0.0;

   Required : constant Boolean :=
     Ada.Environment_Variables.Exists ("RICEMATH_RANDOM_REQUIRED")
     and then Ada.Environment_Variables.Value ("RICEMATH_RANDOM_REQUIRED") = "1";

   Seed     : String (1 .. 32) := [others => ' '];
   Seed_Len : Natural := 0;
   Cases    : Natural := 0;
   Failures : Natural := 0;

   type Kind_Type is (None, Dbl, Sgl, Int, Unc);

   type Answer (Kind : Kind_Type := None) is record
      case Kind is
         when None => null;
         when Dbl  => D : Real;
         when Sgl  => S : Real_32;
         when Int  => I : Integer;
         when Unc  => N, Sd : Real;
      end case;
   end record;

   type Int_Array is array (1 .. 3) of Integer;

   function Bits_64 is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Real);
   function Bits_32 is new Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Real_32);

   function Hex (Text : String) return Interfaces.Unsigned_64 is
      V : Interfaces.Unsigned_64 := 0;
   begin
      for Ch of Text loop
         V := V * 16 + Interfaces.Unsigned_64
           (Character'Pos (Ch) - (if Ch <= '9' then Character'Pos ('0') else Character'Pos ('a') - 10));
      end loop;
      return V;
   end Hex;

   --  The fields of a line with tab separators.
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

   function Field_Count (Line : String) return Positive is
      N : Positive := 1;
   begin
      for Ch of Line loop
         if Ch = ASCII.HT then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Field_Count;

   function Parse (Text : String) return Answer is
      Comma : Natural := 0;
   begin
      if Text'Length < 3 then
         return (Kind => None);
      end if;
      case Text (Text'First) is
         when 'd' => return (Kind => Dbl, D => Bits_64 (Hex (Text (Text'First + 2 .. Text'Last))));
         when 'f' => return (Kind => Sgl, S => Bits_32 (Interfaces.Unsigned_32 (Hex (Text (Text'First + 2 .. Text'Last)))));
         when 'i' => return (Kind => Int, I => Integer'Value (Text (Text'First + 2 .. Text'Last)));
         when 'u' =>
            for K in Text'Range loop
               if Text (K) = ',' then
                  Comma := K;
               end if;
            end loop;
            return (Kind => Unc,
                    N => Bits_64 (Hex (Text (Text'First + 4 .. Comma - 1))),
                    Sd => Bits_64 (Hex (Text (Comma + 3 .. Text'Last))));
         when others => return (Kind => None);
      end case;
   end Parse;

   function Image (A : Answer) return String is
     (case A.Kind is
         when None => "none",
         when Dbl  => Real'Image (A.D),
         when Sgl  => Real_32'Image (A.S),
         when Int  => Integer'Image (A.I),
         when Unc  => Real'Image (A.N) & " +- " & Real'Image (A.Sd));

   function Near (A, B : Real; Limit : Real) return Boolean is (abs (A - B) <= Limit);

   function Agree (A, B : Answer) return Boolean is
   begin
      if A.Kind /= B.Kind then
         return False;
      end if;
      case A.Kind is
         when None => return False;
         when Dbl  => return Near (A.D, B.D, Rust_Limit);
         when Sgl  => return abs (A.S - B.S) <= Form_Limit;
         when Int  => return A.I = B.I;
         when Unc  => return Near (A.N, B.N, Rust_Limit) and then Near (A.Sd, B.Sd, Rust_Limit);
      end case;
   end Agree;

   function Ends_With (Name : String; Ending : String) return Boolean is
     (Name'Length > Ending'Length and then Name (Name'Last - Ending'Length + 1 .. Name'Last) = Ending);

   --  The index of a named getter in Random_Names, or 0.
   function Named_Index (Name : String) return Natural is
   begin
      for K in 1 .. Random_Names.Count loop
         if Random_Names.Name_Text (Random_Names.Name_First (K) .. Random_Names.Name_Last (K)) = Name then
            return K;
         end if;
      end loop;
      return 0;
   end Named_Index;

   function Id (I : Integer) return Constant_Id is (Constant_Id'Val (I));

   function Widen (M : Measured_Number_F32) return Answer is
     (Kind => Unc, N => Real (M.Number), Sd => Real (M.Std_Dev));

   --  The plain function of a base name, at the inputs. Kind None: ada/ has no such function.
   function Plain_Call (Base : String; In_Values : Int_Array) return Answer is
      K : constant Natural := Named_Index (Base);
   begin
      if K > 0 then
         return (Kind => Dbl, D => Random_Names.Plain (K).all);
      elsif Base = "value" then
         return (Kind => Dbl, D => Value (Id (In_Values (1))));
      elsif Base = "uncertainty" then
         return (Kind => Dbl, D => Uncertainty (Id (In_Values (1))));
      elsif Base = "relative_uncertainty" then
         return (Kind => Dbl, D => Relative_Uncertainty (Id (In_Values (1))));
      elsif Base = "is_exact" then
         return (Kind => Int, I => Boolean'Pos (Is_Exact (Id (In_Values (1)))));
      elsif Base = "measured" then
         declare
            M : constant Measured_Number := Measured (Id (In_Values (1)));
         begin
            return (Kind => Unc, N => M.Number, Sd => M.Std_Dev);
         end;
      elsif Base = "value_in" then
         return (Kind => Dbl, D => Value_In (Id (In_Values (1)), In_Values (2)));
      elsif Base = "measured_in" then
         declare
            M : constant Measured_Number := Measured_In (Id (In_Values (1)), In_Values (2));
         begin
            return (Kind => Unc, N => M.Number, Sd => M.Std_Dev);
         end;
      elsif Base = "is_exact_in" then
         return (Kind => Int, I => Boolean'Pos (Is_Exact_In (Id (In_Values (1)), In_Values (2))));
      elsif Base = "change_in_sigma" then
         return (Kind => Dbl, D => Change_In_Sigma (Id (In_Values (1)), In_Values (2), In_Values (3)));
      elsif Base = "codata_year" then
         return (Kind => Int, I => Codata_Year);
      end if;
      return (Kind => None);
   end Plain_Call;

   --  The form of ada/ that the name says (the plain function when it has no ending).
   function Form_Call (Name : String; In_Values : Int_Array) return Answer is
      K : Natural;
   begin
      if Ends_With (Name, "_f32") then
         declare
            Base : constant String := Name (Name'First .. Name'Last - 4);
         begin
            K := Named_Index (Base);
            if K > 0 then
               return (Kind => Sgl, S => Random_Names.Single (K).all);
            elsif Base = "value_in" then
               return (Kind => Sgl, S => Value_In_F32 (Id (In_Values (1)), In_Values (2)));
            elsif Base = "measured_in" then
               return Widen (Measured_In_F32 (Id (In_Values (1)), In_Values (2)));
            elsif Base = "change_in_sigma" then
               return (Kind => Sgl, S => Change_In_Sigma_F32 (Id (In_Values (1)), In_Values (2), In_Values (3)));
            end if;
         end;
      elsif Ends_With (Name, "_u") then
         K := Named_Index (Name (Name'First .. Name'Last - 2));
         if K > 0 then
            declare
               M : constant Measured_Number := Random_Names.Uncertain (K).all;
            begin
               return (Kind => Unc, N => M.Number, Sd => M.Std_Dev);
            end;
         end if;
         return (Kind => None);
      end if;
      return Plain_Call (Name, In_Values);
   end Form_Call;

   --  True when ada/ has the function or the form of the table row.
   function Has_Form (Name : String) return Boolean is
      Base : constant String :=
        (if Ends_With (Name, "_f32") then Name (Name'First .. Name'Last - 4)
         elsif Ends_With (Name, "_u") then Name (Name'First .. Name'Last - 2) else Name);
   begin
      if Named_Index (Base) > 0 then
         return True;
      elsif Ends_With (Name, "_u") then
         return False;
      end if;
      return Base in "value" | "uncertainty" | "relative_uncertainty" | "is_exact" | "measured" | "value_in"
        | "measured_in" | "is_exact_in" | "change_in_sigma" | "codata_year"
        and then (Base = Name or else Base in "value_in" | "measured_in" | "change_in_sigma");
   end Has_Form;

   procedure Report (Name : String; Line : String; Got : Answer; Want : Answer; Against : String) is
   begin
      Failures := Failures + 1;
      Ada.Text_IO.Put_Line ("FAILED: seed " & Seed (1 .. Seed_Len) & " function " & Name & " against " & Against);
      Ada.Text_IO.Put_Line ("  inputs: " & Line);
      Ada.Text_IO.Put_Line ("  ada result: " & Image (Got) & "  " & Against & " result: " & Image (Want));
      Ada.Text_IO.Put_Line ("  repeat with RICEMATH_RANDOM_SEED=" & Seed (1 .. Seed_Len));
   end Report;

   procedure Check_Line (Line : String) is
      Name   : constant String := Field (Line, 1);
      Last   : constant Positive := Field_Count (Line);
      Inputs : Int_Array := [others => 0];
      Want   : constant Answer := Parse (Field (Line, Last));
      Got    : Answer;
   begin
      for K in 2 .. Last - 1 loop
         declare
            Text : constant String := Field (Line, K);
         begin
            exit when K - 1 > Inputs'Last or else Text'Length < 3 or else Text (Text'First) /= 'i';
            Inputs (K - 1) := Integer'Value (Text (Text'First + 2 .. Text'Last));
         end;
      end loop;
      Got := Form_Call (Name, Inputs);
      Cases := Cases + 1;
      if not Agree (Got, Want) then
         Report (Name, Line, Got, Want, "Rust");
      end if;
      if Ends_With (Name, "_f32") then
         declare
            Plain : constant Answer := Plain_Call (Name (Name'First .. Name'Last - 4), Inputs);
            Round : constant Answer :=
              (if Plain.Kind = Dbl then (Kind => Sgl, S => Round_To_F32 (Plain.D))
               else (Kind => Unc, N => Real (Round_To_F32 (Plain.N)), Sd => Real (Round_To_F32 (Plain.Sd))));
         begin
            if not Agree (Got, Round) then
               Report (Name, Line, Got, Round, "plain function rounded");
            end if;
         end;
      elsif Ends_With (Name, "_u") then
         declare
            Plain : constant Answer := Plain_Call (Name (Name'First .. Name'Last - 2), Inputs);
         begin
            if Got.Kind /= Unc or else Plain.Kind /= Dbl or else Got.N /= Plain.D or else not (Got.Sd >= 0.0) then
               Report (Name, Line, Got, Plain, "plain function");
            end if;
         end;
      end if;
   exception
      when E : others =>
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAILED: seed " & Seed (1 .. Seed_Len) & " function " & Name & ": "
                               & Ada.Exceptions.Exception_Message (E));
         Ada.Text_IO.Put_Line ("  inputs: " & Line);
         Ada.Text_IO.Put_Line ("  repeat with RICEMATH_RANDOM_SEED=" & Seed (1 .. Seed_Len));
   end Check_Line;

   procedure Stop (Text : String) is
   begin
      Ada.Text_IO.Put_Line ("random check (ada): " & Text);
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end Stop;

   File : Ada.Text_IO.File_Type;

begin
   if not Ada.Environment_Variables.Exists ("RICEMATH_RANDOM_TABLE") then
      if Required then
         Stop ("RICEMATH_RANDOM_TABLE is not set");
      else
         Ada.Text_IO.Put_Line ("random check (ada): RICEMATH_RANDOM_TABLE is not set; nothing to check");
      end if;
      return;
   end if;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ada.Environment_Variables.Value ("RICEMATH_RANDOM_TABLE"));
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         Stop ("the table cannot be opened");
         return;
   end;
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 7 and then Line (Line'First .. Line'First + 6) = "# seed " then
            Seed_Len := Line'Length - 7;
            Seed (1 .. Seed_Len) := Line (Line'First + 7 .. Line'Last);
         elsif Line'Length > 0 and then Line (Line'First) /= '#' then
            if Has_Form (Field (Line, 1)) then
               Check_Line (Line);
            end if;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   if Seed_Len = 0 then
      Stop ("the table has no seed line");
   elsif Required and then Cases = 0 then
      Stop ("the table has no case for ada/");
   elsif Failures > 0 then
      Stop (Natural'Image (Failures) & " failures of" & Natural'Image (Cases) & " cases, seed " & Seed (1 .. Seed_Len));
   else
      Ada.Text_IO.Put_Line ("random check (ada): seed " & Seed (1 .. Seed_Len) & ":" & Natural'Image (Cases) & " cases agree");
   end if;
end Random_Check;
