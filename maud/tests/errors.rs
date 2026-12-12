#[rustversion::nightly]
use trybuild::TestCases;

// Diagnostics are slightly different on stable, so only check on nightly
#[rustversion::nightly]
#[test]
fn run_warnings() {
    let config = TestCases::new();
    config.compile_fail("tests/warnings/*.rs");
}
