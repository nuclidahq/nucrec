# 0008 — Configuration format

Status: Accepted

## Context
Users are scientists who write input by hand (SPEC FR-1). The input must be short for simple
runs, complete for expert runs, and reproducible.

## Decision
- Input is **TOML**, read with `serde` into typed structs in `nuc-config`. Physics crates never
  read config; they get model objects and values.
- Unknown keys are errors (`deny_unknown_fields`). The message names the key and lists the valid
  keys (ADR 0004).
- The minimum input is projectile, target and energies. Every other value has a default.
- Each run writes a **resolved config**: the full input with every default made explicit, the
  model ids and parameter sets, the code version and the data source versions. Running the
  resolved config again gives the same results (NFR-4).
- Models are chosen by id from the model catalog (ADR 0012); their parameters use the names and
  units in `ModelInfo`. Values may be global, per nuclide, or energy-dependent.
- Each config file has a `schema` version number. Old versions are converted or refused with a
  clear message.

## Consequences
- Typos are found before a run starts.
- `nuclide models` shows the valid ids and parameter names for the config.
- JSON can be accepted later with the same structs (serde), e.g. from Python.
