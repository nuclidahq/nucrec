# 0010 — Compute backend interface

Status: Accepted

## Context
Library production is a large set of independent calculations (targets × energies × samples).
Inside one calculation there is also parallel work (partial waves, energies). See SPEC §6.5. GPUs
are not planned for v1, but the option must stay open.

## Decision
- Two levels of parallelism:
  - **between tasks**: an MPI task farm in `nuc-parallel` (feature flag). Each task is one
    target (or target × sample block). No communication inside a task.
  - **inside a task**: threads with `rayon`, through a `ComputeBackend` trait in `nuc-compute`.
- `ComputeBackend` offers a few batch operations on plain data (map over an index range, ordered
  reduction). Physics code calls the trait, not `rayon` directly.
- Reductions use a fixed order (and compensated summation for flux sums, SPEC §6.6), so results
  are bit-identical for any number of threads or ranks (NFR-4).
- The default back end is CPU (`rayon`). A serial back end is used in tests. A GPU back end is
  only added if the Phase 6 profiling review shows a clear gain.

## Consequences
- Physics code stays free of scheduling and of MPI.
- Tests run on the serial back end and compare with the CPU back end for equality.
