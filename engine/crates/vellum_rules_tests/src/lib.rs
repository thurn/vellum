//! Integration test crate for `vellum_rules`.
//!
//! Keeping these tests in a separate package lets `[profile.test]` compile the test harness at
//! `opt-level = 0` while `libvellum_rules` keeps `opt-level = 1` for fast test and CLI execution.
