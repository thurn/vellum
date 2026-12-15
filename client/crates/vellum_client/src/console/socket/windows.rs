//! Native Windows clients connect to a local named pipe. The cross-platform smoke test
//! has a Unix driver outside Wine, so that test alone asks for a Winsock Unix socket.

#![allow(unsafe_code)]

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use socket2::{Domain, SockAddr, Socket, Type};
use windows_sys::Win32::Foundation::{ERROR_NO_DATA, ERROR_PIPE_CONNECTED, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Security::{
    ACL_REVISION, AddAccessAllowedAce, GetTokenInformation, InitializeAcl,
    InitializeSecurityDescriptor, SECURITY_ATTRIBUTES, SECURITY_DESCRIPTOR,
    SetSecurityDescriptorDacl, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_GENERIC_READ, FILE_GENERIC_WRITE, PIPE_ACCESS_DUPLEX,
};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS, PIPE_UNLIMITED_INSTANCES,
};
use windows_sys::Win32::System::SystemServices::SECURITY_DESCRIPTOR_REVISION;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

pub(super) trait Connection: Read + Write + Send {}
impl Connection for File {}
impl Connection for Socket {}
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

fn pipe(name: &[u16], first: bool) -> io::Result<File> {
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
            PIPE_ACCESS_DUPLEX | flags,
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
        Ok(File::from_raw_handle(handle))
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
        // SAFETY: pending owns a synchronous pipe. A client can open it before this call.
        if unsafe { ConnectNamedPipe(pending.as_raw_handle(), null_mut()) } == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(ERROR_PIPE_CONNECTED as i32) {
                if error.raw_os_error() == Some(ERROR_NO_DATA as i32) {
                    pending = pipe(&name, false)?;
                    return Err(io::ErrorKind::Interrupted.into());
                }
                return Err(error);
            }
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
