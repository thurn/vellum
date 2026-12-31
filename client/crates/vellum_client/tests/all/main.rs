//! The integration tests of `vellum_client`, as one binary: each file under `tests/` used
//! to be a binary of its own, and every one of them linked the crate and its dependencies again
//! after each edit.

#[path = "../../../../test_data.rs"]
mod test_data;

// The C header fixture links this test executable as its app, with no installed modules.
vellum_client::client_constructors!(vellum_client::app::AppModes::default(), unsafe(no_mangle));

mod ante;
mod app;
mod audio;
mod autoplay;
mod bugs;
mod close;
mod complete;
mod connect;
mod console_game;
mod console_inspect;
mod console_service;
mod drive;
mod ffi;
mod ffi_computer;
mod fixture;
mod folders;
mod frame_log;
mod freeze_install;
mod game_stopped;
mod host_opening;
mod host_parity;
mod host_recover;
mod host_relay;
mod installed_modes;
mod journal;
mod key_parity;
mod lifecycle_game;
mod live;
mod live_swap;
mod mana_in_response;
mod mobile_settings;
mod multiplayer;
mod multiplayer_discover;
mod multiplayer_guest;
mod multiplayer_host;
mod multiplayer_join;
mod multiplayer_log;
#[cfg(any(target_os = "macos", all(windows, target_arch = "x86_64")))]
mod native_crash;
mod nav_game;
mod offline_services;
mod pair;
mod playground;
mod recovery;
mod rejoin;
mod session;
mod settings;
mod start_actions;
#[cfg(any(all(target_os = "macos", target_arch = "aarch64"), windows))]
mod surface_window;
mod swap;
mod sweep;
mod sync;
mod telemetry;
mod telemetry_device;
mod telemetry_timing;
mod update_notice;
mod write_failures;
