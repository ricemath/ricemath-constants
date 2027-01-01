I will inspect the required repository rules and existing Blood lookup implementation.
I will port only the first named group and preserve Rust behavior and replay parity.
I will use native Blood tests and focused repository checks, without running the whole gate.

The merged named implementation and replay are present; I am checking the legacy isolation assertion before the authorized correction.

Confirmed the failing isolation test and changed only its authorized assertion; all other native restrictions remain in force.

The focused wrapper repeated Cargo flags; rerunning it with only the named test path. Blood source and oracle checks passed; fresh native compilation is running.

Fresh Blood check, all 35 native tests, lint, and build passed; the Rust reference example passed all three tests. The wrapper needs --full to avoid pytest collection for Rust.
