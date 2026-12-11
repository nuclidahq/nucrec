# 0006 — Nuclide identifiers, spin and parity

Status: Accepted

## Context
Nuclides, particles, spins and parities appear in every part of the code. They must be exact,
cheap to copy and easy to read and write.

## Decision
- `Nuclide` holds Z (1–118), A (≥ Z) and an isomer number (0–9). It is only an identifier;
  masses and levels come from data sources. Text forms: `Fe56`, `Fe-56`, `56Fe`, `Am242m`,
  `Ta180m2` (case ignored on input). `ZA = 1000 Z + A`.
- `Particle` is an enum of the light particles: γ, n, p, d, t, ³He (`h`), α (`a`), with charge,
  mass number, spin, intrinsic parity and CODATA bare mass.
- `Spin` stores 2J as an unsigned integer, so half-integer spins and coupling rules are exact.
- `Parity` is `Plus` or `Minus`, with multiplication and (−1)^l.

## Consequences
No floating-point spins in the code. Library formats map these types to their own conventions
only in their writers.
