# nucrec

nucrec is a nuclear reaction code, written in Rust with Python bindings. Its end goal is to make
complete, evaluated nuclear data libraries (ENDF-6 first, GNDS 2.0 later) from nuclear reaction
models, with uncertainties.

Status: Phase 0 (foundations). See the [delivery plan](PLAN.md).

## This site

- **Physics:** one page for each model, with its equations, references, parameters and the
  independent checks in its tests.
- **Project:** the [specification](SPEC.md), the [plan](PLAN.md), the
  [data sources](data-sources.md) and the [architecture decisions](adr/README.md).
- **[API reference](api.md):** generated from the Rust source.

## Quick start

Command line:

```bash
cargo run -p nuc-cli -- info Fe56 Am242m
```

```bash
cargo run -p nuc-cli -- models
```

Python (in a virtual environment with `maturin`):

```bash
maturin develop -m crates/nuc-py/Cargo.toml
```

```python
import nucrec

fe = nucrec.Nuclide("Fe56")
ctm = nucrec.ConstantTemperature(fe, temperature_mev=(1.3, 0.05), e0_mev=0.4, sigma2=9.0)
print(ctm.total(5.0))  # level density at Ex = 5 MeV, in 1/MeV
```

## Licence

MIT.
