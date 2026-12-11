# 0009 — Results store

Status: Accepted

## Context
A run makes many arrays: cross sections, spectra, angular distributions, populations, for many
energies and samples (SPEC FR-5). They must be self-describing, fast to read from Python, and
separate from any library format (ENDF-6, GNDS).

## Decision
- Results go to one **HDF5** file per run, written only by `nuc-store`. Physics crates return
  plain result objects and never see the store.
- Layout: groups per reaction channel and quantity; datasets with unit and axis attributes; a
  `/provenance` group with the resolved config (ADR 0008), code version, data source versions,
  seed and host information.
- The store is the input of the library layer (`nuc-library`). Library writers never read the
  physics results directly.
- MPI runs write one store per task and merge them in one step, so no parallel HDF5 is needed.
- The Rust binding is chosen in Phase 2 when the store is built. Candidates: `hdf5-metno`
  (maintained fork of `hdf5`). If a binding is not good enough on a platform, the `ResultsStore`
  trait allows another back end (e.g. Zarr or NetCDF) without changes elsewhere.

## Consequences
- HDF5 is a build dependency of `nuc-store` and `nuc-cli` only, behind a cargo feature so that the
  core crates build without it.
- Python reads results with `h5py` or `xarray`, with no special code.
