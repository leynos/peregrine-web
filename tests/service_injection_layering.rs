//! Structural check that the specimen's application layer stays transport-free.
//!
//! The scanner walks `examples/service_injection/application/` and rejects any
//! code line naming the framework, an HTTP crate, or an adapter module.
//! Comments are ignored. The same scanner run over `http_adapter/` must find
//! matches, so a scanner that silently matched nothing cannot pass.
//!
//! Roadmap 1.3.2 replaces this with forbidden-dependency fixtures; this test
//! guards only the specimen.

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::{ambient_authority, fs_utf8::Dir};

/// The names the application layer may not mention in code.
const FORBIDDEN: [&str; 7] = [
    "peregrine_web",
    "http_body",
    "bytes",
    "hyper",
    "http",
    "http_adapter",
    "outbound",
];

/// Returns the transport names one source line mentions.
fn scan_source(source: &str) -> Vec<String> {
    let mut violations = Vec::new();
    for line in source.lines() {
        let code = line.split("//").next().unwrap_or_default();
        for token in FORBIDDEN {
            if code.contains(token) {
                violations.push(format!("{token}: {}", code.trim()));
            }
        }
    }
    violations
}

/// Opens one specimen subdirectory relative to the crate manifest.
fn open(directory: &str) -> Dir {
    let root = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("examples/service_injection").join(directory);
    match Dir::open_ambient_dir(&path, ambient_authority()) {
        Ok(handle) => handle,
        Err(error) => panic!("the specimen directory {path} must open: {error}"),
    }
}

/// Returns the Rust file names in one flat directory.
fn rust_files(directory: &Dir) -> Vec<String> {
    let entries = match directory.entries() {
        Ok(entries) => entries,
        Err(error) => panic!("the specimen directory must enumerate: {error}"),
    };
    let mut files = Vec::new();
    for entry in entries {
        let readable = match entry {
            Ok(readable) => readable,
            Err(error) => panic!("a specimen entry must be readable: {error}"),
        };
        let name = match readable.file_name() {
            Ok(name) => name,
            Err(error) => panic!("a specimen file name must be UTF-8: {error}"),
        };
        let is_rust = Utf8Path::new(&name)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("rs"));
        if is_rust {
            files.push(name);
        }
    }
    files.sort();
    files
}

/// Checks that the application layer names no transport or adapter type.
#[test]
fn the_application_layer_names_no_transport_type() {
    let application = open("application");
    let mut violations = Vec::new();
    for file in rust_files(&application) {
        let source = match application.read_to_string(&file) {
            Ok(source) => source,
            Err(error) => panic!("{file} must be readable: {error}"),
        };
        violations.extend(
            scan_source(&source)
                .into_iter()
                .map(|line| format!("{file}: {line}")),
        );
    }
    assert!(
        violations.is_empty(),
        "the application layer must not name transport types:\n{}",
        violations.join("\n")
    );
}

/// Checks that the scanner finds transport names where they are expected.
#[test]
fn the_scanner_finds_transport_names_in_the_adapter() {
    let adapter = open("http_adapter");
    let mut offending_files = 0_usize;
    for file in rust_files(&adapter) {
        let source = match adapter.read_to_string(&file) {
            Ok(source) => source,
            Err(error) => panic!("{file} must be readable: {error}"),
        };
        if !scan_source(&source).is_empty() {
            offending_files += 1;
        }
    }
    assert!(
        offending_files > 0,
        "the scanner must find transport names in http_adapter, or it proves nothing"
    );
}
