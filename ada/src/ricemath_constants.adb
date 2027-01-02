with Ada.Characters.Handling;
with Ricemath_Constants_Aliases;
with Ricemath_Constants_Old;

package body Ricemath_Constants is

   use Ricemath_Constants_Table;
   use type Ricemath_Constants_Aliases.Alias_Kind;

   procedure Fail (Kind : String; Input : String; Rule : String) is
   begin
      raise Constants_Error with Kind & " " & Input & ": " & Rule;
   end Fail;

   function Same (A : String; B : String) return Boolean is
   begin
      return Ada.Characters.Handling.To_Lower (A) = Ada.Characters.Handling.To_Lower (B);
   end Same;

   function Contains (Hay : String; Needle : String) return Boolean is
      H : constant String := Ada.Characters.Handling.To_Lower (Hay);
      N : constant String := Ada.Characters.Handling.To_Lower (Needle);
   begin
      if N'Length = 0 then
         return True;
      end if;
      for I in H'First .. H'Last - N'Length + 1 loop
         if H (I .. I + N'Length - 1) = N then
            return True;
         end if;
      end loop;
      return False;
   end Contains;

   function Value (C : Constant_Id) return Real is (Values (C));

   function Uncertainty (C : Constant_Id) return Real is (Uncertainties (C));

   function Relative_Uncertainty (C : Constant_Id) return Real is
   begin
      if abs Values (C) > 0.0 then
         return Uncertainties (C) / abs Values (C);
      end if;
      return 0.0;
   end Relative_Uncertainty;

   function Unit (C : Constant_Id) return String is (Unit_Text (Unit_First (C) .. Unit_Last (C)));

   function Is_Exact (C : Constant_Id) return Boolean is (Exact (C));

   function Measured (C : Constant_Id) return Measured_Number is
     ((Number => Values (C), Std_Dev => Uncertainties (C)));

   function Name (C : Constant_Id) return String is (Name_Text (Name_First (C) .. Name_Last (C)));

   function Key (C : Constant_Id) return String is (Key_Text (Key_First (C) .. Key_Last (C)));

   --  The constant of an alias of the given kind. Id_Found tells if there is one.
   procedure Alias (Text : String; Kind : Ricemath_Constants_Aliases.Alias_Kind;
                    Id : out Constant_Id; Id_Found : out Boolean) is
   begin
      Id := Constant_Id'First;
      Id_Found := False;
      for Row of Ricemath_Constants_Aliases.Rows loop
         if Row.Kind = Kind
           and then Same (Ricemath_Constants_Aliases.Alias_Text (Row.First .. Row.Last), Text)
         then
            if Id_Found and then Id /= Row.Id then
               Fail ("Ambiguous", "Text",
                     Text & " is " & Key (Id) & " and " & Key (Row.Id));
            end if;
            Id := Row.Id;
            Id_Found := True;
         end if;
      end loop;
   end Alias;

   function Find (Text : String) return Constant_Id is
      Id    : Constant_Id;
      Found : Boolean;
   begin
      for C in Constant_Id loop
         if Same (Key (C), Text) then
            return C;
         end if;
      end loop;
      Alias (Text, Ricemath_Constants_Aliases.Symbol, Id, Found);
      if Found then
         return Id;
      end if;
      for C in Constant_Id loop
         if Same (Name (C), Text) then
            return C;
         end if;
      end loop;
      Alias (Text, Ricemath_Constants_Aliases.Name_Alias, Id, Found);
      if Found then
         return Id;
      end if;
      Fail ("NotFound", "Text", "no constant has this key, symbol or name: " & Text);
      return Id;
   end Find;

   function From_Key (Key_Text : String) return Constant_Id is
   begin
      for C in Constant_Id loop
         if Key (C) = Key_Text then
            return C;
         end if;
      end loop;
      Fail ("NotFound", "Key_Text", "no constant has this key: " & Key_Text);
      return Constant_Id'First;
   end From_Key;

   function Search (Text : String; Found : in out Constant_Array) return Natural is
      N : Natural := 0;

      function Has_Alias (C : Constant_Id) return Boolean is
      begin
         for Row of Ricemath_Constants_Aliases.Rows loop
            if Row.Id = C
              and then Contains (Ricemath_Constants_Aliases.Alias_Text (Row.First .. Row.Last), Text)
            then
               return True;
            end if;
         end loop;
         return False;
      end Has_Alias;
   begin
      for C in Constant_Id loop
         exit when N = Found'Length;
         if Contains (Key (C), Text) or else Contains (Name (C), Text) or else Has_Alias (C) then
            Found (Found'First + N) := C;
            N := N + 1;
         end if;
      end loop;
      return N;
   end Search;

   function List return Constant_Array is
      Result : Constant_Array (1 .. Count);
      I      : Positive := 1;
   begin
      for C in Constant_Id loop
         Result (I) := C;
         if I < Count then
            I := I + 1;
         end if;
      end loop;
      return Result;
   end List;

   --  Value and standard uncertainty of a constant in one adjustment.
   procedure Row (C : Constant_Id; Year : Integer; Input : String; V : out Real; U : out Real) is
      use Ricemath_Constants_Old;

      procedure Scan (T : Old_Table) is
      begin
         for R of T loop
            if R.Id = C then
               V := R.Value;
               U := R.Uncertainty;
               return;
            end if;
         end loop;
         Fail ("OutOfRange", "c", "the constant is not in the adjustment of this year");
      end Scan;
   begin
      V := 0.0;
      U := 0.0;
      case Year is
         when 2010 => Scan (Table_2010);
         when 2014 => Scan (Table_2014);
         when 2022 =>
            V := Values (C);
            U := Uncertainties (C);
         when others =>
            Fail ("OutOfRange", Input, "the library has no adjustment of this year, see Years");
      end case;
   end Row;

   function Value_In (C : Constant_Id; Year : Integer) return Real is
      V, U : Real;
   begin
      Row (C, Year, "Year", V, U);
      return V;
   end Value_In;

   function Measured_In (C : Constant_Id; Year : Integer) return Measured_Number is
      V, U : Real;
   begin
      Row (C, Year, "Year", V, U);
      return (Number => V, Std_Dev => (if U > 0.0 then U else 0.0));
   end Measured_In;

   function Is_Exact_In (C : Constant_Id; Year : Integer) return Boolean is
      V, U : Real;
   begin
      Row (C, Year, "Year", V, U);
      return not (U > 0.0);
   end Is_Exact_In;

   function Change_In_Sigma (C : Constant_Id; From_Year : Integer; To_Year : Integer) return Real is
      V0, U0, V1, U1 : Real;
   begin
      Row (C, From_Year, "From_Year", V0, U0);
      Row (C, To_Year, "To_Year", V1, U1);
      if U0 > 0.0 then
         return (V1 - V0) / U0;
      end if;
      Fail ("OutOfRange", "From_Year", "the constant is exact in that year, so it has no uncertainty to divide by");
      return 0.0;
   end Change_In_Sigma;

   --  Half a unit in the last place above the largest single number: from here on, the rounding
   --  to nearest gives infinity.
   Single_Overflow : constant Real := Real (Real_32'Last) + 2.0 ** 103;

   function Round_To_F32 (Number : Real) return Real_32 is
   begin
      if not (abs Number < Single_Overflow) then
         Fail ("OutOfRange", "Number", "the result is above the range of single precision");
      end if;
      return Real_32 (Number);
   end Round_To_F32;

   function Value_In_F32 (C : Constant_Id; Year : Integer) return Real_32 is
     (Round_To_F32 (Value_In (C, Year)));

   function Measured_In_F32 (C : Constant_Id; Year : Integer) return Measured_Number_F32 is
      M : constant Measured_Number := Measured_In (C, Year);
   begin
      return (Number => Round_To_F32 (M.Number), Std_Dev => Round_To_F32 (M.Std_Dev));
   end Measured_In_F32;

   function Change_In_Sigma_F32 (C : Constant_Id; From_Year : Integer; To_Year : Integer) return Real_32 is
     (Round_To_F32 (Change_In_Sigma (C, From_Year, To_Year)));

end Ricemath_Constants;
