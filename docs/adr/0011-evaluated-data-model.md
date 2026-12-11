# 0011 — Evaluated-data model outline

Status: Accepted

## Context
The end goal is evaluated nuclear data libraries. ENDF-6 is needed now, GNDS 2.0 later. The code
must not be coupled to a data format (SPEC FR-6, NFR-9).

## Decision
- `nuc-library` holds a format-neutral **evaluated-data model**: what a library contains, not how
  a format stores it. Outline:
  - `Evaluation`: target, projectile, metadata (authors, date, code version, provenance), and
    sections;
  - `Reaction`: an internal `ReactionId` enum (e.g. elastic, (n,γ), (n,2n), (n,n′) to level *k*),
    Q-values, a cross section, and products;
  - `Product`: particle, multiplicity, energy-angle distribution;
  - `Tabulated1D` / `Tabulated2D`: grids, values and an interpolation law per range;
  - resonance parameters (resolved and unresolved), fission data (ν̄, spectra, yields);
  - `Covariance` blocks between any two quantities.
- ENDF MF/MT numbers, GNDS element names and their rules (e.g. which reactions are summed) live
  only in the writers (`nuc-endf6`, `nuc-gnds`). A writer depends on `nuc-library` only.
- Writers implement a `LibraryWriter` trait; each writer has a reader for tests, and must pass a
  round-trip contract test (write → read → equal).
- Summed reactions (total, non-elastic) are computed in `nuc-library` from their parts, so all
  formats get the same sums.

## Consequences
- A new format is a new writer crate; nothing else changes.
- The model is built and checked against both ENDF-6 and GNDS concepts before Phase 6, so that
  GNDS needs no redesign.
