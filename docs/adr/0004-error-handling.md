# 0004 — Error handling

Status: Accepted

## Context
Users are scientists who write input by hand. Errors must say what is wrong and how to correct it.
Library crates must not crash the program on bad input.

## Decision
- Each library crate has its own error enum, made with `thiserror`. Messages name the bad value
  and, where useful, give valid examples.
- Library code does not panic on user input. `expect` is allowed only where a failure is
  impossible by construction, with a comment that says why.
- The CLI maps errors to exit codes: 0 success (incl. help/version), 1 bad input or runtime
  error, 2 bad command line.

## Consequences
Errors are typed and testable. Each error variant has a test of its message.
