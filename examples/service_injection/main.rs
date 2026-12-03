//! Runnable service-injection specimen.
//!
//! The example builds all three resource arms and invokes every named case. It
//! is silent on success: `demonstrate` returns the observed rows and an error
//! when the arms disagree. Run it with
//! `cargo run --example service_injection`.
//!
//! This is an experiment, not a framework API. See
//! `docs/service-injection-experiment.md`.

mod application;
mod composition;
mod http_adapter;
mod outbound;

use std::error::Error;

/// Runs the demonstration and turns a table defect into a process error.
fn main() -> Result<(), Box<dyn Error>> {
    // Build the runtime explicitly so a construction failure propagates as an
    // error: `#[tokio::main]` panics from inside the generated `main`, which
    // the repository's lints treat as a production panic path.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let rows = runtime.block_on(composition::demonstrate())?;
    composition::validation::validate_rows(&rows)?;
    Ok(())
}
