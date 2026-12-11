# 0003 — Physical constants

Status: Accepted

## Context
Results must be physically correct and reproducible. Constants must come from one recognised
source, with uncertainties, and must be easy to update.

## Decision
- All fundamental constants come from **CODATA 2022** (NIST), in `nuc_core::constants`.
- Constants that are exact in the SI (c, h, e, k) are exact; derived values (ħc, e²/4πε₀) are
  computed from them in code, not typed in.
- Every constant with an uncertainty has a companion `*_UNC` constant (standard uncertainty).
- Particle masses are **bare** (nuclear) masses. Atomic masses come from mass evaluations (AME)
  through data sources; the conversion must account for electron masses and binding energies.
- Tests check the constants against independent relations: mass in u × m_u c² = mass in MeV,
  light-nucleus binding energies against AME2020, the tritium β-decay Q value.

## Consequences
A future CODATA update is one change in one file, and the tests show its effect.
