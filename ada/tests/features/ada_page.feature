Feature: User page of the Ada library
  tests/ada_page.rs proves the scenarios.

  Scenario: Page has all sections
    Given the page ada/README.md
    When its headings are read
    Then it has what the library does, install, one complete example with output, how to read an error, the functions and the release notes

  Scenario: Example output is real
    Given the complete example on the page
    When a test compiles and runs it
    Then its output equals the output shown on the page

  Scenario: Every function is described
    Given each public function of the Rust crate that the Ada library has
    When the page is read
    Then the page lists it with its inputs, units and result

  Scenario: Page is for users only
    Given the page text
    When it is searched for words about work on the repository
    Then there is no match

  Scenario: Error reading matches the library
    Given an invalid input
    When the page section on errors is read
    Then it shows the kind and the argument name in an error message that equals the real message
