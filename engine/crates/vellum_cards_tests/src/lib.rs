//! Unit test crate for `vellum_cards`.
//!
//! Keeping these tests in a separate package lets `[profile.test]` compile the unit test binary
//! at `opt-level = 0` while `libvellum_cards` keeps `opt-level = 1` for fast scenario dumps and
//! card checks.
