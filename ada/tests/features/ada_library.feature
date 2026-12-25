Feature: Ada library of the constants
  The Ada package ricemath_constants has one Ada function for each public function of the Rust crate.
  The Rust test tests/ada_package.rs and the Ada program ada/tests/src/test_library.adb prove each scenario.

  Scenario: Ada package builds clean
    Given each public function of the Rust crate
    When the Ada package is compiled with gprbuild and all warnings as errors
    Then each function has an Ada function with Long_Float and the build has no warning

  Scenario: Invalid input raises one exception
    Given an invalid input to an Ada function
    When the function is called
    Then it raises the one library exception and its message has the kind and the argument name

  Scenario: Model_Epsilon only
    Given the Ada sources
    When they are searched for the text Real'Epsilon
    Then there is no match and Real'Model_Epsilon is used where an epsilon is needed

  Scenario: Manifest and no C code
    Given the Alire manifest in ada/
    When its crate name is read
    Then the name is ricemath_constants and the sources have no C code

  Scenario: Size limits hold
    Given the added files
    When they are counted
    Then there are at most 15 new files, 30 hand-written functions and 1500 added lines
