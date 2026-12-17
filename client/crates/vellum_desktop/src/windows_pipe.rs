//! Hands a `vellum://` link to the Vellum that is already running, over the named pipe
//! `\\.\pipe\vellum-invite-<user>`. Windows starts a new process for every link, so the new
//! process forwards its link and exits, and the running app queues it (`invite::push`).
#![expect(unsafe_code, reason = "Win32 named pipe calls")]

use std::fs::File;
use std::io::{Read, Write};
use std::os::windows::io::FromRawHandle;
use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::PIPE_ACCESS_INBOUND;
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};

use crate::invite;
use crate::selfinstall::win::wide_null;

/// The pipe's name for the signed-in user.
fn pipe_name() -> String {
    let user = std::env::var("USERNAME").unwrap_or_default();
    let user: String = user
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    format!(r"\\.\pipe\vellum-invite-{user}")
}

/// Sends `link` to the running app. Returns false when no app listens, and then this process
/// is the app and opens the link itself.
pub fn forward(link: &str) -> bool {
    match File::options().write(true).open(pipe_name()) {
        Ok(mut pipe) => pipe.write_all(link.as_bytes()).is_ok(),
        Err(_) => false,
    }
}

/// Starts the thread that receives links from later processes, one connection at a time.
pub fn serve() {
    let name = wide_null(&pipe_name());
    let spawned = std::thread::Builder::new()
        .name("invite-pipe".into())
        .spawn(move || {
            loop {
                // SAFETY: `name` is NUL-terminated UTF-16 and the security attributes are null,
                // which gives the pipe the creating user's default access.
                let handle = unsafe {
                    CreateNamedPipeW(
                        name.as_ptr(),
                        PIPE_ACCESS_INBOUND,
                        PIPE_TYPE_BYTE
                            | PIPE_READMODE_BYTE
                            | PIPE_WAIT
                            | PIPE_REJECT_REMOTE_CLIENTS,
                        PIPE_UNLIMITED_INSTANCES,
                        0,
                        4096,
                        0,
                        ptr::null(),
                    )
                };
                if handle == INVALID_HANDLE_VALUE {
                    eprintln!("vellum: the invite pipe could not be created");
                    return;
                }
                // SAFETY: `handle` is a pipe this thread just created.
                let connected = unsafe { ConnectNamedPipe(handle, ptr::null_mut()) } != 0
                    || std::io::Error::last_os_error().raw_os_error() == Some(535);
                if connected {
                    // SAFETY: `File` takes over `handle` and closes it when dropped.
                    let mut pipe = unsafe { File::from_raw_handle(handle.cast()) };
                    // A malformed or oversized message is dropped, never a panic: `take` stops
                    // reading past the limit and `push` checks the scheme.
                    let mut bytes = Vec::new();
                    let read = (&mut pipe)
                        .take(invite::MAX_LINK as u64 + 1)
                        .read_to_end(&mut bytes);
                    if read.is_ok()
                        && let Ok(link) = std::str::from_utf8(&bytes)
                    {
                        invite::push(link);
                    }
                    // SAFETY: the handle is still the pipe's; disconnect before the drop closes it.
                    unsafe { DisconnectNamedPipe(pipe_handle(&pipe)) };
                } else {
                    // SAFETY: the handle is ours and not wrapped.
                    unsafe { CloseHandle(handle) };
                }
            }
        });
    if let Err(error) = spawned {
        eprintln!("vellum: the invite pipe thread did not start: {error}");
    }
}

fn pipe_handle(pipe: &File) -> windows_sys::Win32::Foundation::HANDLE {
    use std::os::windows::io::AsRawHandle;
    pipe.as_raw_handle().cast()
}
