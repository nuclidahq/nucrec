# 0014 — Documentation site

Status: Accepted

## Context
Every model needs a physics page with its equations and references (CONTRIBUTING rule 1). Users
are scientists, who need these pages, the specification and the decisions in one place, next to
the API reference. The documentation must be checked in CI like the code.

## Decision
- The site is an **mdBook** built from `docs/` (`docs/book.toml`, `docs/SUMMARY.md`). The
  existing Markdown files (SPEC, PLAN, ADRs, CONTRIBUTING) are its pages; they are not copied.
- Equations use MathJax (`\\( … \\)` inline, `\\[ … \\]` display).
- Physics pages live in `docs/physics/`, one per model: equations with units, references,
  parameters as in the model catalog, and the independent checks in the tests.
- The Rust API reference (`cargo doc`) is put under `api/` of the built site.
- CI builds the book and the API reference and keeps the result as an artifact. Publishing (for
  example GitHub Pages) is a separate decision of the repository owners.
- mdBook is pinned (0.5.4) in CI, so that a new mdBook release does not change the build.

## Consequences
- A pull request that adds a model also adds its physics page and a line in
  `docs/physics/README.md`; reviewers check this.
- Markdown files in `docs/` must also read well on GitHub, so pages do not use mdBook features
  other than `{{#include}}` and MathJax.
