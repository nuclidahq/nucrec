# 0005 — Testing and coverage

Status: Accepted

## Context
The code must be physically correct, and it must stay correct as it grows.

## Decision
- **Coverage gate: 100 % of lines and 100 % of functions** in all library code, measured with
  `cargo llvm-cov` and enforced in CI. A pull request that lowers coverage fails.
- `main.rs` files are excluded from the measurement. They only connect a library to the process
  (arguments, output stream, exit code) and are tested end-to-end in `tests/`.
- Region coverage is reported but not gated, because the failure branches of test assertions are
  regions that never run when tests pass.
- **Unit tests** for every public function, including every error path.
- **Physics tests** compare results with an *independent* reference: an analytic limit, a
  conservation law or sum rule, or a published value. Each physics test cites its source in a
  comment (author, journal, year, or data set and version).
- Exact floating-point comparison is used only for exactly representable results (stored
  constants, exact unit factors). Other comparisons state the tolerance and why it is right.

## Consequences
Untested code can not be merged. Reviewers check that each physics test has a real, cited reference,
not a value copied from the code under test.
