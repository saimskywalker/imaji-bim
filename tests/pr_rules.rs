//! The `PR rules` workflow prints file names and added lines from the pull
//! request. A file named `::error title=x::a.rs` must be shown, not run as a
//! GitHub Actions workflow command.

use std::fs;
use std::path::Path;

#[test]
fn pr_controlled_text_is_printed_with_workflow_commands_stopped() {
    let workflow = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/pr-rules.yml"),
    )
    .expect(".github/workflows/pr-rules.yml");

    let mut stopped = false;
    let mut printed = 0;
    for (n, line) in workflow.lines().enumerate() {
        let line = line.trim();
        if line.starts_with("echo \"::stop-commands::$") {
            stopped = true;
        } else if line == "echo \"::$token::\"" {
            stopped = false;
        } else if (line.starts_with("echo") || line.starts_with("printf"))
            && line.contains("\"$hits\"")
        {
            printed += 1;
            assert!(
                stopped,
                "pr-rules.yml:{} prints $hits without ::stop-commands::",
                n + 1
            );
        }
    }
    assert!(
        printed > 0,
        "the lint suppression step no longer prints $hits"
    );
    assert!(!stopped, "workflow commands are never resumed");
}
