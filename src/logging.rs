use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::time::ChronoLocal;

// TEMPLATE: change the levels below to make them fit your application.
//
// `warn` for the dependencies, and a level for this crate derived from its package name, so that
// renaming the project in `Cargo.toml` is enough.
fn default_filter() -> String {
    let level = if cfg!(debug_assertions) {
        "debug"
    } else {
        "info"
    };

    // Rust turns the dashes of the package name into underscores in the module paths, which are the
    // targets used by `tracing`.
    let crate_name = env!("CARGO_PKG_NAME").replace('-', "_");

    format!("warn,{crate_name}={level}")
}

/// Initialize the logging for tracing. It starts by checking for a `RUST_LOG` environment variable,
/// and use the default filter if not found.
///
/// Returns an error if a subscriber is already installed, which happens when `init` is called
/// twice in the same process.
pub fn init() -> anyhow::Result<()> {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter()));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_timer(ChronoLocal::new("%Y-%m-%d %H:%M:%S%.3f".to_owned()))
        .try_init()
        .map_err(|err| anyhow::anyhow!("Failed to install the tracing subscriber: {err}"))?;

    Ok(())
}
