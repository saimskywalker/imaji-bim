# Changelog

The crate is not published to crates.io and has no release or tag yet.
Versions here are the `version` in `Cargo.toml` on `main`.

## 0.1.1

The public API is unchanged: `Outcome`, `Finding` and `Report` keep their
names, fields, methods and paths (`imaji_bim::Report`). Internally, the three
types moved from `src/lib.rs` to `src/report.rs`; `src/lib.rs` now holds the
crate documentation and re-exports them.

### Added

- `tests/architecture.rs` fails the build if code under `src/` reads files,
  opens a network connection, starts a process or a thread, reads
  environment variables or the clock, or prints. It also fixes the order of
  the modules, so a module cannot use one listed after it. `src/bin/` is not
  scanned, for a future command line.
- `examples/report.rs`, the example from the README. CI compiles it, so the
  README cannot drift from the API.

### Fixed

- The crate documentation said "the rule interface" was in place. There is
  no rule interface yet; it now lists what exists.

### Security and privacy

- The `PR rules` workflow printed file names and added lines from a pull
  request as they were. A file named `::error title=...::a.rs` was run as a
  GitHub Actions workflow command, so a pull request could add fake
  annotations to its own check or hide log output. They are now printed
  with workflow commands stopped. `tests/pr_rules.rs` keeps it that way.
- In the same step, when more than one `clippy.toml` or `rustfmt.toml`
  changed, only the last was marked "is changed". Each one is now.
- `include` in `Cargo.toml` limits the package to the source, the example,
  README, CHANGELOG and licence. Before, it also carried `.github/` and the
  community files, and it would have carried any test fixture, including
  IFC models added for #4.

### Docs

- README rewritten: what exists today, a roadmap with the status of each
  piece, what the library reads and sends, and how to contribute.
- AGENTS.md and CONTRIBUTING.md describe the module layout and the
  architecture test. SECURITY.md says what the library reads and sends.
- This changelog.

## 0.1.0

The scaffolding: `Outcome` with `Pass`, `Fail` and `NotEvaluated`, `Finding`
and `Report` with `failures()`, `not_evaluated()` and `is_clean()`. Never
published or tagged.
