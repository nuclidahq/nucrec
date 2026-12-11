# Delivery plan

Companion to `SPEC.md`. Team: **3 dedicated people**. Durations are estimates; review them at the
end of Phase 0.

Principles:

- **Vertical slices.** Each phase ends with a full run that gives validated numbers for a real reaction.
- **End-to-end early.** The first ENDF-6 file comes out at about month 14, not at the end. This proves
  the whole path (models → evaluated-data model → writer → processing code) early.
- **Physics first.** Validate against experimental data (EXFOR). Other codes are diagnostic tools only.
- **UQ from day 1.** Every parameter has a value and an uncertainty, so covariances need no redesign.
- **Performance by measurement.** Threads from day 1; MPI task farm when batch jobs start;
  emulators for UQ. No GPU work in v1; decide after profiling real workloads.
- **Quality gate.** 100 % line coverage in CI; every physics test cites its reference value or law.
- **Format-free core.** Data formats only in data-source adapters; library formats only in writers.

## Team roles

| Role | Main work |
|---|---|
| A — Physics lead | Model choice, physics docs, EXFOR validation, review of every model |
| B — Numerics / HPC lead | Numerics, scattering and coupled-channels solvers, emulators, profiling and optimisation |
| C — Engineer (Rust + Python) | Data sources, CLI, Python API, results store, ENDF-6 writer, MPI task farm, CI |

B owns the coupled-channels solver as a parallel track from month 4 (largest technical risk).

---

## Phase 0 — Foundations (months 0–1.5)

- Confirm data sources and their terms (SPEC §7.2); select the EXFOR benchmark set.
- Cargo workspace, CI (fmt, clippy, tests, coverage, benchmarks), maturin build, docs site.
- ADRs: units, `Parameter` type, config format, results store, error strategy, compute-backend
  interface, evaluated-data model outline.
- Core traits + contract tests.
- CLI skeleton (`nuclide --help`, `nuclide models`).

**Exit:** CI green; traits and ADRs reviewed by A.

## Phase 1 — Numerics and data (months 1.5–4)

- Coulomb functions, ODE solvers, angular-momentum algebra, quadrature, splines.
- `DataSource` traits; adapters for AME, NUBASE, ENSDF levels, abundances; fetch on demand,
  in-memory use, optional cache, provenance per record; `nuclide data fetch`.
- Theory fallbacks: mass model, Q-values, separation energies, kinematics.

**Exit:** masses and Q-values for all nuclides from primary sources with fallback; numerics pass analytic tests.

## Phase 2 — Spherical optical model (months 4–6)

- Global OMP with uncertainties (e.g. KDUQ); scattering solver → transmission coefficients,
  σ_tot, σ_el, σ_R, elastic dσ/dΩ.
- `nuclide run` gives first results; Python API v0.
- **CC track starts (B).**

**Exit (slice 1):** n+⁵⁶Fe, n+²⁰⁸Pb total and elastic vs EXFOR.

## Phase 3 — Binary compound reactions (months 6–9)

- Level densities (phenomenological + microscopic tables), strength functions (SMLO + one microscopic).
- Hauser–Feshbach binary decay; width fluctuation corrections.
- (n,n'), (n,γ), (n,p), (n,α) to discrete levels and continuum.

**Exit (slice 2):** n+⁵⁶Fe, 1 keV–5 MeV, all binary channels vs EXFOR.

## Phase 4 — Full chain to 30 MeV (months 9–13)

- Multiple-emission network, gamma cascade.
- Exciton pre-equilibrium + angular systematics; multiple pre-equilibrium.
- Exclusive channels, residual and isomer production, spectra, DDX, recoils.
- HDF5 results store.
- UQ v1: Monte Carlo parameter sampling (`nuclide sample`).

**Exit (slice 3):** n+⁵⁶Fe, n+⁹³Nb, n+²⁰⁸Pb at 0–30 MeV, all channels, with uncertainty bands.

## Phase 5 — Coupled channels and DWBA (CC track, months 4–15)

- Rotational, vibrational, vib-rot, asymmetric rotor; DWBA; weak coupling; giant resonances.
- Dispersive coupled-channel OMP.

**Exit:** ²³⁸U, ¹⁶⁵Ho, ⁵⁶Fe vs EXFOR.

## Phase 6 — First library file (months 13–16)

- `nuc-library`: format-neutral evaluated-data model; assembly from results (union grid,
  interpolation, energy-angle distributions, gamma production).
- `nuc-endf6`: writer + reader (for round-trip tests).
- Resolved resonance parameters (data input) + reconstruction; thermal values.
- `nuclide library` command.
- MPI task farm v1 (master/worker, dynamic load balancing); same task list runs with threads only.
- **Performance review:** profile the full chain (incl. coupled channels) on real workloads.
  Optimise the hot paths on CPU. Record in an ADR whether a GPU backend is worth it.

**Exit (slice 4): first ENDF-6 file for n+⁵⁶Fe** that passes ENDF checking codes and processes with
NJOY or FRENDY. **Main milestone (≈ month 16).**

## Phase 7 — Fission (months 16–21)

- Barriers, transmission (Hill–Wheeler, WKB on microscopic paths), class II/III states.
- Fragment yields; ν̄ and prompt fission neutron/gamma spectra (event-by-event decay).
- ENDF-6 fission data.

**Exit:** n+²³⁵U, n+²³⁸U, n+²³⁹Pu libraries; fission and capture vs EXFOR.

## Phase 8 — Neutron library v1.0 (months 21–28)

- Emulators (reduced-basis for the scattering problem, surrogates for observables) to cut UQ cost.
- Covariances (MF33) from sampling with emulators, optionally constrained by EXFOR.
- Unresolved resonance parameters from models.
- MPI task farm at scale: checkpoint/restart, scaling tests; offline data bundle for clusters.
- Robustness sweep over all nuclides; fix failures.
- Produce the full neutron library; first integral benchmark checks (e.g. ICSBEP criticality cases).

**Exit: v1.0 code + neutron library (≈ month 28).**

## Phase 9 — After v1

In order (adjust by user needs):

1. GNDS 2.0 writer.
2. Proton, deuteron, alpha, photon sub-libraries; activation data.
3. Bayesian calibration to EXFOR (on the Phase 8 emulators); automatic-differentiation sensitivities.
4. GPU backend, only if the Phase 6 review found a suitable hot path.
5. Monte Carlo Hauser–Feshbach for all channels.
6. FKK quantum pre-equilibrium; ADWA for (d,p).
7. Astrophysical rates, isotope production.
8. 200 MeV – 1 GeV physics; heavy ions.

## Cross-cutting (every phase)

- Each model: physics doc page, contract tests, EXFOR comparison plot in the docs.
- Benchmarks and scaling tests (threads; MPI from Phase 6) every night.
- CLI examples and Python notebooks run in CI.
- External review by a nuclear-data evaluator every 6 months.

## Main risks

| Risk | Effect | Mitigation |
|---|---|---|
| Coupled-channels solver is hard | Blocks deformed nuclei and actinides | Parallel track from month 4; dedicated owner |
| Team of 3 for a large scope | v1 slips | Neutron library only in v1; other projectiles after v1 |
| One physicist | Physics errors; single point of failure | External reviewer; physics docs before code |
| Single-target runs too slow (e.g. CC for actinides) | Library and UQ jobs take too long | Profile in Phase 6; CPU optimisation first; emulators; GPU only if the review shows a clear gain |
| Primary data is missing or has gaps | Wrong or missing inputs | Theory fallback for every quantity; data-quality checks |
| Data source terms or online availability change | Runs fail | Source adapters are plug-ins; offline bundle; record data versions |
| ENDF-6 details leak into the core | Hard to add GNDS | Mapping only in the writer; round-trip tests; GNDS writer as a check after v1 |

## First 4 weeks

1. Week 1: Select benchmark reactions; list data sources and their access and terms.
2. Week 2: Repo, CI, workspace skeleton, CLI skeleton.
3. Week 3: Core traits + contract tests; `Parameter` type with uncertainty.
4. Week 4: Coulomb functions + ODE solver; AME mass adapter with on-demand fetch.
