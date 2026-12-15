"""Terminal input and rendering for the running app's Rust LineEditor."""

from __future__ import annotations

import codecs
import json
import os
import secrets
import select
import sys
from collections.abc import Callable, Iterator
from contextlib import contextmanager, suppress
from pathlib import Path

from . import system
from .client import live

KEYS = {
    "\x01": "CtrlA",
    "\x03": "CtrlC",
    "\x05": "CtrlE",
    "\x08": "Backspace",
    "\t": "Tab",
    "\n": "Enter",
    "\x0b": "CtrlK",
    "\x0c": "CtrlL",
    "\r": "Enter",
    "\x12": "CtrlR",
    "\x15": "CtrlU",
    "\x17": "CtrlW",
    "\x19": "CtrlY",
    "\x1b": "Escape",
    "\x7f": "Backspace",
    "\x1b[A": "Up",
    "\x1b[B": "Down",
    "\x1b[C": "Right",
    "\x1b[D": "Left",
    "\x1b[F": "End",
    "\x1b[H": "Home",
    "\x1b[3~": "Delete",
    "\x1b[Z": "BackTab",
    "\x1b[1;3D": "AltLeft",
    "\x1b[1;5D": "AltLeft",
    "\x1b[1;3C": "AltRight",
    "\x1b[1;5C": "AltRight",
    "\x1bb": "AltB",
    "\x1bf": "AltF",
    "\x1b\x7f": "AltBackspace",
}
WINDOWS_KEYS = {
    "H": "Up",
    "P": "Down",
    "K": "Left",
    "M": "Right",
    "G": "Home",
    "O": "End",
    "S": "Delete",
    "\x0f": "BackTab",
    "s": "AltLeft",
    "t": "AltRight",
}


def _unix_key(fd: int) -> str:
    decoder = codecs.getincrementaldecoder("utf-8")("replace")
    while raw := os.read(fd, 1):
        key = decoder.decode(raw)
        if key:
            break
    else:
        return ""
    if key != "\x1b":
        return key
    while select.select([fd], [], [], 0.05)[0]:
        raw = os.read(fd, 1)
        if not raw:
            break
        key += raw.decode(errors="replace")
        if key == "\x1b[200~":
            pasted = bytearray()
            while not pasted.endswith(b"\x1b[201~"):
                if not (raw := os.read(fd, 1)):
                    return ""
                pasted.extend(raw)
            return "Paste " + pasted[:-6].decode(errors="replace")
        if key != "\x1b[" and (key[-1].isalpha() or key[-1] in "~\x7f"):
            break
    return key


def _windows_key() -> str:
    import msvcrt

    get = msvcrt.getwch  # pyre-ignore[16]: Windows only
    key = get()
    if key in ("\x00", "\xe0"):
        return WINDOWS_KEYS.get(get(), "\x00")
    return key


@contextmanager
def _terminal() -> Iterator[Callable[[], str]]:
    if system.WINDOWS:
        yield _windows_key
        return
    import termios
    import tty

    fd = sys.stdin.fileno()
    saved = termios.tcgetattr(fd)
    try:
        tty.setraw(fd)
        sys.stdout.write("\x1b[?2004h")
        yield lambda: _unix_key(fd)
    finally:
        termios.tcsetattr(fd, termios.TCSADRAIN, saved)
        sys.stdout.write("\x1b[?2004l")
        sys.stdout.flush()


def _write(text: str) -> None:
    sys.stdout.write(text)
    sys.stdout.flush()


def prompt(path: Path, send: Callable[[str], tuple[bool, str]]) -> int:
    """Each terminal gets its own buffer and shares the app profile's command history."""
    session = secrets.randbits(64)
    prefix = f"edit {session} "
    try:
        with _terminal() as read_key:
            _write("vellum> ")
            empty = True
            while True:
                key = read_key()
                if not key or (key == "\x04" and empty):
                    _write("\r\n")
                    break
                if key == "\x04":
                    key = "Delete"
                key = KEYS.get(key, key)
                if not key.isprintable() and not key.startswith("Paste "):
                    continue
                ok, body = live.request(path, prefix + json.dumps(key))
                if not ok:
                    raise OSError(body)
                state = json.loads(body)
                if state.get("close"):
                    _write("\r\n")
                    break
                if state.get("clear"):
                    _write("\x1b[2J\x1b[H")
                if "submit" in state:
                    line = state["submit"]
                    _write(f"\r\x1b[Jvellum> {line}\r\n")
                    if line.strip():
                        accepted, reply = send(line)
                        if reply or not accepted:
                            _write((reply or "error").replace("\n", "\r\n") + "\r\n")
                empty = not state["buffer"] and "search" not in state
                if "search" in state:
                    _write(
                        f"\r\x1b[J(reverse-i-search) '{state['search']}': {state['match'] or ''}"
                    )
                    continue
                ghost = state["ghost"] or ""
                cursor = state["after"] + len(ghost)
                text = f"\r\x1b[Jvellum> {state['buffer']}\x1b[90m{ghost}\x1b[0m"
                if cursor:
                    text += f"\x1b[{cursor}D"
                if state.get("menu"):
                    text += f"\x1b7\r\n{state['menu']}\x1b8"
                _write(text)
    finally:
        with suppress(OSError):
            live.request(path, prefix + '"Disconnect"', limit=1)
    return 0
