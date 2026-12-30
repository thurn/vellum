//! The reusable native client, including the C and JNI interfaces for the hosts.
//! The executable and the libraries shipped to hosts are assembled by `vellum_app`.

pub mod app;
pub mod audio;
#[cfg(feature = "tools")]
pub mod autoplay;
pub mod bugs;
pub mod calibration;
pub mod cards;
#[cfg(all(
    feature = "winit-host",
    not(any(target_os = "ios", target_os = "android"))
))]
pub mod command;
pub mod console;
#[cfg(feature = "tools")]
pub mod crash_test;
mod data;
pub mod ffi;
pub mod field;
pub mod fixture;
pub mod frame_log;
pub mod frame_trace;
mod frame_writer;
#[cfg(feature = "tools")]
pub mod freeze_install;
mod images;
pub mod launcher;
pub mod live;
pub mod load;
pub mod multiplayer;
pub mod options;
mod places;
#[cfg(feature = "tools")]
pub mod playground;
pub mod recovery;
pub mod session;
#[cfg(test)]
mod test_modes;
pub mod settings;
pub mod sync;
pub mod tier;
mod updates;
