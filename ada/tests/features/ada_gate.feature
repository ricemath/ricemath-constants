Feature: Gate step for Ada
  The script tools/ada_gate.sh is called by tools/gate.sh; tests/ada_replay.rs proves the scenarios.

  Scenario: Gate builds and tests ada
    Given the head
    When tools/gate.sh runs
    Then it builds ada/ with all warnings as errors, runs the tests, and its last line is GATE GREEN

  Scenario: Missing tool stops the gate
    Given a tool of the gate that is not installed
    When tools/gate.sh runs
    Then it stops, names the missing tool and does not skip the step

  Scenario: Gate is green at the end
    Given the head
    When tools/gate.sh runs
    Then it exits 0 and its last line is GATE GREEN
