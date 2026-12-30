"""A Claude Code hook that answers an oversized read of a Rust file with the file's outline.

Workers read ranges of several hundred lines to find a few definitions, and every later request
of the session reads those lines again. This hook runs before each Bash and Read call
(`.claude/settings.json`, `PreToolUse`). When a call would print over `LIMIT` bytes of one Rust
file with `cat`, `sed -n`, `head`, `tail` or the Read tool, the hook refuses it and gives the
outline of those lines, so the next request can ask `just code show` for the definitions it
needs. `FULL_READ=1` in a shell command turns the hook off for that command.

It judges each read of a command alone, so several narrow reads sent together pass. It lets
through whatever it cannot size: a pipe, a redirect, a variable, a glob or a here-document. It
also lets through lines with fewer than `ITEMS` items, where an outline would not help.

It uses only the standard library, so it runs with the system `python3`, without starting `uv`.
An error in it never stops a call.
"""

from __future__ import annotations

import json
import re
import shlex
import sys
from pathlib import Path
from typing import Optional, Tuple

if __package__ in (None, ""):
    # Run as a script. This directory itself must stay off the path: its `secrets.py` would
    # replace the standard library's.
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from vellum_tools.rust_items import bounded, outline, parse

# About 5,000 tokens of Rust.
LIMIT: int = 12_000
OUTLINE_CHARS: int = 5_000
ITEMS: int = 3
OVERRIDE: str = "FULL_READ=1"
# The most lines the Read tool returns when it is given no limit.
READ_LINES: int = 2_000
OPERATORS: str = ";&|()<>\n"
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


def refusal(read: Read) -> str | None:
    """Why this read is refused, with the outline of its lines, or None to let it through."""
    name, first, last = read
    path = Path(name)
    if not path.is_file():
        return None
    text = path.read_text(encoding="utf-8")
    lines = text.split("\n")
    last = len(lines) if last is None else min(last, len(lines))
    size = sum(len(line.encode()) + 1 for line in lines[first - 1 : last])
    if size <= LIMIT:
        return None
    listed = outline(parse(text), first, last)
    if len(listed) < ITEMS:
        return None
    body = bounded(listed, OUTLINE_CHARS, f"just code outline {path.name}")
    return (
        f"Not run: lines {first}-{last} of {name} are {size:,} bytes, and every later "
        "request would read them again. Their outline is below. Print the definitions you "
        "need with `just code show <name> <Owner::name> <file.rs:line> ...`, or read a range "
        f"under {LIMIT:,} bytes. If you need all of it, put `{OVERRIDE}` before a shell "
        f"read. Send the rest of this command again.\n{body}"
    )


def decide(event: dict[str, object]) -> str | None:
    given = event.get("tool_input")
    if not isinstance(given, dict):
        return None
    cwd = Path(str(event.get("cwd") or "."))
    reads: list[Read] = []
    if event.get("tool_name") == "Bash":
        reads = shell_reads(str(given.get("command") or ""), cwd)
    elif event.get("tool_name") == "Read":
        name = str(given.get("file_path") or "")
        if name.endswith(".rs"):
            first = max(int(given.get("offset") or 1), 1)
            count = int(given.get("limit") or READ_LINES)
            reads = [(str(cwd / name), first, first + count - 1)]
    for read in reads:
        reason = refusal(read)
        if reason is not None:
            return reason
    return None


def main() -> int:
    """Read the hook event from stdin and print a refusal as hook JSON when one applies."""
    try:
        event = json.load(sys.stdin)
        reason = decide(event) if isinstance(event, dict) else None
    except (ValueError, OSError, TypeError, IndexError, RecursionError):
        return 0
    if reason is not None:
        output = {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": reason,
            }
        }
        print(json.dumps(output, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
