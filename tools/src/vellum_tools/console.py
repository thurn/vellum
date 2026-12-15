"""`vl console`: run debug console commands against a live app or an offline saved replay.

- `vl console [--pid N] <command line>` sends one command over the running app's console socket.
- `vl console [--pid N]` opens an interactive terminal prompt with history, ghost text, Tab
  completion, and Ctrl+R reverse search, sharing `console_history.txt` with the app.
- `vl console --save <file> <command>...` runs `Game` commands offline through `vellum_cli`.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

from . import paths, system
from .client import live
from .console_editor import (
    HISTORY_FILE_NAME,
    MAX_HISTORY_LINES,
    CompleterFn,
    CompletionItem,
    CompletionResult,
    ConsoleHistory,
    TerminalEditor,
    longest_common_prefix,
)

__all__ = [
    "CompleterFn",
    "CompletionItem",
    "CompletionResult",
    "ConsoleHistory",
    "HISTORY_FILE_NAME",
    "MAX_HISTORY_LINES",
    "TerminalEditor",
    "history_path",
    "longest_common_prefix",
    "register",
    "run",
    "run_live_command",
    "run_live_compat",
    "run_repl",
    "run_save",
    "socket_complete",
]

PROMPT = "vellum> "
GHOST_ANSI = "\x1b[90m"
RESET_ANSI = "\x1b[0m"


def history_path() -> Path:
    """Path to the app's shared `console_history.txt` in the desktop data folder."""
    if system.WINDOWS:
        base = os.environ.get("APPDATA")
        root = Path(base) if base else Path.home() / "AppData" / "Roaming"
        return root / "com.playvellum" / HISTORY_FILE_NAME
    if sys.platform == "darwin":
        return (
            Path.home()
            / "Library"
            / "Application Support"
            / "com.playvellum"
            / HISTORY_FILE_NAME
        )
    xdg = os.environ.get("XDG_DATA_HOME", "")
    if xdg and Path(xdg).is_absolute():
        return Path(xdg) / "com.playvellum" / HISTORY_FILE_NAME
    return Path.home() / ".local" / "share" / "com.playvellum" / HISTORY_FILE_NAME


def _byte_offset_to_char_index(text: str, byte_offset: int) -> int:
    encoded = text.encode("utf-8")
    clamped = max(0, min(byte_offset, len(encoded)))
    return len(encoded[:clamped].decode("utf-8", errors="ignore"))


def _char_index_to_byte_offset(text: str, char_index: int) -> int:
    return len(text[:char_index].encode("utf-8"))


def socket_complete(path: Path, line: str, char_cursor: int) -> CompletionResult:
    """Queries `complete <json_line> <byte_cursor>` over the console socket."""
    byte_cursor = _char_index_to_byte_offset(line, char_cursor)
    wire = f"complete {json.dumps(line)} {byte_cursor}"
    try:
        accepted, body = live.request(path, wire)
    except OSError:
        return CompletionResult(char_cursor, char_cursor, [])
    if not accepted:
        return CompletionResult(char_cursor, char_cursor, [])
    try:
        data = json.loads(body)
    except json.JSONDecodeError:
        return CompletionResult(char_cursor, char_cursor, [])
    replace = data.get("replace", {})
    start = _byte_offset_to_char_index(line, int(replace.get("start", byte_cursor)))
    end = _byte_offset_to_char_index(line, int(replace.get("end", byte_cursor)))
    items = [
        CompletionItem(str(item.get("text", "")), str(item.get("detail", "")))
        for item in data.get("items", [])
    ]
    return CompletionResult(start, end, items)


def _read_unix_key(fd: int) -> str:
    raw = os.read(fd, 1)
    if not raw:
        return "EOF"
    ch = raw.decode("utf-8", errors="replace")
    if ch != "\x1b":
        return ch
    import select

    ready, _, _ = select.select([fd], [], [], 0.05)
    if not ready:
        return "ESC"
    nxt = os.read(fd, 1).decode("utf-8", errors="replace")
    if nxt == "[":
        seq = ""
        for _ in range(4):
            r2, _, _ = select.select([fd], [], [], 0.05)
            if not r2:
                break
            c2 = os.read(fd, 1).decode("utf-8", errors="replace")
            seq += c2
            if c2.isalpha() or c2 == "~":
                break
        return f"CSI:{seq}"
    return f"ALT:{nxt}"


def _render_editor(editor: TerminalEditor, completer: CompleterFn) -> None:
    out = sys.stdout
    search = editor.reverse_search
    if search is not None:
        matched = (
            editor.history.entries[search.matched_index]
            if search.matched_index is not None
            else ""
        )
        prefix = f"(reverse-i-search)`{search.query}': "
        out.write(f"\r\x1b[K{prefix}{matched}")
        out.flush()
        return
    ghost = editor.ghost_text(completer)
    tail = f"{GHOST_ANSI}{ghost}{RESET_ANSI}" if ghost else ""
    out.write(f"\r\x1b[K{PROMPT}{editor.buffer}{tail}")
    total_after = len(editor.buffer) - editor.cursor + len(ghost)
    if total_after > 0:
        out.write(f"\x1b[{total_after}D")
    out.flush()


def _send_command(path: Path, line: str, *, use_ansi: bool) -> tuple[bool, str]:
    verb = "run-ansi" if use_ansi else "run"
    return live.request(path, f"{verb} {line}")


def _run_interactive_unix(path: Path, hist_file: Path) -> int:
    import termios
    import tty

    history = ConsoleHistory()
    history.load_file(hist_file)
    editor = TerminalEditor(history=history)
    completer: CompleterFn = lambda line, cursor: socket_complete(path, line, cursor)
    use_ansi = sys.stdout.isatty()
    print(f"Connected to {path}. Press Ctrl+D to disconnect.")

    fd = sys.stdin.fileno()
    old_settings = termios.tcgetattr(fd)
    try:
        tty.setraw(fd)
        _render_editor(editor, completer)
        while True:
            key = _read_unix_key(fd)
            if (
                key in ("EOF", "\x04")
                and not editor.buffer
                and editor.reverse_search is None
            ):
                sys.stdout.write("\r\n")
                sys.stdout.flush()
                return 0
            if key == "\x04":
                editor.delete()
            elif key in ("\r", "\n"):
                line = editor.submit()
                sys.stdout.write("\r\n")
                sys.stdout.flush()
                if line.strip():
                    history.save_file(hist_file)
                    termios.tcsetattr(fd, termios.TCSADRAIN, old_settings)
                    try:
                        accepted, body = _send_command(path, line, use_ansi=use_ansi)
                    except OSError as error:
                        print(f"console: {error}", file=sys.stderr)
                        return 1
                    finally:
                        tty.setraw(fd)
                    if body:
                        text = body.replace("\n", "\r\n")
                        sys.stdout.write(f"{text}\r\n")
                        sys.stdout.flush()
                    if not accepted and not body:
                        sys.stdout.write("error\r\n")
                        sys.stdout.flush()
            elif key in ("\x03", "ESC"):
                editor.cancel()
            elif key in ("\x7f", "\x08"):
                editor.backspace()
            elif key == "\t":
                editor.tab(completer, backward=False)
                menu = editor.completion_menu
                if menu and len(menu.items) > 1:
                    preview = "  ".join(item.text for item in menu.items[:8])
                    sys.stdout.write(f"\r\n\x1b[K{GHOST_ANSI}{preview}{RESET_ANSI}\r\n")
            elif key == "CSI:Z":
                editor.tab(completer, backward=True)
            elif key == "CSI:A":
                editor.history_up()
            elif key == "CSI:B":
                editor.history_down()
            elif key == "CSI:C":
                editor.move_right(completer)
            elif key == "CSI:D":
                editor.move_left()
            elif key in ("CSI:H", "\x01"):
                editor.move_home()
            elif key in ("CSI:F", "\x05"):
                editor.move_end(completer)
            elif key == "CSI:3~":
                editor.delete()
            elif key == "\x17" or key == "ALT:\x7f":
                editor.kill_word_back()
            elif key == "\x15":
                editor.kill_to_start()
            elif key == "\x0b":
                editor.kill_to_end()
            elif key == "\x19":
                editor.yank()
            elif key == "\x0c":
                sys.stdout.write("\x1b[2J\x1b[H")
            elif key == "\x12":
                editor.start_or_cycle_reverse_search()
            elif key in ("ALT:b", "CSI:1;5D", "CSI:1;3D"):
                editor.word_left()
            elif key in ("ALT:f", "CSI:1;5C", "CSI:1;3C"):
                editor.word_right()
            elif len(key) == 1 and key.isprintable():
                editor.insert(key)
            _render_editor(editor, completer)
    finally:
        termios.tcsetattr(fd, termios.TCSADRAIN, old_settings)
    return 0


def run_repl(path: Path, hist_file: Path | None = None) -> int:
    """Runs an interactive console session against the app at `path`."""
    hist = hist_file or history_path()
    if sys.stdin.isatty() and not system.WINDOWS:
        return _run_interactive_unix(path, hist)
    history = ConsoleHistory()
    history.load_file(hist)
    use_ansi = sys.stdout.isatty()
    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        history.push(line)
        history.save_file(hist)
        try:
            accepted, body = _send_command(path, line, use_ansi=use_ansi)
        except OSError as error:
            print(f"console: {error}", file=sys.stderr)
            return 1
        stream = sys.stdout if accepted else sys.stderr
        if body:
            print(body, file=stream)
    return 0


def run_live_command(
    command: list[str],
    pid: int | None = None,
    *,
    folder: Path | None = None,
) -> int:
    """Sends a console command line to the running app's console socket."""
    try:
        path = live.choose(folder or live.socket_dir(), pid)
    except ValueError as error:
        print(f"console: {error}", file=sys.stderr)
        return 2
    line = " ".join(command)
    try:
        accepted, body = _send_command(path, line, use_ansi=sys.stdout.isatty())
    except OSError as error:
        print(
            f"console: the app at {path} did not answer within {live.LIMIT_S:.0f} s: {error}",
            file=sys.stderr,
        )
        return 1
    if not accepted:
        print(body or "error", file=sys.stderr)
        return 1
    if body:
        print(body)
    return 0


def run_live_compat(what: str, action: str | None, pid: int | None) -> int:
    """Compatibility entry point for `just client live <tree|png|do|quit>`."""
    if (what == "do") != (action is not None):
        print(
            "live: `do` takes an action, and `tree`, `png` and `quit` take none",
            file=sys.stderr,
        )
        return 2
    try:
        path = live.choose(live.socket_dir(), pid)
    except ValueError as error:
        print(f"live: {error}", file=sys.stderr)
        return 2
    line = f"do {action}" if what == "do" else what
    try:
        accepted, body = live.request(path, line)
    except OSError as error:
        print(
            f"live: the app at {path} did not answer within {live.LIMIT_S:.0f} s: {error}",
            file=sys.stderr,
        )
        return 1
    if not accepted:
        print(f"live: {body}", file=sys.stderr)
        return 1
    print(body if what in ("tree", "png") else "done")
    return 0


def run_save(save: Path, command: list[str]) -> int:
    """Build `vellum_cli` and run `console --save <save> <command>...`."""
    build = subprocess.run(
        paths.CLI_BUILD,
        cwd=paths.ENGINE,
        env=paths.run_env(),
    )
    if build.returncode != 0:
        return build.returncode
    binary = system.exe(paths.RUN_TARGET / "debug" / "vellum_cli")
    done = subprocess.run(
        [str(binary), "console", "--save", str(save), *command],
    )
    return done.returncode


def run(args: argparse.Namespace) -> int:
    """Entry point for `vl console`."""
    command: list[str] = list(args.command)
    pid: int | None = getattr(args, "pid", None)
    if args.save:
        if pid is not None:
            print("console: --pid and --save cannot be used together", file=sys.stderr)
            return 2
        if not command:
            print("console: missing command line to run", file=sys.stderr)
            return 2
        return run_save(Path(args.save), command)
    if command:
        return run_live_command(command, pid)
    try:
        path = live.choose(live.socket_dir(), pid)
    except ValueError as error:
        print(f"console: {error}", file=sys.stderr)
        return 2
    return run_repl(path)


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "console",
        help="run debug console commands against a running app or a saved replay",
    )
    p.add_argument(
        "--pid",
        type=int,
        default=None,
        help="process id of the running app, when several are running",
    )
    p.add_argument(
        "--save",
        metavar="FILE",
        help="run Game commands against the saved replay FILE and write an edited copy beside it",
    )
    p.add_argument(
        "command",
        nargs=argparse.REMAINDER,
        help="console command line to run (omit for an interactive prompt)",
    )
    p.set_defaults(func=run)
