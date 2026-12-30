"""A Claude Code hook that answers oversized reads of Rust files with an outline.

Workers read ranges of several hundred lines to find a few definitions, and every later request
of the session reads those lines again. This hook runs before each Bash and Read call
(`.claude/settings.json`, `PreToolUse`) and sizes what the call prints of Rust files with `cat`,
`sed -n`, `head`, `tail` or the Read tool. It refuses the call, and gives an outline so that the
next request can ask `just code show` for the definitions it needs, in three cases:

- The call prints over `LIMIT` bytes of one file, in one range or several.
- The call prints over `CALL_LIMIT` bytes of all its Rust files together.
- With what the session has already read of a file, the call passes `LIMIT` bytes of it. The
  count of a file starts again when the file changes and after a refusal, so a session is told
  once for each `LIMIT` bytes. A read of at most `SHORT` lines, such as an edit needs, is
  counted but never refused for this reason.

The first time a session reads or searches a Rust file without having used `just code`, the hook
lets the call through and adds a note about the command. A subagent is counted apart from the
session that started it. Some subagents, such as Explore, never load `AGENTS.md`, so the note is
the only place they hear of it.

`FULL_READ=1` in a shell command turns the hook off for that command. The hook lets through
whatever it cannot size: a pipe, a redirect, a variable, a glob or a here-document. It also lets
through files with fewer than `ITEMS` items in the lines read, where an outline would not help.

What each session has read is a small file in the system's temporary directory. The hook uses
only the standard library, so it runs with the system `python3`, without starting `uv`. An error
in it never stops a call.
"""

from __future__ import annotations

import json
import os
import re
import shlex
import sys
import tempfile
from pathlib import Path
from typing import Optional, Tuple

if __package__ in (None, ""):
    # Run as a script. This directory itself must stay off the path: its `secrets.py` would
    # replace the standard library's.
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from vellum_tools.rust_items import bounded, outline, parse

# About 5,000 tokens of Rust.
LIMIT: int = 12_000
# About 10,000 tokens, for all the Rust files of one call.
CALL_LIMIT: int = 24_000
SHORT: int = 30
OUTLINE_CHARS: int = 5_000
ITEMS: int = 3
OVERRIDE: str = "FULL_READ=1"
# The most lines the Read tool returns when it is given no limit.
READ_LINES: int = 2_000
OPERATORS: str = ";&|()<>\n"
# A command that prints or searches a Rust file by name, whether or not its output is sized.
TOUCHES: re.Pattern[str] = re.compile(
    r"\b(?:cat|sed -n|head|tail|grep|rg|awk)\b[^|;&\n]*\.rs\b"
)
USES_CODE: re.Pattern[str] = re.compile(r"\bjust code\b")
NOTE: str = (
    "`AGENTS.md`, the instructions of this repository, says to read Rust with `just code` in "
    "the main session and in subagents, because it costs far less than line ranges: "
    "`just code outline <file>` lists a file's items, `just code show <name> <Owner::name> "
    "<file.rs:line> ...` prints whole definitions, and `just code uses <name> ...` lists where "
    "a name occurs. Use it for your next reads. Keep `sed -n` and the Read tool for the short "
    "range that an edit needs."
)
RANGE: re.Pattern[str] = re.compile(r"(\d+)(?:,(\d+|\$))?p")

# A file and the first and last line read from it; no last line means the end of the file. Python
# 3.9 evaluates this line, so it cannot use `int | None`.
Read = Tuple[str, int, Optional[int]]


def segments(command: str) -> list[list[str]]:
    """The simple commands of a shell command whose output goes to the caller."""
    lexer = shlex.shlex(command, posix=True, punctuation_chars=OPERATORS)
    lexer.whitespace = " \t\r"
    lexer.whitespace_split = True
    lexer.commenters = ""
    found: list[list[str]] = []
    words: list[str] = []
    piped = False
    for token in [*lexer, ";"]:
        if token.strip(OPERATORS):
            words.append(token)
            continue
        pipes = token.strip("\n") in ("|", "|&")
        redirects = "<" in token or ">" in token
        if words and not (pipes or redirects or piped):
            found.append(words)
        words = []
        piped = pipes or redirects
    return found


def ranges(words: list[str]) -> list[Read]:
    """The files and lines that one `cat`, `sed -n`, `head` or `tail` prints."""
    program, rest = words[0], words[1:]
    files = [w for w in rest if w.endswith(".rs")]
    options = [w for w in rest if not w.endswith(".rs")]
    if program == "cat" and all(o in ("-n", "--") for o in options):
        return [(f, 1, None) for f in files]
    if program == "sed" and "-n" in options:
        script = ";".join(o for o in options if o not in ("-n", "-e"))
        parts = [p.strip() for p in script.split(";") if p.strip()]
        found: list[Read] = []
        for part in parts:
            match = RANGE.fullmatch(part)
            if match is None:
                return []
            first, last = int(match[1]), match[2]
            end = None if last == "$" else int(last or first)
            found.extend((f, first, end) for f in files)
        return found
    if program in ("head", "tail"):
        count = re.fullmatch(r"-(?:n ?)?(\+?\d+)", " ".join(options))
        if count is None:
            return []
        if program == "head" and not count[1].startswith("+"):
            return [(f, 1, int(count[1])) for f in files]
        if program == "tail" and count[1].startswith("+"):
            return [(f, int(count[1]), None) for f in files]
    return []


def shell_reads(command: str, cwd: Path) -> list[Read]:
    if OVERRIDE in command or "<<" in command:
        return []
    found: list[Read] = []
    for words in segments(command):
        if words[0] == "cd" and len(words) == 2:
            cwd = cwd / Path(words[1]).expanduser()
            continue
        found.extend((str(cwd / f), a, b) for f, a, b in ranges(words))
    return found


class Session:
    """What one session, or one subagent, has read so far, kept between runs of the hook."""

    def __init__(self, event: dict[str, object]) -> None:
        name = f"{event.get('session_id') or ''}-{event.get('agent_id') or ''}"
        self.path: Path | None = None
        self.told: bool = False
        # For each file, its modification time and the lines read since then.
        self.files: dict[str, tuple[int, list[list[int]]]] = {}
        if name == "-":
            return
        directory = Path(tempfile.gettempdir()) / "vellum-read-guard"
        self.path = directory / (re.sub(r"[^\w-]", "_", name) + ".json")
        try:
            stored = json.loads(self.path.read_text(encoding="utf-8"))
            self.told = bool(stored["told"])
            self.files = {f: (int(t), list(r)) for f, (t, r) in stored["files"].items()}
        except (OSError, ValueError, KeyError, TypeError, AttributeError):
            pass

    def save(self) -> None:
        path = self.path
        if path is None:
            return
        try:
            path.parent.mkdir(exist_ok=True)
            # Calls sent together run this hook at the same time, so replace the file whole.
            with tempfile.NamedTemporaryFile(
                "w", dir=path.parent, delete=False, encoding="utf-8"
            ) as out:
                json.dump({"told": self.told, "files": self.files}, out)
            Path(out.name).replace(path)
        except OSError:
            pass


class File:
    """One Rust file that a call reads, and the ranges the call reads of it."""

    def __init__(self, name: str) -> None:
        self.name: str = name
        self.path: Path = Path(name)
        self.changed: int = self.path.stat().st_mtime_ns
        self.text: str = self.path.read_text(encoding="utf-8")
        self.sizes: list[int] = [
            len(line.encode()) + 1 for line in self.text.split("\n")
        ]
        self.ranges: list[list[int]] = []

    def add(self, first: int, last: int | None) -> None:
        end = len(self.sizes) if last is None else min(last, len(self.sizes))
        if first <= end:
            self.ranges.append([max(first, 1), end])

    def lines(self, before: list[list[int]] | None = None) -> set[int]:
        spans = [*self.ranges, *(before or [])]
        return {n for first, last in spans for n in range(first, last + 1)}

    def size(self, before: list[list[int]] | None = None) -> int:
        """The bytes of the lines read, counting a line once."""
        lines = self.lines(before)
        return sum(self.sizes[n - 1] for n in lines if n <= len(self.sizes))

    def outline(self) -> list[str]:
        """The items in the lines this call reads."""
        items = parse(self.text)
        found: dict[str, None] = {}
        for first, last in sorted(self.ranges):
            found.update(dict.fromkeys(outline(items, first, last)))
        return list(found)


def refuse(why: str, files: list[File]) -> str | None:
    """The refusal with the outlines of the lines the call reads, or None when they hold too
    few items for an outline to help."""
    listed = [(file, file.outline()) for file in files]
    if sum(len(items) for _, items in listed) < ITEMS:
        return None
    share = OUTLINE_CHARS // len(listed)
    body = "\n".join(
        f"{file.name}\n" + bounded(items, share, f"just code outline {file.path.name}")
        for file, items in listed
    )
    return (
        f"Not run: {why}, and every later request would read them again. Their outline is "
        "below. Print the definitions you need with `just code show <name> <Owner::name> "
        "<file.rs:line> ...`, or read only the range that an edit needs. If you need all of "
        f"it, put `{OVERRIDE}` before a shell read. Send the rest of this command again.\n"
        f"{body}"
    )


def judge(files: list[File], session: Session) -> str | None:
    """Why this call is refused, or None. Counts what a call that passes reads."""
    for file in files:
        if file.size() > LIMIT:
            reason = refuse(
                f"the lines of {file.name} are {file.size():,} bytes", [file]
            )
            if reason is not None:
                return reason
    total = sum(file.size() for file in files)
    if total > CALL_LIMIT:
        reason = refuse(
            f"the lines of these {len(files)} Rust files are {total:,} bytes together",
            files,
        )
        if reason is not None:
            return reason
    for file in files:
        changed, before = session.files.get(file.name, (0, []))
        if changed != file.changed or file.size() > LIMIT:
            continue
        size = file.size(before)
        if size > LIMIT and len(file.lines()) > SHORT:
            reason = refuse(
                f"with these lines, this session would have read {size:,} bytes of "
                f"{file.name} in pieces",
                [file],
            )
            if reason is not None:
                del session.files[file.name]
                return reason
    for file in files:
        changed, before = session.files.get(file.name, (0, []))
        kept = before if changed == file.changed else []
        session.files[file.name] = (file.changed, [*kept, *file.ranges])
    return None


def decide(event: dict[str, object]) -> tuple[str | None, str | None]:
    """The refusal of a call, and the note to add to a call that passes."""
    given = event.get("tool_input")
    if not isinstance(given, dict):
        return None, None
    cwd = Path(str(event.get("cwd") or "."))
    reads: list[Read] = []
    touches = uses_code = False
    if event.get("tool_name") == "Bash":
        command = str(given.get("command") or "")
        uses_code = USES_CODE.search(command) is not None
        touches = "<<" not in command and TOUCHES.search(command) is not None
        try:
            reads = shell_reads(command, cwd)
        except ValueError:
            # A command that `shlex` cannot split, such as one with an open quote.
            reads = []
    elif event.get("tool_name") == "Read":
        name = str(given.get("file_path") or "")
        if name.endswith(".rs"):
            touches = True
            first = max(int(given.get("offset") or 1), 1)
            count = int(given.get("limit") or READ_LINES)
            reads = [(str(cwd / name), first, first + count - 1)]
    if not (touches or uses_code or reads):
        return None, None
    files: dict[str, File] = {}
    for name, first, last in reads:
        name = os.path.normpath(name)
        if name not in files:
            if not Path(name).is_file():
                continue
            files[name] = File(name)
        files[name].add(first, last)
    session = Session(event)
    reason = judge(list(files.values()), session)
    note = None
    if touches and not uses_code and not session.told and reason is None:
        note = NOTE
    session.told = True
    session.save()
    return reason, note


def main() -> int:
    """Read the hook event from stdin and print a refusal or a note as hook JSON when one applies."""
    try:
        event = json.load(sys.stdin)
        reason, note = decide(event) if isinstance(event, dict) else (None, None)
    except (ValueError, OSError, TypeError, IndexError, RecursionError):
        return 0
    output: dict[str, str] = {"hookEventName": "PreToolUse"}
    if reason is not None:
        output["permissionDecision"] = "deny"
        output["permissionDecisionReason"] = reason
    elif note is not None:
        output["additionalContext"] = note
    else:
        return 0
    print(json.dumps({"hookSpecificOutput": output}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
