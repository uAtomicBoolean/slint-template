set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings
