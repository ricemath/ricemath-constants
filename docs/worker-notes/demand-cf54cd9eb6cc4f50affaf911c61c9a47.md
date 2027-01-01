The active request is to correct the reported FURB109 finding in the Blood package oracle.
I will preserve the existing port and replace the membership list with a tuple.
I will run focused checks of the changed oracle and report any verification limits.
Replaced the iteration list with a tuple; Refurb, Ruff, oracle fixture stability, and Blood gate self-test pass. The mw-test wrapper supplied unsupported --collect-only to Cargo; focused Rust tests are being run directly with offline locked Cargo instead.
Finished: all nine focused Rust tests pass, along with Refurb, Ruff, fixture stability, gate scope, Blood gate self-test, and diff whitespace checks. The requested post-check correction is complete; workspace-wide tests and the full native Blood replay/gate were not rerun for this tuple-only change.
