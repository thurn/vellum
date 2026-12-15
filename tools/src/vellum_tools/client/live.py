"""`just client live`: drive a running desktop app (docs/vellum-3d.md, "Driving the running app").

The app listens on a Windows named pipe or Unix socket in debug and
release desktop builds. A request is one line (`run <command>`, `complete <line> <cursor>`, `tree`,
`png`, `do <action>` or `quit`) and the answer is read to the end of the connection: `ok` or
`error` on its first line, then the reply body. `release_socket_paths` checks that a release build
contains no legacy `vellum-client-*.sock` path.
"""

from __future__ import annotations

import argparse
import ctypes
import os
import re
import select
import socket
import sys
import time
from pathlib import Path
from typing import Callable, Literal

from .. import deps, system

# How long a request may take before it gives up, in seconds.
LIMIT_S = 10.0
SOCKET: re.Pattern[str] = re.compile(r"vellum-console-(\d+)\.sock")
# What a release binary must not contain: the format string of the socket's file name,
# `vellum-client-{pid}.sock` (live.rs). The compiler stores it as the text `vellum-client-`, a few bytes
# that describe the argument, and the text `.sock`, so `.sock` must follow within 16 bytes.
# Other names that start with `vellum-client-` are not sockets: the object files and compilation
# unit that the debug info names, `deps/vellum-client-<16 hex digits>.<crate>...` and
# `vellum-client-<16 hex digits>`.
SOCKET_NAME: re.Pattern[bytes] = re.compile(rb"vellum-client-.{0,16}?\.sock", re.DOTALL)


PIPE_DIR = Path("\\\\.\\pipe\\")


def socket_dir() -> Path:
    if system.WINDOWS:
        return PIPE_DIR
    return Path(os.environ.get("TMPDIR") or "/tmp")


def sockets(
    folder: Path, running: Callable[[int], bool] = system.alive
) -> dict[int, Path]:
    """The live sockets in `folder`, by the process id in their names. A socket whose process
    has ended is left by an app that was killed before it could remove it (`just client smoke`
    ends the app with a signal): it is deleted and not listed."""
    found: dict[int, Path] = {}
    for path in sorted(folder.glob("vellum-console-*.sock")):
        match = SOCKET.fullmatch(path.name)
        if not match:
            continue
        if not system.WINDOWS:
            try:
                if path.lstat().st_uid != os.getuid():
                    continue
            except FileNotFoundError:
                continue
        pid = int(match.group(1))
        if not 0 < pid <= 0x7FFFFFFF:
            continue
        if running(pid):
            found[pid] = path
        elif folder != PIPE_DIR:
            path.unlink(missing_ok=True)
    return found


def choose(
    folder: Path, app: int | None, running: Callable[[int], bool] = system.alive
) -> Path:
    """The socket to speak to: the one with process id `app`, or the only one. Raises
    ValueError, naming what exists, when there is none, several or no such process."""
    found = sockets(folder, running)
    if app is not None:
        if app in found:
            return found[app]
        listed = ", ".join(map(str, found)) or "none"
        raise ValueError(
            f"no app with process id {app} has a socket in {folder}; they are: {listed}"
        )
    if not found:
        raise ValueError(
            f"no running app has a socket in {folder}; start one with"
            " `just client app --fixture pay-default --for 20s` in the background"
        )
    if len(found) > 1:
        listed = ", ".join(map(str, found))
        raise ValueError(
            f"several apps have sockets in {folder} (process ids {listed}); name one with --app (vl console uses --pid)"
        )
    return next(iter(found.values()))


# The Windows Winsock family number. The project's Windows Python can send and receive
# through this socket but does not expose AF_UNIX or marshal its path addresses.
WINDOWS_AF_UNIX = 1


def windows_address(
    connection: socket.socket, operation: Literal["connect", "bind"], path: Path
) -> int:
    """Call Winsock with a Windows sockaddr_un and return its error code, or zero."""

    class Address(ctypes.Structure):
        _fields_ = [("family", ctypes.c_ushort), ("path", ctypes.c_char * 108)]

    encoded = os.fsencode(path)
    if len(encoded) >= 108 or b"\0" in encoded:
        raise OSError(f"invalid Unix socket path: {path}")
    address = Address(WINDOWS_AF_UNIX, encoded)
    winsock = ctypes.windll.ws2_32  # pyre-ignore[16]: Windows only
    call = getattr(winsock, operation)
    size = ctypes.sizeof(ctypes.c_ushort) + len(encoded) + 1
    if call(ctypes.c_size_t(connection.fileno()), ctypes.byref(address), size) == 0:
        return 0
    return int(winsock.WSAGetLastError())


def connect(connection: socket.socket, path: Path, limit: float) -> None:
    if not system.WINDOWS:
        connection.connect(str(path))
        return
    error = windows_address(connection, "connect", path)
    if error == 10035:  # WSAEWOULDBLOCK: the nonblocking connect is pending.
        _, ready, failed = select.select([], [connection], [connection], limit)
        if not ready and not failed:
            raise TimeoutError(f"connect: {path}")
        error = connection.getsockopt(socket.SOL_SOCKET, socket.SO_ERROR)
    if error:
        raise OSError(error, f"connect: {path}")


def _pipe_request(path: Path, line: str, limit: float) -> bytes:
    """Read a Windows byte pipe through EOF without waiting forever on a hung app."""
    import msvcrt

    kernel = ctypes.windll.kernel32  # pyre-ignore[16]: Windows only
    deadline = time.monotonic() + limit
    # SECURITY_SQOS_PRESENT and SECURITY_IDENTIFICATION prevent impersonation.
    create = kernel.CreateFileW
    create.restype = ctypes.c_void_p
    handle = create(str(path), 0xC0000000, 0, None, 3, 0x110000, None)
    if handle == ctypes.c_void_p(-1).value:
        raise ctypes.WinError()  # pyre-ignore[16]: Windows only
    open_handle = msvcrt.open_osfhandle  # pyre-ignore[16]: Windows only
    fd = open_handle(handle, os.O_RDWR | os.O_BINARY)
    with os.fdopen(fd, "r+b", buffering=0) as pipe:
        h = ctypes.c_void_p(handle)
        pid = ctypes.c_ulong()
        if (
            not kernel.GetNamedPipeServerProcessId(h, ctypes.byref(pid))
            or path.name != f"vellum-console-{pid.value}.sock"
        ):
            raise OSError(f"wrong server process for {path}")
        pipe.write(f"{line}\n".encode())
        chunks = bytearray()
        available = ctypes.c_ulong()
        while time.monotonic() < deadline:
            if not kernel.PeekNamedPipe(
                h, None, 0, None, ctypes.byref(available), None
            ):
                error = kernel.GetLastError()
                if error in (109, 233):
                    return bytes(chunks)
                raise OSError(error, f"read: {path}")
            if available.value:
                chunks.extend(pipe.read(available.value))
            else:
                time.sleep(0.002)
        raise TimeoutError(f"read: {path}")


def request(path: Path, line: str, limit: float = LIMIT_S) -> tuple[bool, str]:
    """Sends `line` to the socket at `path`. Gives whether the app said `ok` and the rest of
    its answer. Raises OSError, including TimeoutError, when the app does not answer in time.
    """
    if "\n" in line or "\r" in line:
        raise OSError("a console request must be one line")
    if system.WINDOWS and path.parent == PIPE_DIR:
        return _reply(_pipe_request(path, line, limit))
    family = WINDOWS_AF_UNIX if system.WINDOWS else socket.AF_UNIX
    with socket.socket(family, socket.SOCK_STREAM) as connection:
        connection.settimeout(limit)
        connect(connection, path, limit)
        return exchange(connection, line)


def exchange(connection: socket.socket, line: str) -> tuple[bool, str]:
    """Send one request on a connected stream and read its response through EOF."""
    connection.sendall(f"{line}\n".encode())
    chunks = []
    while chunk := connection.recv(65536):
        chunks.append(chunk)
    return _reply(b"".join(chunks))


def _reply(data: bytes) -> tuple[bool, str]:
    status, _, body = data.decode(errors="replace").partition("\n")
    return status == "ok", body


def live_arguments(parser: argparse.ArgumentParser) -> None:
    parser.add_argument(
        "what",
        choices=("tree", "png", "do", "quit"),
        help="what to ask the app; quit ends it as closing its window does",
    )
    parser.add_argument(
        "action", nargs="?", help="with `do`: an action, as `--do` takes one"
    )
    parser.add_argument(
        "--app", type=int, help="the app's process id, when several are running"
    )


def run_live(args: argparse.Namespace) -> int:
    from .. import console

    return console.run_live_compat(args.what, args.action, args.app)


def release_socket_paths(binary: Path) -> list[int]:
    """The offsets in `binary` where the legacy socket's file name appears."""
    return [match.start() for match in SOCKET_NAME.finditer(binary.read_bytes())]


def run_release_socket(_args: argparse.Namespace) -> int:
    """Builds the release app and fails when its binary names a legacy live socket."""
    from .app import build_release  # app imports this module.
    from .packaging import RELEASE_BINARY

    if build_release() != 0:
        return deps.CANNOT_RUN
    binary = RELEASE_BINARY
    found = release_socket_paths(binary)
    if found:
        print(
            f"release-socket: FAILED: {binary} contains a path starting 'vellum-client-' at {found[:5]}"
        )
        return 1
    print(f"release-socket: passed: {binary} has no legacy live socket path")
    return 0
