//! Keeps the library free of I/O and its modules in a fixed order.
//!
//! The library will run natively and as WebAssembly in a browser (#1, #12),
//! and it reads models that come from other people. So nothing under `src/`
//! may touch files, the network, processes, environment variables, threads,
//! the clock or the console. A future command line belongs in `src/bin/` or
//! in its own crate, which this test does not scan.

use std::fs;
use std::path::{Path, PathBuf};

/// The top-level modules under `src/`, in order. A module may use items from
/// itself and from modules listed before it, never from one listed after it.
/// A new module goes into this list and into the layer table in AGENTS.md.
const LAYERS: &[&str] = &["step", "report"];

/// Names that mean I/O, a thread or the clock. Matched as whole path segments
/// outside comments, so `std::fs` and `use std::{fs, io}` followed by
/// `fs::read` are both found.
const FORBIDDEN: &[&str] = &[
    "fs::",
    "net::",
    "env::",
    "process::",
    "thread::",
    "File::",
    "TcpStream",
    "UdpSocket",
    "SystemTime",
    "Instant",
    "stdin",
    "stdout",
    "stderr",
    "print!",
    "println!",
    "eprint!",
    "eprintln!",
    "dbg!",
];

fn library_sources() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .expect("src/ is readable")
            .map(|e| e.expect("directory entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n == "bin") {
                    continue;
                }
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs")
                && path.file_name().is_some_and(|n| n != "main.rs")
            {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
    out
}

fn relative(path: &Path) -> String {
    path.strip_prefix(Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))
        .expect("under src/")
        .to_string_lossy()
        .replace('\\', "/")
}

/// The top-level module a file belongs to: `report` for `src/report.rs` or
/// `src/report/rules.rs`, `None` for `src/lib.rs`.
fn layer_of(relative: &str) -> Option<&str> {
    let first = relative.split('/').next()?;
    let name = first.strip_suffix(".rs").unwrap_or(first);
    (name != "lib").then_some(name)
}

fn code_lines(source: &str) -> impl Iterator<Item = (usize, &str)> {
    source
        .lines()
        .enumerate()
        .map(|(i, line)| (i + 1, line.split("//").next().unwrap_or("")))
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Occurrences of `needle` that are not part of a longer identifier.
fn contains_token(line: &str, needle: &str) -> bool {
    line.match_indices(needle).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + needle.len()..].chars().next();
        let starts_word = needle.starts_with(is_ident);
        let ends_word = needle.ends_with(is_ident);
        !(starts_word && before.is_some_and(is_ident) || ends_word && after.is_some_and(is_ident))
    })
}

fn io_violations(file: &str, source: &str) -> Vec<String> {
    code_lines(source)
        .flat_map(|(n, line)| {
            FORBIDDEN
                .iter()
                .filter(move |name| contains_token(line, name))
                .map(move |name| format!("{file}:{n} uses `{name}`"))
        })
        .collect()
}

/// Modules named after `crate::`, for example `report` in `crate::report::Finding`.
fn crate_paths(source: &str) -> Vec<(usize, String)> {
    code_lines(source)
        .flat_map(|(n, line)| {
            line.match_indices("crate::").filter_map(move |(at, _)| {
                let rest = &line[at + "crate::".len()..];
                let name: String = rest.chars().take_while(|&c| is_ident(c)).collect();
                (!name.is_empty()).then_some((n, name))
            })
        })
        .collect()
}

#[test]
fn every_module_is_a_known_layer() {
    let unknown: Vec<String> = library_sources()
        .iter()
        .map(|p| relative(p))
        .filter(|r| layer_of(r).is_some_and(|l| !LAYERS.contains(&l)))
        .collect();
    assert!(
        unknown.is_empty(),
        "add these modules to LAYERS in tests/architecture.rs and to the layer table in AGENTS.md: {unknown:?}"
    );
}

#[test]
fn modules_only_use_the_layers_before_them() {
    let mut violations = Vec::new();
    for path in library_sources() {
        let file = relative(&path);
        let Some(from) = layer_of(&file) else {
            continue;
        };
        let Some(from_at) = LAYERS.iter().position(|l| *l == from) else {
            continue;
        };
        let source = fs::read_to_string(&path).expect("readable source");
        for (n, to) in crate_paths(&source) {
            if let Some(to_at) = LAYERS.iter().position(|l| *l == to) {
                if to_at > from_at {
                    violations.push(format!("{file}:{n} uses crate::{to}"));
                }
            }
        }
    }
    assert!(violations.is_empty(), "{violations:#?}");
}

#[test]
fn the_library_does_no_io() {
    let violations: Vec<String> = library_sources()
        .iter()
        .flat_map(|path| {
            let source = fs::read_to_string(path).expect("readable source");
            io_violations(&relative(path), &source)
        })
        .collect();
    assert!(violations.is_empty(), "{violations:#?}");
}

#[test]
fn unsafe_code_stays_forbidden() {
    let lib = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"))
        .expect("src/lib.rs");
    assert!(lib.contains("#![forbid(unsafe_code)]"));
}

#[test]
fn the_checks_catch_what_they_are_meant_to() {
    let sample = "use std::{fs, io};\n\
                  fn f() { let _ = fs::read(\"x\"); }\n\
                  fn g() { println!(\"hi\"); let _ = std::time::Instant::now(); }\n\
                  // fs::read in a comment is fine\n\
                  fn refs::ok() {}\n";
    assert_eq!(
        io_violations("sample.rs", sample),
        [
            "sample.rs:2 uses `fs::`",
            "sample.rs:3 uses `Instant`",
            "sample.rs:3 uses `println!`",
        ]
    );
    assert_eq!(
        crate_paths("use crate::report::Finding; // crate::step"),
        [(1, "report".to_string())]
    );
    assert_eq!(layer_of("report.rs"), Some("report"));
    assert_eq!(layer_of("report/summary.rs"), Some("report"));
    assert_eq!(layer_of("lib.rs"), None);
}
