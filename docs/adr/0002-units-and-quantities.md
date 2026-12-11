# 0002 — Units and physical quantities

Status: Accepted

## Context
Unit errors (keV vs MeV, mb vs b, fm² vs mb) are a common source of silent errors in nuclear
reaction codes. A full dimensional-analysis library (e.g. `uom`) checks all dimensions at compile
time, but it makes the numerical code verbose, slows compilation and is hard to use from Python.

## Decision
- Each quantity is a newtype around `f64` with **one fixed internal unit**:
  `Energy` in MeV, `Length` in fm, `CrossSection` in mb. More types are added when needed.
- Constructors and accessors name the unit (`Energy::kev(…)`, `CrossSection::as_barn()`).
- Arithmetic is defined only when the result has the same dimension (sum, difference, scaling by
  a number, ratio → `f64`). Products of different dimensions go through explicit `f64` values in
  physics code, with the formula documented.
- These types do not validate NaN/infinity. Validation happens at the boundary (config, data sources).

## Consequences
- Public APIs can not mix units by mistake.
- Inner loops can use plain `f64` after an explicit, documented conversion.
- Python bindings expose plain numbers with the unit in the name or the docs.
