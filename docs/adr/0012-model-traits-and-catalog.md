# 0012 — Physics model traits, contract tests and the model catalog

Status: Accepted

## Context
Many physics models must be interchangeable (SPEC §6.3): the engine must work with any level
density, optical potential or strength function, and new models must not need changes in the
engine (open/closed principle). Users must be able to list models and their parameters.

## Decision
- Each physics role is a small trait in its own crate (`LevelDensity` in `nuc-ld`, later
  `OpticalPotential` in `nuc-omp`, `StrengthFunction` in `nuc-gamma`, …). Each trait has
  `nuc_core::Model` as super-trait and is `Send + Sync`.
- `Model` gives the static `ModelInfo` (kind, id, name, reference, parameter specs) and the
  instance's `ParameterSet` (ADR 0007).
- A model instance is built for one nuclide with all its parameters, and is immutable.
  Physics methods take typed quantities (ADR 0002) and return plain `f64` values in the unit the
  trait documents.
- **Contract tests**: each trait crate has a `contract` module with a `check` function that tests
  physical laws every implementation must obey (for level densities: zero below the ground state,
  non-negative, non-decreasing, correct spin kind, spin-parity sum rule). It is compiled for the
  crate's own tests, and for other crates with the feature `contract`. The contract has its own
  tests with faulty models, to show that each check finds its fault.
- **Catalog**: each model crate lists its models in a `MODELS` slice. The application layer joins
  them in a `nuc_core::Catalog`, which checks that ids are unique. `nuclide models` shows it.
  The engine never matches on a concrete model type.
- Parameter-set errors (missing, unknown, wrong unit, out of range) use the shared `CoreError`
  variants, so that all models report them the same way.

## Consequences
- Adding a model: implement the trait, pass the contract, add it to `MODELS`.
- The concrete physics traits beyond `LevelDensity` are defined in the phase that builds their
  first real model (PLAN), so that the interface follows real needs.
