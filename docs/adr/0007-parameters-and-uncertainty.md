# 0007 — Parameters and uncertainty propagation

Status: Accepted

## Context
Libraries need covariances (SPEC FR-7). Model parameters must carry uncertainties from day 1, so
that uncertainty quantification (UQ) needs no redesign later. Results must be reproducible for any
number of threads or MPI ranks (NFR-4).

## Decision
- A parameter value is an `Uncertain`: a central value and one standard deviation. A `Parameter`
  adds a name, a unit and a source (reference, data set or fit).
- Each model instance is built from a `ParameterSet` (unique names, fixed order) and never changes
  it. Models compute with the central values.
- Uncertainties are propagated by **sampling**, not by first-order algebra on `Uncertain`:
  a sampler makes a new `ParameterSet` per sample and builds a new model from it
  (`from_parameters`). This handles non-linear models and correlated parameters the same way.
- Correlations between parameters are given as a covariance (or correlation) matrix next to the
  `ParameterSet`, owned by the UQ layer (`nuc-uq`), not by `Uncertain`.
- Parameters that must be positive (temperatures, widths, σ²) are sampled from a log-normal
  distribution with the given mean and standard deviation; others from a normal distribution,
  unless the parameter source says otherwise.
- Random numbers come from a counter-based generator keyed by (run seed, sample index), so a
  sample does not depend on which thread or rank computes it.
- Sensitivities (derivatives) come later from automatic differentiation or emulators (`nuc-uq`).

## Consequences
- Every model has a `from_parameters` constructor and checks its set against its `ModelInfo`.
- A run without UQ is the special case "one sample at the central values".
- `Uncertain` stays small and simple; it has no arithmetic.
