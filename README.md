# Slint template

An opiniated slint template for a rust project.

Its comes with :

- logging using `tracing` and `tracing_suscriber`.
- an elm-like architecture to link the rust backend with the UI.
- A strict and opiniated clippy configuration.
- A CI that runs clippy, check the formatting and runs the tests.
- A `justfile` with a `clippy` command that uses the same parameters as the CI.

## How to use

Rename the project in the `Cargo.toml` file and in the default logging filter in `src/logging.rs`.

Check for all `TEMPLATE:` comments. They guide you through the project's configuration after creating your project from
this template.
