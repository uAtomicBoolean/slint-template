fn main() {
    #[allow(clippy::expect_used)]
    slint_build::compile(".").expect("Slint build failed");
}
