use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::time::ChronoLocal;

// TEMPLATE: change the filter to make it feat your application.
// Otherwise, no logs will be displayed as it filters for `slint-template`.
const DEFAULT_FILTER: &str = if cfg!(debug_assertions) {
    "warn,slint_template=debug"
} else {
    "warn,slint_template=info"
};

/// Initialize the logging for tracing. It starts by checking for a `RUST_LOG` environment variable,
/// and use the default filter if not found.
pub fn init() {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_timer(ChronoLocal::new("%Y-%m-%d %H:%M:%S%.3f".to_owned()))
        .init();
}
