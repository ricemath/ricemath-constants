Feature: Coverage of the Rust functions
  The Rust test tests/ada_replay.rs proves each scenario.

  Scenario: Every public function is covered
    Given each public function of the Rust crate
    When the coverage test runs
    Then the Ada library has it or the page ada/README.md names the reason

  Scenario: Missing function fails the test
    Given a public Rust function that the Ada library lacks and the page does not explain
    When the coverage test runs
    Then it fails and names the function
