//! Unit and integration test crate for `vellum_kernel`.
//!
//! Keeping these tests in a separate package lets `[profile.test]` compile the test binaries at
//! `opt-level = 0` while `libvellum_kernel` keeps `opt-level = 1`.
