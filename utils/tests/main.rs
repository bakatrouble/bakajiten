#![expect(
    clippy::cognitive_complexity,
    reason = "moved parser test cases enumerate input shapes"
)]
#![expect(
    clippy::unwrap_used,
    reason = "tests may unwrap known-good fixtures"
)]

mod cases;
