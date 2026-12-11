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
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
cargo test --workspace
```

```bash
cargo llvm-cov --workspace --ignore-filename-regex 'main\.rs$' --fail-under-lines 100 --fail-under-functions 100
```
