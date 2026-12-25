Feature: Fixture replay of the Ada library
  The program ada/tests/src/replay.adb is run by tools/ada_gate.sh.

  Scenario: Fixtures agree with Rust
    Given the fixtures in tests/data/
    When the replay program runs
    Then each Ada result agrees with the Rust result at the tolerance of the other bindings

  Scenario: Error fixtures agree
    Given a fixture whose expected result is an error
    When the replay program runs it
    Then the Ada call raises the library exception with the same kind and argument name
