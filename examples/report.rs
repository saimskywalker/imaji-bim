//! Builds a report by hand and reads it the way a summary should: failures
//! and not-evaluated findings side by side. The rule ids, element ids and
//! clauses are placeholders, not taken from a standard or a real model.
//!
//! Run it with `cargo run --example report`.

use imaji_bim::{Finding, Outcome, Report};

fn finding(rule_id: &str, element_id: &str, outcome: Outcome) -> Finding {
    Finding {
        rule_id: rule_id.into(),
        element_id: element_id.into(),
        outcome,
        clause: "example clause".into(),
    }
}

fn main() {
    let report = Report {
        findings: vec![
            finding("EXAMPLE-COVER", "beam-1", Outcome::Pass),
            finding(
                "EXAMPLE-COVER",
                "beam-2",
                Outcome::NotEvaluated {
                    reason: "the model carries no cover property".into(),
                },
            ),
        ],
    };

    println!("findings:      {}", report.findings.len());
    println!("failed:        {}", report.failures().count());
    println!("not evaluated: {}", report.not_evaluated().count());
    println!("is_clean():    {}", report.is_clean());
    for f in report.not_evaluated() {
        if let Outcome::NotEvaluated { reason } = &f.outcome {
            println!("  {} on {}: {}", f.rule_id, f.element_id, reason);
        }
    }
}
