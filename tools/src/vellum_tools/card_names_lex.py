"""Blank the comments and literals of Rust and TypeScript source, for the checks that read code."""

from __future__ import annotations

import re


def lex_c_like(source: str, rust: bool) -> tuple[str, str]:
    """`source` with each comment blanked (`code`), and with each string and character
    literal blanked too (`skeleton`); both keep every character's position and newlines.

    Covers Rust (nested block comments, raw strings) and TypeScript (template literals). A
    `'` is a lifetime in Rust unless a closing one follows within a few characters.
    """
    n = len(source)
    code = list(source)
    skeleton = list(source)

    def blank(chars: list[str], a: int, b: int) -> None:
        for i in range(a, b):
            if chars[i] != "\n":
                chars[i] = " "

    i = 0
    while i < n:
        c = source[i]
        nxt = source[i + 1] if i + 1 < n else ""
        if c == "/" and nxt == "/":
            end = source.find("\n", i)
            end = n if end < 0 else end
            blank(code, i, end)
            blank(skeleton, i, end)
            i = end
        elif c == "/" and nxt == "*":
            depth, j = 1, i + 2
            while j < n and depth:
                if source.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif source.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            blank(code, i, j)
            blank(skeleton, i, j)
            i = j
        elif c == "r" and rust and (m := re.compile(r'r(#*)"').match(source, i)):
            # A raw string: r"...", r#"..."#; no escapes.
            if i and (source[i - 1].isalnum() or source[i - 1] == "_"):
                i += 1
                continue
            close = '"' + m.group(1)
            end = source.find(close, m.end())
            end = n if end < 0 else end + len(close)
            blank(skeleton, i, end)
            i = end
        elif c in '"`' or (c == "'" and not rust):
            # A quote in TypeScript ends at its line's end (JSX text holds stray apostrophes).
            j = i + 1
            while j < n and source[j] != c and (rust or c == "`" or source[j] != "\n"):
                j += 2 if source[j] == "\\" else 1
            j = min(j, n - 1)
            blank(skeleton, i, j + 1)
            i = j + 1
        elif c == "'" and rust:
            # A Rust character literal ('x', '\n', '"'), unless a lifetime ('a).
            m = re.compile(r"'(?:\\.[^']*|[^\\'])'").match(source, i)
            if m:
                blank(skeleton, i, m.end())
                i = m.end()
            else:
                i += 1
        else:
            i += 1
    return "".join(code), "".join(skeleton)
