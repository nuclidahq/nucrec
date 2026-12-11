# Notes for Claude

Read `CONTRIBUTING.md`, `docs/SPEC.md`, `docs/PLAN.md` and `docs/adr/` before changing code.

Non-negotiable project rules:
- 100 % line and function coverage (CI gate). Unit tests for every public function and error path.
- Physically correct: each physics test compares with an independent, cited reference. Never copy
  a value from the code under test into its own test.
- Not coupled to TALYS or to any data format. Formats live only in data-source adapters and
  library writers.
- No model identifiers in commits, PRs or code comments.
