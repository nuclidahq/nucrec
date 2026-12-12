# Specification: a modern nuclear reaction code (working name "Nuclide")

Status: draft v0.4 — 2026-12-11
Inspiration (not a reference to match): *TALYS-2.2: Simulation of nuclear reactions*, Koning, Hilaire, Goriely (Dec 2025).

---

## 1. Purpose and end goal

**End goal: generate complete, evaluated nuclear data libraries** (TENDL-type) from nuclear reaction
models, for transport, activation and other applications.

To get there, build a nuclear reaction code that:

- starts from physics, with models chosen on current theory, not from compatibility with any existing code;
- has a Rust core that is fast, safe, parallel (threads on a node, MPI across nodes) and testable;
- is easy to use from a **CLI** (first) and from **Python** (bindings);
- has a modular, plug-in model architecture (SOLID);
- has uncertainty quantification (UQ) built in, so libraries come with covariances;
- is **not coupled to any data format** — input data sources and output library formats are plug-ins.

The code must give a **complete answer for all open channels**: cross sections, spectra, angular
distributions, gamma production, residual production, fission observables and recoils, because a
library needs all of them.

TALYS is a useful example of what such a code does. We do not match its results, reuse its
database, read its input files or depend on it in any way.

## 2. Users

Main users are **scientists**: nuclear physicists and data evaluators.

| Use case | Interface |
|---|---|
| Calculate one reaction, inspect all channels | CLI with a short config file; Python for analysis |
| Change a model or parameter and see the effect | CLI flags / config; Python |
| Add a new model | Rust trait (fast) or Python callback (prototype) |
| Calibrate parameters to experimental data, get uncertainties | CLI + Python |
| Produce a library for many nuclides on a cluster | CLI batch mode with MPI |

## 3. Scope

### 3.1 Physics capabilities (v1, neutron sub-library)

| Area | Required |
|---|---|
| Projectile | Neutrons, 10⁻⁵ eV – 200 MeV (thermal + resonance region from parameters, fast region from models) |
| Optical model | Global phenomenological OMP with parameter uncertainties (e.g. KDUQ); dispersive coupled-channel OMP for deformed nuclei and actinides; microscopic OMP (e.g. chiral-EFT based) as an alternative |
| Direct reactions | Coupled channels (rotational, vibrational, vib-rot, asymmetric rotor), DWBA, weak coupling, giant resonances |
| Pre-equilibrium | Two-component exciton model with angular systematics (baseline); multiple pre-equilibrium; quantum multi-step (FKK) later |
| Compound | Hauser–Feshbach with width fluctuation corrections incl. direct-channel coupling (Kawano–Talou–Weidenmüller); multiple emission until flux is depleted; gamma cascade |
| Level densities | Phenomenological (CTM, BFM, GSM + collective enhancement) and microscopic combinatorial HFB (e.g. BSkG3); fit to discrete levels and D0 |
| Gamma strength | SMLO and microscopic QRPA / shell-model strength functions; M1 scissors and upbend; normalisation to ⟨Γγ⟩ |
| Fission | Multi-humped barriers, class II/III states, microscopic fission paths (WKB); fragment yields; ν̄ and prompt fission neutron/gamma spectra (event-by-event decay where possible) |
| Resonance region | Resolved: use evaluated resonance parameters (data input, no R-matrix fitting). Unresolved: average parameters from the models |
| Thermal | Non-threshold reactions at thermal energies |
| Outputs needed for libraries | Exclusive channels, residual and isomer production, discrete and continuum gamma production, energy-angle distributions, recoils, covariances |

### 3.2 Later (v1.x and v2)

- Other projectiles: p, d, t, ³He, α, γ sub-libraries; "populated initial nucleus" input.
- Applications: astrophysical rates and MACS, isotope production yields.
- Monte Carlo Hauser–Feshbach for all channels; FKK pre-equilibrium; ADWA for (d,p).
- 200 MeV – 1 GeV physics; heavy ions.
- GNDS 2.0 writer (design for it now; see §7).

### 3.3 Out of scope

- R-matrix resonance fitting (SAMMY / CONRAD domain).
- Structure of very light nuclei (A < ~12).
- Nuclear data processing (NJOY / FRENDY domain). We write libraries; processing codes use them.

## 4. Functional requirements

- **FR-1 Config.** Typed config file (TOML). The minimum input is short:
  ```toml
  projectile = "n"
  target = "Fe56"
  energies = "default"   # or a list or range
  ```
  All defaults are resolved explicitly and written as a "resolved config" with each run.
- **FR-2 CLI.** One binary with subcommands, e.g.
  `nuclide run`, `nuclide library`, `nuclide sample` (UQ), `nuclide fit`, `nuclide data fetch`,
  `nuclide models` (list available models and parameters). Clear errors and progress output.
- **FR-3 Python API.** Same features as the CLI. Results as NumPy arrays with labelled axes and units.
- **FR-4 Parameters.** Every model parameter is a typed object (value, uncertainty, units, source).
  Adjustable globally, per nuclide and energy-dependently.
- **FR-5 Results store.** Each run writes one self-describing results store (HDF5) with full provenance.
  This is the code's own format for raw results, not a library format.
- **FR-6 Library output.** A format-neutral evaluated-data model is built from results; writers convert it
  to a library format. v1: **ENDF-6**. Later: GNDS 2.0.
- **FR-7 Covariances.** Covariances from Monte Carlo sampling of model parameters, optionally
  constrained by experimental data.
- **FR-8 Batch.** Run over many energies, targets and natural elements in one job.
- **FR-9 Diagnostics.** Flux conservation checks at each stage (sum of channels = reaction cross section).

## 5. Non-functional requirements

| ID | Requirement | Target |
|---|---|---|
| NFR-1 | Physics quality | Agreement with experimental data (EXFOR) on a fixed benchmark set; later, integral benchmarks (criticality, shielding) with the produced libraries |
| NFR-2 | Performance | One target, 0–30 MeV, all channels: seconds to a minute on one node. Full neutron library (~2800 nuclides) with covariances: within a day on a mid-size cluster |
| NFR-3 | Scaling | Near-linear scaling with threads (shared memory) and MPI ranks (distributed) |
| NFR-4 | Determinism | Same input and seed → bit-identical results, for any number of threads or MPI ranks |
| NFR-5 | Portability | Linux and macOS; Windows without MPI. Python wheels for x86_64 and arm64 |
| NFR-6 | Safety | No `unsafe` outside the numerics crate; no panics on user input |
| NFR-7 | Tests | 100 % line coverage on all library crates, enforced in CI. Unit tests for every public function. Every physics result is tested against an independent reference (analytic limit, conservation law, sum rule, published value) with the source cited in the test |
| NFR-8 | Docs | CLI reference, Python API docs, one physics page per model with equations and references |
| NFR-9 | Format independence | No physics crate depends on any data or library format |
| NFR-10 | Licence | MIT. Every data source has a recorded licence |

## 6. Architecture

### 6.1 Layers

```
        CLI                         Python API (pyo3)
          \                            /
     ------------- Application layer ----------------
       config resolution, run orchestration,
       scheduling (threads / MPI), UQ drivers
     ------------------------------------------------
     Reaction engine (domain)                       Library layer
     entrance channel -> direct -> pre-eq ->        results -> format-neutral
     compound -> emission network -> observables    evaluated-data model
     ------------------------------------------------      |
     Physics model traits + implementations          Format writers (plug-ins)
     OMP | CC/DWBA | LD | PSF | PreEq | WFC | Fission  ENDF-6 | GNDS (later)
     ------------------------------------------------
     Data access: DataSource trait (plug-ins), cache
     ------------------------------------------------
     Numerics + compute backend (CPU; GPU option kept)
```

Rules:
- Dependencies point downward only.
- The engine knows traits, not concrete models.
- Physics crates never see a file format. Formats live only in data-source adapters and library writers.

### 6.2 Cargo workspace

| Crate | Responsibility |
|---|---|
| `nuc-core` | Units (typed MeV, b, fm), nuclide/particle IDs, grids, `Parameter` (value + uncertainty), errors, constants |
| `nuc-numerics` | Coulomb functions, ODE solvers, angular-momentum algebra, quadrature, splines |
| `nuc-compute` | `ComputeBackend` trait; CPU backend (rayon). No GPU backend in v1; the trait keeps the option open |
| `nuc-data` | `DataSource` traits per quantity (masses, levels, resonances, …); fetch, validate, cache |
| `nuc-data-sources` | Adapters for each external source (one module per source and format) |
| `nuc-omp` | `OpticalPotential` trait + models; spherical scattering solver |
| `nuc-cc` | Coupled-channels solver, DWBA, weak coupling, giant resonances |
| `nuc-ld` | `LevelDensity` trait + models |
| `nuc-gamma` | `StrengthFunction` trait + models; gamma cascade |
| `nuc-preeq` | `Preequilibrium` trait + models |
| `nuc-hf` | Hauser–Feshbach engine; `WidthFluctuation` trait + models |
| `nuc-fission` | Barriers, transmission, class II/III, fragment yields |
| `nuc-engine` | Reaction flow, emission network, population bookkeeping, recoils, exclusive channels |
| `nuc-observables` | Cross sections, spectra, DDX, angular distributions, gamma production, isomers |
| `nuc-resonance` | Resolved resonance reconstruction, URR parameters, thermal values |
| `nuc-uq` | Sampling, emulators, covariances, calibration, sensitivities (automatic differentiation) |
| `nuc-library` | Format-neutral evaluated-data model; assembly from results (grids, interpolation laws, MT-like reaction IDs as an internal enum, not ENDF numbers) |
| `nuc-endf6` | ENDF-6 writer (and reader for tests). Depends on `nuc-library` only |
| `nuc-gnds` | GNDS 2.0 writer (later) |
| `nuc-store` | HDF5 results store |
| `nuc-config` | Typed config, defaults, resolved-config output |
| `nuc-parallel` | Task decomposition, MPI driver (feature flag), work scheduling |
| `nuc-cli` | Command line |
| `nuc-py` | Python bindings |

### 6.3 SOLID in practice

- **S** — one crate, one concern. Models compute; they do not read config, fetch data or write files.
- **O** — new models, data sources and library formats are new types implementing a trait, added to
  a registry. The engine never `match`es on a model or format enum.
- **L** — every implementation of a trait passes the same contract tests (e.g. level density positive and
  increasing with energy; writer round-trips through its reader).
- **I** — small traits: `OpticalPotential` (U(r, E)) is separate from `TransmissionProvider` (T_lj(E));
  `MassSource` separate from `LevelSource`.
- **D** — the engine takes a `ModelSet` and a `DataProvider` built by the application layer. Tests inject mocks.

Core trait sketches:

```rust
pub trait LevelDensity: Send + Sync {
    fn spin_parity(&self, nuc: &Nuclide, ex: Energy, j: Spin, pi: Parity) -> Result<f64>;
    fn parameters(&self) -> &ParameterSet;           // for UQ and provenance
}

pub trait MassSource: Send + Sync {
    fn mass_excess(&self, nuc: &Nuclide) -> Result<Measured<Energy>>; // value + uncertainty + origin
}

pub trait LibraryWriter {
    fn format(&self) -> &'static str;                // "endf6", "gnds2", ...
    fn write(&self, eval: &Evaluation, out: &mut dyn Write) -> Result<()>;
}
```

### 6.4 Data flow

- Immutable inputs (resolved config, `ModelSet`, data) → pure functions → result objects.
- The population of each residual nucleus (bins in Ex, J, π) is an explicit structure passed between
  stages. No global state.
- Expensive intermediates (transmission coefficients, level density grids) are cached in memory per run.

### 6.5 Performance and parallelism

Strategy: **MPI across nodes + threads within a node.** GPU is not part of v1.

Why: library production is a very large number of independent calculations
(nuclides × energies × UQ samples). They scale almost linearly with MPI and threads. One single
calculation is small and irregular (varying channel counts, branching, table lookups, a decay chain
where each nucleus waits for its parents), and it needs `f64`. That is a poor fit for GPUs, and a
GPU backend would be a large cost for a team of 3.

| Level | Typical count | Tool |
|---|---|---|
| Nuclides × projectiles (library production) | 10³–10⁴ | MPI task farm (`rsmpi`), dynamic load balancing |
| UQ samples | 10²–10³ per nuclide | MPI task farm; emulators cut the number of full runs |
| Incident energies | 10²–10³ | Threads (rayon) |
| Compound states (J, π), partial waves, channels | 10²–10⁴ | Threads |
| Radial integration, matrix algebra | inner loops | Cache-friendly layout, SIMD where profiles show it |

- **MPI**: optional cargo feature. Master/worker task farm with dynamic load balancing and
  checkpoint/restart. No fine-grained MPI inside one calculation. Without MPI, the same task list
  runs on one node with threads, or as a cluster job array.
- **Threads**: rayon inside each rank; the number of threads per rank is configurable.
- **Emulators**: the main speed-up for UQ and calibration. Reduced-basis emulators for the
  scattering problem and surrogates for observables replace most full calculations
  (target: 100–1000× fewer full runs).
- **GPU (option, not planned)**: the `ComputeBackend` trait keeps the option open. Revisit only if
  profiling of real workloads finds a slow part that is uniform enough for a GPU.
  Candidates: coupled-channels solves for deformed nuclei and actinides, event-by-event Monte Carlo
  decay, emulator/ML evaluation. It would need data-center GPUs with fast `f64` (e.g. NVIDIA
  A100/H100, AMD MI250/MI300). The CPU path stays the reference.
- Deterministic reductions (fixed ordering) for NFR-4.
- Profile before optimising; keep benchmarks for the hot paths.

### 6.6 Numerics policy

- `f64` everywhere; compensated summation for flux sums.
- Every grid and cut-off (energy bins, radial step, max l, number of channels) is a config value with a
  convergence test.

### 6.7 CLI and Python

- CLI: `clap`; human-readable output plus `--json` for scripts; helpful errors that name the bad key
  and list valid values; `nuclide models` and `nuclide explain <parameter>` for discovery.
- Python: `maturin`, `abi3` wheels; NumPy arrays; optional `xarray` views; `.pyi` type stubs.
  Python can implement a model trait by callback (for prototypes).

## 7. Data

### 7.1 Principles

1. **Physics first.** Use measured data where it exists and is reliable; use theory where it does not.
   Every quantity has a theory fallback (e.g. mass model for unmeasured masses, level-density model
   for missing levels above the cut-off).
2. **Primary sources.** Take data from the original source, not from another code's database.
3. **Download when needed, do not store unless we must.**
   - Fetch only the data a run needs.
   - Keep it in memory for the run.
   - Store on disk only when needed: an optional cache (on by default only for batch jobs, can be off),
     and an offline bundle for clusters with no internet access (`nuclide data fetch --for <job>`).
   - Each record carries source, version, licence and checksum. A run records exactly which data it used.
4. **Format independence.** Each source format is read by one adapter in `nuc-data-sources`.
   The rest of the code sees typed Rust values.

### 7.2 Sources (to confirm in Phase 0)

Access, terms of use and their status for each source: [Data sources](data-sources.md).

| Quantity | Primary source | Theory fallback |
|---|---|---|
| Masses | AME (Atomic Mass Evaluation) | Mass model (e.g. HFB / BSkG tables or a built-in macroscopic–microscopic model) |
| Ground-state properties, half-lives | NUBASE | — |
| Discrete levels, gamma branching | ENSDF (e.g. via IAEA API) | Level-density model above completeness cut-off |
| Deformations | Measured B(E2) compilations; theory tables | HFB / BSkG3 deformations |
| Abundances | IUPAC | — |
| Resonance parameters, thermal values | Evaluated resonance compilations | URR from models |
| Average resonance data (D0, ⟨Γγ⟩) | Compilations (e.g. RIPL-3 where no primary source) | Model systematics |
| Fission barriers | Microscopic calculations (HFB fission paths) | Macroscopic–microscopic model |
| Microscopic LD / PSF tables | Published tables from the authors | Phenomenological models |
| Decay data | ENSDF / NUBASE | — |
| Experimental reaction data (validation, calibration) | EXFOR | — |

## 8. Library production

- `nuc-library` holds an `Evaluation`: target, projectile, reactions (internal reaction IDs), cross
  sections on a union energy grid, energy-angle distributions, gamma production, fission data,
  resonance data, covariances, provenance.
- The `Evaluation` has no format-specific numbers. Mapping to ENDF MF/MT (or GNDS) lives only in the writer.
- v1 writer: ENDF-6 (MF1, 2, 3, 4, 5, 6, 8, 12–15, 33, and fission MF1/MF5 data).
- Checks: produced files pass standard ENDF checking codes and process with NJOY and/or FRENDY.
- GNDS 2.0 later as a second writer — a good test that the evaluated-data model is truly format-neutral.

## 9. Verification and validation

| Level | Method |
|---|---|
| Unit | Analytic limits (Coulomb functions, 3j symbols, Fermi gas formulae, sum rules) |
| Contract | Shared test suite per trait |
| Physics | EXFOR comparisons on a fixed benchmark set (e.g. n+⁵⁶Fe, n+⁹³Nb, n+²⁰⁸Pb, n+²³⁵U, n+²³⁸U, n+²³⁹Pu) |
| Cross-code (optional) | Compare with other published codes where useful for diagnosis; never a pass/fail target |
| Library | ENDF checking codes; NJOY/FRENDY processing; later integral benchmarks (e.g. ICSBEP criticality) |
| Robustness | Dripline-to-dripline sweep and random-input fuzzing: no panic, no NaN, flux conserved |
| Performance | Criterion benchmarks and scaling tests (threads, MPI) in CI or nightly; alarm on > 5 % regressions |

## 10. Decisions

| # | Topic | Decision |
|---|---|---|
| 1 | Data | Download when needed; store only when necessary (optional cache, offline bundle); primary sources; theory fallback |
| 2 | Relation to TALYS | Inspiration only. No matching, no shared database, no input/output compatibility |
| 3 | Library format | ENDF-6 in v1; GNDS 2.0 later; no physics code depends on a format |
| 4 | Team | 3 people, dedicated |
| 5 | Users | Scientists; CLI first, Python bindings |
| 6 | Performance | MPI task farm + threads. Emulators for UQ and calibration. No GPU in v1; revisit after profiling |
| 7 | Licence | MIT |

## 11. Open questions

1. Target hardware: which clusters will you use (cores per node, MPI version, job scheduler)?
2. First library scope: which nuclides matter most (e.g. structural materials, actinides, fusion materials)?
