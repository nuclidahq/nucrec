# nucrec

A modern nuclear reaction code, written in Rust with Python bindings. The end goal is to produce
complete, evaluated nuclear data libraries (ENDF-6 first, GNDS 2.0 later) from nuclear reaction models.

Status: Phase 0 (foundations).

## Quick start

```bash
cargo run -p nuc-cli -- info Fe56 Am242m
```

```bash
cargo run -p nuc-cli -- particles --json
```

```bash
cargo run -p nuc-cli -- models
```

Python (needs a virtual environment with `maturin`):

```bash
maturin develop -m crates/nuc-py/Cargo.toml
```

```python
import nucrec

fe = nucrec.Nuclide("Fe56")
ctm = nucrec.ConstantTemperature(fe, temperature_mev=(1.3, 0.05), e0_mev=0.4, sigma2=9.0)
print(ctm.total(5.0))  # level density at Ex = 5 MeV, in 1/MeV
```

## Layout

| Path | Content |
|---|---|
| `crates/nuc-core` | Units, CODATA 2022 constants, elements, nuclides, particles, spin/parity, parameters with uncertainty, model metadata and catalog |
| `crates/nuc-numerics` | Wigner 3j/6j, Clebsch–Gordan and Racah coefficients, Legendre polynomials, Gauss–Legendre quadrature, Coulomb functions and phases, adaptive ODE integration |
| `crates/nuc-ld` | `LevelDensity` trait, its contract tests, constant-temperature model |
| `crates/nuc-cli` | The `nuclide` command |
| `crates/nuc-py` | Python package `nucrec` (PyO3, maturin) |
| `scripts/` | Development tools (Python-binding coverage gate, docs link check) |
| `docs/` | Documentation site (mdBook): physics pages, specification, plan, data sources, architecture decision records |

- [Specification](docs/SPEC.md)
- [Delivery plan](docs/PLAN.md)
- [Physics models](docs/physics/README.md)
- [Data sources](docs/data-sources.md)
- [Architecture decisions](docs/adr/README.md)
- [Contributing](CONTRIBUTING.md)

## Licence

MIT. See [LICENSE](LICENSE).
