# 0015 — Numerics crate

Status: Accepted

## Context
The physics crates share mathematics: angular-momentum coupling, special functions (Legendre,
later Coulomb functions), quadrature, ODE solvers and splines (SPEC §6.2, `nuc-numerics`). This
code is hard to get right and easy to test against exact references. It must not depend on
physics types, so that it can be tested and reused alone.

## Decision
- `nuc-numerics` has no dependency on other `nucrec` crates. Inputs and outputs are plain
  numbers; units and physics types stay in the callers.
- Angular momenta are **doubled integers**: `two_j: u32` for 2j and `two_m: i32` for 2m. Half
  integers are then exact, and the arguments map directly to `Spin::two_j()`. This is the
  convention of GSL and WIGXJPF.
- A coupling coefficient whose selection rules fail is exactly `0.0`, not an error: sums over
  quantum numbers rely on it.
- Invalid sizes are made impossible by types where we can (for example `NonZeroUsize` for the
  number of quadrature points), so these functions need no error type.
- Each module documents its accuracy as measured against exact or high-precision references,
  and its tests use that bound.
- No `unsafe` code, as in the rest of the workspace (SPEC NFR-6 allows it here, but nothing
  needs it yet).

## Consequences
- Callers convert `Spin` and `Parity` to doubled integers at the call site.
- The 3j and 6j symbols use Racah's sums, which lose accuracy by cancellation as j grows. The
  measured error is below 10⁻¹³ for j ≤ 30, which covers our use to 30 MeV. If later work needs
  much larger j, change the method (for example to recursion); a test then shows the limit.
