//! Unit test crate for `vellum_rules`.
//!
//! Keeping these tests in a separate package lets `[profile.test]` compile the unit test binary
//! at `opt-level = 0` while `libvellum_rules` keeps `opt-level = 1`.
