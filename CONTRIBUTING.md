# Contributing

## Rules

1. **Physics first.** Every model has a physics page with equations and references. Every
   physics result is tested against an independent reference (analytic limit, conservation law,
   sum rule or published value), and the test cites its source.
2. **100 % coverage.** Lines and functions, enforced in CI (see `docs/adr/0005-testing-and-coverage.md`).
   Test every public function and every error path.
3. **SOLID, small crates.** One concern per crate. The engine depends on traits, not concrete
   models. Physics crates know nothing about file formats.
4. **No panics on user input.** Typed errors with clear messages (`docs/adr/0004-error-handling.md`).
5. **Record decisions** as ADRs in `docs/adr/`.

## Checks to run before a pull request

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

```bash
cargo test --workspace
```

```bash
cargo bench --workspace --benches -- --test
```

Python bindings, in a virtual environment with `maturin` and `pytest`:

```bash
maturin develop -m crates/nuc-py/Cargo.toml && pytest crates/nuc-py/tests
```

Coverage of Rust and Python tests together (as in CI, `.github/workflows/ci.yml`):

```bash
source <(cargo llvm-cov show-env --export-prefix)
cargo llvm-cov clean --workspace
cargo test --workspace
maturin develop -m crates/nuc-py/Cargo.toml
pytest crates/nuc-py/tests
cargo llvm-cov report --ignore-filename-regex '(main\.rs|nuc-py/)' --fail-under-lines 100 --fail-under-functions 100
cargo llvm-cov report --ignore-filename-regex 'main\.rs$' --lcov --output-path lcov.info
python scripts/check_py_coverage.py lcov.info crates/nuc-py/src
```

Documentation site (needs `mdbook` 0.5.4, see ADR 0014):

```bash
cargo doc --workspace --no-deps && mdbook build docs
```

```bash
mkdir -p target/book/api && cp -r target/doc/. target/book/api/ && python scripts/check_book_links.py target/book
```

A new model also needs its physics page in `docs/physics/` and a line in `docs/physics/README.md`.
