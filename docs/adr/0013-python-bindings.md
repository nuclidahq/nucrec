# 0013 — Python bindings

Status: Accepted

## Context
Scientists use Python (SPEC FR-3, §6.7). The bindings must give the same features as the CLI,
stay thin so that the physics is tested once in Rust, and keep the 100 % coverage rule
(ADR 0005).

## Decision
- The `nuc-py` crate builds the Python package `nucrec` with **PyO3** and **maturin**, as
  `abi3` wheels for Python ≥ 3.10 (one wheel per platform for all Python versions).
- Layout: the native module is `nucrec._nucrec`; `crates/nuc-py/python/nucrec/` holds the Python
  package (`__init__.py`, type stubs `_nucrec.pyi`, `py.typed`).
- Bindings are thin: they convert values, call the Rust crates and map `CoreError` to
  `ValueError`. They hold no physics. Quantities are plain floats with the unit in the argument
  or key name (`ex_mev`, `mass_mev`), as in ADR 0002. An uncertain value is a float or a
  `(value, std_dev)` pair.
- NumPy arrays come when the first array results (cross sections, spectra) exist (Phase 2).
- **Tests and coverage.** `nuc-py` has no Rust tests (`test = false`); it is tested from Python
  (`crates/nuc-py/tests`, pytest). Coverage is measured in one instrumented build: `cargo test`,
  then `maturin develop` and `pytest`, then one report. The bindings must reach 100 % of lines
  and functions, except for the wrapper functions that PyO3's `#[pyclass]` and `#[pymethods]`
  macros generate (names with `__pymethod_`) and never call for frozen classes, and lines where
  only such wrappers start; `scripts/check_py_coverage.py` applies this one exception. All other crates keep the plain `cargo llvm-cov` gate.

## Consequences
- CI builds and tests the package on Linux and macOS.
- The exception is narrow: it removes only macro-generated code. A binding function that no
  Python test calls still fails the gate.
