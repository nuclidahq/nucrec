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

## Layout

| Path | Content |
|---|---|
| `crates/nuc-core` | Units, CODATA 2022 constants, elements, nuclides, particles, spin/parity, parameters with uncertainty, model metadata and catalog |
| `crates/nuc-ld` | `LevelDensity` trait, its contract tests, constant-temperature model |
| `crates/nuc-cli` | The `nuclide` command |
| `docs/` | Specification, plan, architecture decision records |

- [Specification](docs/SPEC.md)
- [Delivery plan](docs/PLAN.md)
- [Architecture decisions](docs/adr/README.md)
- [Contributing](CONTRIBUTING.md)

## Licence

MIT. See [LICENSE](LICENSE).
