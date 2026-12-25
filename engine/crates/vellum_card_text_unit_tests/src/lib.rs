//! Unit test crate for `vellum_card_text`.
//!
//! Keeping these tests in a separate package lets `[profile.test]` compile the unit test binary
//! at `opt-level = 0` while `libvellum_card_text` keeps `opt-level = 1`.
