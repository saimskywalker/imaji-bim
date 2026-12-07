//! Check an openBIM IFC model against Indonesian SNI requirements.
//!
//! # Status
//!
//! In incubation. What exists is the reporting shape: [`Outcome`],
//! [`Finding`] and [`Report`]. There is no IFC reader and there are no rules
//! yet. See the open issues for what is planned and in what order.
//!
//! # What this is for
//!
//! A BIM model carries geometry and properties. Whether that model satisfies
//! a building standard is a separate question, and today it is answered by a
//! person reading a drawing set. This crate exists to answer the mechanical
//! part of that question automatically, and to be explicit about the part it
//! cannot answer.
//!
//! # Not a substitute for an engineer
//!
//! A passing report means the rules implemented here found nothing wrong. It
//! does not mean the design complies with SNI, and it does not mean the
//! building is safe. Rules cover what can be checked mechanically from model
//! data. Engineering judgement, load paths, constructability and everything
//! the model does not record are outside what any tool of this kind can see.
//!
//! A rule that cannot evaluate an element reports [`Outcome::NotEvaluated`]
//! with a reason, never a pass. Silence is not compliance.
//!
//! # Layout
//!
//! The library does no I/O: it reads no files, opens no connections and
//! prints nothing. Callers hand it data and get data back.
//! `tests/architecture.rs` enforces this for every module under `src/`.

#![forbid(unsafe_code)]

mod report;

pub use report::{Finding, Outcome, Report};
