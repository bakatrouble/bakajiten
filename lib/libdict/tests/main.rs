#![expect(clippy::expect_used, reason = "tests may expect on known-good fixtures")]
#![expect(clippy::unwrap_used, reason = "tests may unwrap known-good fixtures")]
#![expect(clippy::cognitive_complexity, reason = "test case enumeration")]

mod cases;
