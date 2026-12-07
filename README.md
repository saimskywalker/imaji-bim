# imaji-bim

**Rule checks for openBIM models against Indonesian SNI requirements, where
a check that could not run is never counted as a pass.**

A Rust library in incubation. Today it holds only the report types: a
three-state `Outcome`, a `Finding` per rule and element, and a `Report` that
keeps failures and unevaluated checks apart. **It cannot read an IFC file
yet, and it has no rules yet.** The reader is [#1](https://github.com/saimskywalker/imaji-bim/issues/1)
and the first rules are [#2](https://github.com/saimskywalker/imaji-bim/issues/2).
Nothing is published to crates.io.

[![CI](https://github.com/saimskywalker/imaji-bim/actions/workflows/ci.yml/badge.svg)](https://github.com/saimskywalker/imaji-bim/actions/workflows/ci.yml)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/saimskywalker/imaji-bim/blob/main/LICENSE-MIT)
[![Rust](https://img.shields.io/badge/rust-%E2%89%A5%201.75-orange?logo=rust)](https://github.com/saimskywalker/imaji-bim/blob/main/Cargo.toml)
![status: incubating](https://img.shields.io/badge/status-incubating-orange)
![crates.io: not published](https://img.shields.io/badge/crates.io-not%20published-lightgrey)

![I/O: none](https://img.shields.io/badge/I%2FO-none-success)
![unsafe: forbidden](https://img.shields.io/badge/unsafe-forbidden-success)
![dependencies: none](https://img.shields.io/badge/dependencies-none-success)

[Status](#status) · [Install](#install) · [What it does](#what-it-does) · [Your data](#your-data) · [Contributing](#contributing)

## Status

| Piece | Issue | Status |
|---|:---:|:---:|
| Report types: `Outcome`, `Finding`, `Report` | | ![available](https://img.shields.io/badge/-available-2da44e) |
| IFC reader for STEP (`.ifc`) files | [#1](https://github.com/saimskywalker/imaji-bim/issues/1) | ![not started](https://img.shields.io/badge/-not%20started-lightgrey) |
| The first five rules, property-based | [#2](https://github.com/saimskywalker/imaji-bim/issues/2) | ![not started](https://img.shields.io/badge/-not%20started-lightgrey) |
| Terminal, HTML and JSON reports, exit codes | [#3](https://github.com/saimskywalker/imaji-bim/issues/3) | ![not started](https://img.shields.io/badge/-not%20started-lightgrey) |
| Fixture models that are wrong in known ways | [#4](https://github.com/saimskywalker/imaji-bim/issues/4) | ![not started](https://img.shields.io/badge/-not%20started-lightgrey) |
| Check a model in the browser | [#12](https://github.com/saimskywalker/imaji-bim/issues/12) | ![on hold](https://img.shields.io/badge/-on%20hold-b60205) |

For now this is a research project. A compliance tool that overstates what
it does is worse than no tool, so this table says what is there and what is
not.

## Install

Needs Rust 1.75 or newer. The crate has no dependencies. Until it is
published, add it from git:

```toml
[dependencies]
imaji-bim = { git = "https://github.com/saimskywalker/imaji-bim" }
```

```rust
use imaji_bim::{Finding, Outcome, Report};

let report = Report {
    findings: vec![
        finding("EXAMPLE-COVER", "beam-1", Outcome::Pass),
        finding("EXAMPLE-COVER", "beam-2", Outcome::NotEvaluated {
            reason: "the model carries no cover property".into(),
        }),
    ],
};
println!("failed:        {}", report.failures().count());
println!("not evaluated: {}", report.not_evaluated().count());
println!("is_clean():    {}", report.is_clean());
```

The full program, with its small `finding` helper, is [examples/report.rs](https://github.com/saimskywalker/imaji-bim/blob/main/examples/report.rs)
(`cargo run --example report`). The ids are placeholders, not from a
standard or a real model. It prints:

```text
findings:      2
failed:        0
not evaluated: 1
is_clean():    true
  EXAMPLE-COVER on beam-2: the model carries no cover property
```

`is_clean()` is `true` although only one element was checked. That is the
point of the next section.

## What it does

**An unevaluated rule reports `NotEvaluated`, never a pass.** If a model does
not carry the property a rule needs, the honest answer is "I could not check
this", and the report has to show it. A tool that silently passes what it
could not read produces confidence without checking anything.

| Type | Holds |
|---|---|
| `Outcome` | `Pass`, `Fail { detail }` or `NotEvaluated { reason }` for one rule on one element |
| `Finding` | `rule_id`, `element_id` (the IFC GlobalId), `outcome`, and the `clause` the requirement comes from |
| `Report` | every finding in the order the rules ran; `failures()`, `not_evaluated()`, `is_clean()` |

`is_clean()` only says nothing failed. `not_evaluated()` says how much was
not looked at, and both belong in any summary a person reads. Run
`cargo doc --no-deps --open` for the API documentation.

### Not a substitute for an engineer

A clean report means the implemented rules found nothing wrong. It does not
mean the design complies with SNI, and it does not mean the building is
safe. Every rule will cite the clause it comes from so the source can be
checked; the clause is the authority.

Part of the question is mechanical: is the cover at least the minimum for
this exposure, is the reinforcement ratio inside its bounds, does the beam
depth meet the span over depth limit. Those are what the rules are for. The
rest is judgement, and no tool of this kind can answer it.

### Standards and copyright

This crate implements requirements and procedures, which are methods and
facts, and cites the clause each rule comes from. It does not reproduce the
text of any standard and does not embed lookup tables out of one. SNI
documents are copyrighted by BSN and sold. Where a requirement depends on a
table an engineer reads (exposure class, environment category), the value is
an input rather than an embedded copy. IFC is an open standard published by
buildingSMART.

### Related crates

- [imaji-structural-sni](https://github.com/saimskywalker/imaji-structural-sni)
  does the structural arithmetic: capacities, load combinations, limit states.
- [imaji-tirta](https://github.com/saimskywalker/imaji-tirta) does irrigation
  hydraulics.

This crate reads a model and decides which questions to ask of it. Where a
rule needs a capacity, it will call `imaji-structural-sni` rather than
reimplement it, so a requirement is encoded once.

## Your data

BIM models are confidential project data. What the library does with them:

- **No I/O.** Code under `src/` does not read files, open network
  connections, start processes, read environment variables or the clock, or
  print. [tests/architecture.rs](https://github.com/saimskywalker/imaji-bim/blob/main/tests/architecture.rs)
  fails the build if any of that is added. You hand it data and get data
  back.
- **No telemetry**, no update check, no dependencies, and
  `#![forbid(unsafe_code)]`.
- A report holds only the ids, outcomes and clauses the rules put in it.

The reader (#1) is planned to take bytes rather than a path, so the same code
can run in a browser without the model leaving the machine (#12).

Report a vulnerability privately, as [SECURITY.md](https://github.com/saimskywalker/imaji-bim/blob/main/SECURITY.md) describes.

## Contributing

Contributions are welcome, particularly from engineers who review models for
a living and know which checks catch real mistakes. The good first issues do
not need SNI or IFC knowledge.

[![good first issue](https://img.shields.io/github/issues/saimskywalker/imaji-bim/good%20first%20issue?label=good%20first%20issue&color=7057ff)](https://github.com/saimskywalker/imaji-bim/issues?q=is%3Aopen+label%3A%22good+first+issue%22+label%3Aaccepted)
[![help wanted](https://img.shields.io/github/issues/saimskywalker/imaji-bim/help%20wanted?label=help%20wanted&color=008672)](https://github.com/saimskywalker/imaji-bim/issues?q=is%3Aopen+label%3A%22help+wanted%22+label%3Aaccepted)
[![documentation](https://img.shields.io/github/issues/saimskywalker/imaji-bim/documentation?label=documentation&color=0075ca)](https://github.com/saimskywalker/imaji-bim/issues?q=is%3Aopen+label%3Adocumentation+label%3Aaccepted)

### Pick something

| Label | What it means |
|---|---|
| `good first issue` | Small and self-contained, with the file to change and a "done when" list. |
| `help wanted` | Bigger, or needs some IFC or SNI background. Ask in the issue if anything is unclear. |
| `documentation` | Docs and examples. |
| `accepted` | Ready to work on. A pull request must close an issue with this label. |
| `blocked` | Waits on another issue or a decision. Not open for work yet. |

Comment on the issue before you start, so two people do not do the same
work. No issue fits? A rule proposal with the SNI number, edition and clause,
and an example of a model element that should fail it, helps most.

### Make the change

```bash
git clone https://github.com/<you>/imaji-bim && cd imaji-bim
cargo run --example report                            # see it work
cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo doc --no-deps            # what CI runs
```

### What a pull request needs

The `PR rules` check enforces the first four:

- **`Closes #N`** pointing at an `accepted` issue.
- **A test** for every change under `src/`: a new `#[test]` or a file under
  `tests/`. A bug fix comes with a test that fails without it.
- **At most 400 changed lines** (lock files not counted), and no `#[allow(`,
  `#[expect(` or `#[rustfmt::skip]`.
- **At most 2 open pull requests** per person.
- **One issue per pull request**, and **`NotEvaluated`, never `Pass`**,
  when a rule cannot read what it needs.
- **The clause, not memory.** A rule cites the SNI standard, edition and
  clause. Do not copy text or tables out of a standard.
- **AI use is fine.** Say which tool and model in the template's "AI use"
  section, write the description yourself, and make sure you understand
  every line you submit.

[CONTRIBUTING.md](https://github.com/saimskywalker/imaji-bim/blob/main/CONTRIBUTING.md)
has the details, and [AGENTS.md](https://github.com/saimskywalker/imaji-bim/blob/main/AGENTS.md)
is the brief to give a coding agent.

### What you can expect

A reply on new issues and pull requests within 3 days, and a review within
7 days of the checks going green. If that slips, a comment pinging the
maintainer is welcome. Please follow the
[code of conduct](https://github.com/saimskywalker/imaji-bim/blob/main/CODE_OF_CONDUCT.md).

## License

MIT © saimskywalker. See [LICENSE-MIT](https://github.com/saimskywalker/imaji-bim/blob/main/LICENSE-MIT).
