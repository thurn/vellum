//! Unit test crate for `vellum_card`.
//!
//! Keeping these tests in a separate package lets `[profile.test]` compile the unit test binary
//! at `opt-level = 0` while `libvellum_card` keeps `opt-level = 1`.
