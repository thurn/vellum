//! Native Windows clients connect to a local named pipe. The cross-platform smoke test
//! has a Unix driver outside Wine, so that test alone asks for a Winsock Unix socket.

#![allow(unsafe_code)]

use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use socket2::{Domain, SockAddr, Socket, Type};
use windows_sys::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_OPERATION_ABORTED,
    ERROR_PIPE_CONNECTED, INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::{
    ACL_REVISION, AddAccessAllowedAce, GetTokenInformation, InitializeAcl,
    InitializeSecurityDescriptor, SECURITY_ATTRIBUTES, SECURITY_DESCRIPTOR,
    SetSecurityDescriptorDacl, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
    PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS, PIPE_UNLIMITED_INSTANCES,
};
use windows_sys::Win32::System::SystemServices::SECURITY_DESCRIPTOR_REVISION;
use windows_sys::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, INFINITE, OpenProcessToken, WaitForSingleObject,
};

pub(super) trait Connection: Read + Write + Send {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()>;
    fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()>;
    fn shutdown(&self, how: Shutdown) -> io::Result<()>;
}

impl Connection for Socket {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        Socket::set_read_timeout(self, timeout)
    }

    fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        Socket::set_write_timeout(self, timeout)
    }

    fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        Socket::shutdown(self, how)
    }
}

/// Sentinel stored in `NamedPipe` timeout atomics when no timeout is set.
const NO_TIMEOUT: u64 = u64::MAX;

/// Overlapped Windows named pipe server instance with per-operation read and write timeouts.
struct NamedPipe {
    handle: OwnedHandle,
    read_timeout_ms: AtomicU64,
    write_timeout_ms: AtomicU64,
}

impl NamedPipe {
    fn connect(&self) -> io::Result<()> {
        let event = create_manual_event()?;
        // SAFETY: An all-zero OVERLAPPED is valid; hEvent is owned for the entire wait below.
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        overlapped.hEvent = event.as_raw_handle();
        // SAFETY: `self.handle` is a valid overlapped pipe handle and `overlapped` lives until
        // `wait_overlapped` finishes.
        if unsafe { ConnectNamedPipe(self.handle.as_raw_handle(), &mut overlapped) } == 0 {
            let error = io::Error::last_os_error();
            match error.raw_os_error().map(|code| code as u32) {
                Some(ERROR_PIPE_CONNECTED) => return Ok(()),
                Some(ERROR_IO_PENDING) => {
                    wait_overlapped(self.handle.as_raw_handle(), &overlapped, &event, NO_TIMEOUT)?;
                    return Ok(());
                }
                _ => return Err(error),
            }
        }
        Ok(())
    }
}

impl Connection for NamedPipe {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.read_timeout_ms
            .store(encode_timeout(timeout), Ordering::Relaxed);
        Ok(())
    }

    fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.write_timeout_ms
            .store(encode_timeout(timeout), Ordering::Relaxed);
        Ok(())
    }

    fn shutdown(&self, _how: Shutdown) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

impl Read for NamedPipe {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let event = create_manual_event()?;
        // SAFETY: An all-zero OVERLAPPED is valid; hEvent is owned until I/O finishes.
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        overlapped.hEvent = event.as_raw_handle();
        let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        let mut transferred = 0;
        // SAFETY: `buf` and `overlapped` stay valid until either `ReadFile` completes
        // synchronously or `wait_overlapped` waits for completion/cancellation.
        let ok = unsafe {
            ReadFile(
                self.handle.as_raw_handle(),
                buf.as_mut_ptr(),
                len,
                &mut transferred,
                &mut overlapped,
            )
        };
        if ok != 0 {
            return Ok(transferred as usize);
        }
        let error = io::Error::last_os_error();
        match error.raw_os_error().map(|code| code as u32) {
            Some(ERROR_BROKEN_PIPE) => Ok(0),
            Some(ERROR_IO_PENDING) => {
                match wait_overlapped(
                    self.handle.as_raw_handle(),
                    &overlapped,
                    &event,
                    self.read_timeout_ms.load(Ordering::Relaxed),
                ) {
                    Ok(n) => Ok(n as usize),
                    Err(err) if err.raw_os_error() == Some(ERROR_BROKEN_PIPE as i32) => Ok(0),
                    Err(err) => Err(err),
                }
            }
            _ => Err(error),
        }
    }
}

impl Write for NamedPipe {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let event = create_manual_event()?;
        // SAFETY: An all-zero OVERLAPPED is valid; hEvent is owned until I/O finishes.
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        overlapped.hEvent = event.as_raw_handle();
        let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        let mut transferred = 0;
        // SAFETY: `buf` and `overlapped` stay valid until either `WriteFile` completes
        // synchronously or `wait_overlapped` waits for completion/cancellation.
        let ok = unsafe {
            WriteFile(
                self.handle.as_raw_handle(),
                buf.as_ptr(),
                len,
                &mut transferred,
                &mut overlapped,
            )
        };
        if ok != 0 {
            return Ok(transferred as usize);
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(ERROR_IO_PENDING as i32) {
            let n = wait_overlapped(
                self.handle.as_raw_handle(),
                &overlapped,
                &event,
                self.write_timeout_ms.load(Ordering::Relaxed),
            )?;
            return Ok(n as usize);
        }
        Err(error)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn create_manual_event() -> io::Result<OwnedHandle> {
    // SAFETY: Null attributes and name create an unnamed manual-reset non-signaled event.
    let event = unsafe { CreateEventW(null(), 1, 0, null()) };
    if event.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `CreateEventW` returned a newly owned handle.
    Ok(unsafe { OwnedHandle::from_raw_handle(event) })
}

fn encode_timeout(timeout: Option<Duration>) -> u64 {
    match timeout {
        None => NO_TIMEOUT,
        Some(duration) => u64::from(
            u32::try_from(duration.as_millis())
                .unwrap_or(u32::MAX - 1)
                .min(u32::MAX - 1),
        ),
    }
}

fn timeout_millis(encoded: u64) -> u32 {
    if encoded == NO_TIMEOUT {
        INFINITE
    } else {
        u32::try_from(encoded).unwrap_or(u32::MAX - 1)
    }
}

fn wait_overlapped(
    handle: *mut std::ffi::c_void,
    overlapped: &OVERLAPPED,
    event: &OwnedHandle,
    timeout: u64,
) -> io::Result<u32> {
    let mut transferred = 0;
    // SAFETY: `event` is a valid event handle associated with `overlapped`.
    let waited = unsafe { WaitForSingleObject(event.as_raw_handle(), timeout_millis(timeout)) };
    if waited == WAIT_OBJECT_0 {
        // SAFETY: The event is signaled so the overlapped operation has completed.
        check(unsafe { GetOverlappedResult(handle, overlapped, &mut transferred, 0) })?;
        return Ok(transferred);
    }
    // Cancel the pending operation and wait for the kernel to finish touching `overlapped`
    // and the caller's I/O buffer before returning.
    // SAFETY: `handle` and `overlapped` are still live until `GetOverlappedResult` returns.
    unsafe {
        let _ = CancelIoEx(handle, overlapped);
        if GetOverlappedResult(handle, overlapped, &mut transferred, 1) != 0 {
            return Ok(transferred);
        }
    }
    let error = io::Error::last_os_error();
    if waited == WAIT_TIMEOUT && error.raw_os_error() == Some(ERROR_OPERATION_ABORTED as i32) {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "named pipe I/O timed out",
        ));
    }
    Err(error)
}

pub(super) type Stream = Box<dyn Connection>;

pub(super) fn directory() -> PathBuf {
    if cfg!(feature = "tools") && std::env::var_os("VELLUM_WINE_SMOKE").is_some() {
        std::env::temp_dir()
    } else {
        PathBuf::from(r"\\.\pipe\")
    }
}

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn pipe(name: &[u16], first: bool) -> io::Result<NamedPipe> {
    let mut token = null_mut();
    let mut length = 0;
    // These buffers fit TOKEN_USER or a single allowed ACE with the maximum 68-byte SID.
    // Both have pointer alignment. Windows fills in the SID within the token buffer.
    let mut user = [0_u64; 16];
    let mut acl = [0_u64; 16];
    let mut descriptor = SECURITY_DESCRIPTOR::default();
    let sd = (&raw mut descriptor).cast();
    let flags = if first {
        FILE_FLAG_FIRST_PIPE_INSTANCE
    } else {
        0
    };
    // SAFETY: All buffers and the NUL-terminated name live until CreateNamedPipeW returns.
    // Each call checks success before using its output. Only the process user's SID gets
    // access, including the right to create the next instance of the pipe.
    unsafe {
        check(OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_QUERY,
            &mut token,
        ))?;
        let token = OwnedHandle::from_raw_handle(token);
        check(GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            user.as_mut_ptr().cast(),
            std::mem::size_of_val(&user) as u32,
            &mut length,
        ))?;
        let sid = (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        let dacl = acl.as_mut_ptr().cast();
        check(InitializeAcl(
            dacl,
            std::mem::size_of_val(&acl) as u32,
            ACL_REVISION,
        ))?;
        check(AddAccessAllowedAce(
            dacl,
            ACL_REVISION,
            FILE_GENERIC_READ | FILE_GENERIC_WRITE,
            sid,
        ))?;
        check(InitializeSecurityDescriptor(
            sd,
            SECURITY_DESCRIPTOR_REVISION,
        ))?;
        check(SetSecurityDescriptorDacl(sd, 1, dacl, 0))?;
        let security = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        let handle = CreateNamedPipeW(
            name.as_ptr(),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | flags,
            PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_UNLIMITED_INSTANCES,
            65536,
            4096,
            0,
            &security,
        );
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        Ok(NamedPipe {
            handle: OwnedHandle::from_raw_handle(handle),
            read_timeout_ms: AtomicU64::new(NO_TIMEOUT),
            write_timeout_ms: AtomicU64::new(NO_TIMEOUT),
        })
    }
}

pub(super) fn listen(path: &Path) -> io::Result<Box<dyn FnMut() -> io::Result<Stream> + Send>> {
    if !path.starts_with(r"\\.\pipe\") {
        let _ = std::fs::remove_file(path);
        let socket = Socket::new(Domain::UNIX, Type::STREAM, None)?;
        socket.bind(&SockAddr::unix(path)?)?;
        socket.listen(8)?;
        return Ok(Box::new(move || Ok(Box::new(socket.accept()?.0))));
    }
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut pending = pipe(&name, true)?;
    Ok(Box::new(move || {
        if let Err(error) = pending.connect() {
            if error.raw_os_error() == Some(ERROR_NO_DATA as i32) {
                pending = pipe(&name, false)?;
                return Err(io::ErrorKind::Interrupted.into());
            }
            return Err(error);
        }
        // Keep the name reserved even between requests.
        let connected = std::mem::replace(&mut pending, pipe(&name, false)?);
        Ok(Box::new(connected))
    }))
}

pub(super) fn wake(path: &Path) -> io::Result<()> {
    if path.starts_with(r"\\.\pipe\") {
        OpenOptions::new().read(true).write(true).open(path)?;
    } else {
        let socket = Socket::new(Domain::UNIX, Type::STREAM, None)?;
        socket.connect(&SockAddr::unix(path)?)?;
        std::fs::remove_file(path)?;
    }
    Ok(())
}
