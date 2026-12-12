# API reference (Rust)

The Rust API documentation is generated from the source code with `cargo doc`. On the published
site it is under `api/`:

- [nuc_core](api/nuc_core/index.html): units, constants, elements, nuclides, particles, spin and
  parity, parameters, model metadata and catalog.
- [nuc_numerics](api/nuc_numerics/index.html): angular-momentum coupling coefficients, Legendre
  polynomials, Gauss–Legendre quadrature, Coulomb wave functions and phase shifts, and adaptive
  ODE integration.
- [nuc_ld](api/nuc_ld/index.html): the `LevelDensity` trait, its contract tests and the
  level density models.
- [nuc_cli](api/nuc_cli/index.html): the `nuclide` command.

To build it locally:

```bash
cargo doc --workspace --no-deps --open
```

The Python API is described by the type stubs in `crates/nuc-py/python/nucrec/_nucrec.pyi`.
