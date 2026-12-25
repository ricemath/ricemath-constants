Feature: Generator of the Ada tables
  The generator tools/gen_ada.py writes the Ada table files from spec/ and src/named.rs.

  Scenario: Generator output is stable
    Given the files in spec/
    When the generator in tools/ runs twice
    Then it writes the same Ada table files both times
