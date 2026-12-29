"""The card-names check: no card name in the kernel, rules, session or generic search.

Generic code works from definitions and the protocol. The check compares each generic
file's count of card names with `data/card-names-allowlist.json`, the
project's burn-down list: a count may only fall, and a file the list lacks may not appear. The
list's second section names the one-card mechanics by identifier, so their removal is tracked.

Two rules keep the check from failing a change that only adds a card:

- It looks for the name of every card in the card store, implemented or not, so implementing a
  card never changes what it finds.
- It looks only for names of several words. Thousands of cards are named by one ordinary word,
  such as Remove, Run or Library, and text can't show whether such a word means the card. Code
  that looks up one of those cards through its constant, as in `names::PONDER`, is still found.
"""

from __future__ import annotations

import ast
import io
import json
import re
import sys
import tokenize
from collections import defaultdict
from collections.abc import Iterable, Sequence
from pathlib import Path

from . import card_store, paths
from .card_names_lex import lex_c_like

ALLOWLIST: Path = paths.REPO / "data" / "card-names-allowlist.json"

# The generic code, as directories under the repository root. `expert` and `frozen` are the
# expert system and its frozen copy, which this project leaves alone.
SCOPE = (
    "engine/crates/vellum_card/src",
    "engine/crates/vellum_card_text/src",
    "engine/crates/vellum_card_build/src",
    "engine/crates/vellum_kernel/src",
    "engine/crates/vellum_rules/src",
    "engine/crates/vellum_engine/src",
    "engine/crates/vellum_engine_large/src",
    "engine/crates/vellum_save/src",
    "engine/crates/vellum_session/src",
    "engine/crates/vellum_view/src",
    "engine/crates/vellum_scenario/src",
    "engine/crates/vellum_scenario_types/src",
    "engine/crates/vellum_search/src",
    "tools/src/vellum_tools",
)
EXEMPT_DIRECTORIES = {
    "expert",
    "frozen",
    "overlay",
    "tests",
    "generated",
    "node_modules",
}
SUFFIXES = {".rs", ".ts", ".tsx", ".py"}
# Rust test modules living in their own files, and the TypeScript spelling of one.
TEST_FILE: re.Pattern[str] = re.compile(
    r"(^|[_.])tests?\.(rs|tsx?)$|_tests\.rs$|^test_.*\.py$"
)

# A card's name is one or more words; a word has its apostrophes inside, as in Aang's.
WORD: re.Pattern[str] = re.compile(r"\w+(?:['’]\w+)*")
# A name given as a constant of `vellum_cards::names` or a deck of `vellum_cards::decks`.
CONSTANT_PATH: re.Pattern[str] = re.compile(r"\b(names|decks)::([A-Z][A-Z0-9_]*)\b")


def blank_test_items(code: str, skeleton: str) -> str:
    """`code` without the items under `#[cfg(test)]` (a test module, a helper)."""
    chars = list(code)
    for m in re.finditer(r"#\[cfg\(test\)\]", skeleton):
        j = m.end()
        stop = len(skeleton)
        while j < len(skeleton) and skeleton[j] not in "{;":
            j += 1
        if j < len(skeleton) and skeleton[j] == "{":
            depth = 0
            for k in range(j, len(skeleton)):
                depth += {"{": 1, "}": -1}.get(skeleton[k], 0)
                if depth == 0:
                    stop = k + 1
                    break
        elif j < len(skeleton):
            stop = j + 1
        _blank_span(chars, m.start(), stop)
    return "".join(chars)


def _blank_span(chars: list[str], start: int, end: int) -> None:
    for i in range(start, end):
        if chars[i] != "\n":
            chars[i] = " "


def _node_bounds(node: ast.AST) -> tuple[int, int, int, int] | None:
    lineno = getattr(node, "lineno", None)
    col_offset = getattr(node, "col_offset", None)
    end_lineno = getattr(node, "end_lineno", None)
    end_col_offset = getattr(node, "end_col_offset", None)
    if (
        lineno is None
        or col_offset is None
        or end_lineno is None
        or end_col_offset is None
    ):
        return None
    return lineno, col_offset, end_lineno, end_col_offset


def _blank_node_span(blanked: list[list[str]], node: ast.AST) -> None:
    bounds = _node_bounds(node)
    if bounds is None:
        return
    lineno, col_offset, end_lineno, end_col_offset = bounds
    for r in range(lineno - 1, end_lineno):
        a = col_offset if r == lineno - 1 else 0
        b = end_col_offset if r == end_lineno - 1 else len(blanked[r])
        _blank_span(blanked[r], a, min(b, len(blanked[r])))


def python_code(source: str) -> str:
    """Python `source` without comments and docstrings."""
    lines = source.splitlines(keepends=True)
    blanked: list[list[str]] = [list(line) for line in lines]

    for t in tokenize.generate_tokens(io.StringIO(source).readline):
        if t.type == tokenize.COMMENT:
            row, start = t.start
            end = t.end[1]
            blanked[row - 1][start:end] = " " * (end - start)
    tree = ast.parse(source)
    for node in ast.walk(tree):
        if isinstance(
            node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)
        ):
            if ast.get_docstring(node, clean=False) is not None:
                _blank_node_span(blanked, node.body[0])
    return "".join("".join(row) for row in blanked)


def code_of(path: Path) -> str:
    """What of `path` counts: its code and string literals, not comments or test items."""
    source = path.read_text(errors="replace")
    if path.suffix == ".py":
        return python_code(source)
    code, skeleton = lex_c_like(source, rust=path.suffix == ".rs")
    if path.suffix != ".rs":
        return code
    return blank_test_items(code, skeleton)


def in_scope_files(root: Path) -> list[Path]:
    """The source files under the scope's directories, as paths under `root`, sorted."""
    found: list[Path] = []
    for directory in SCOPE:
        base = root / directory
        for path in sorted(base.rglob("*")) if base.is_dir() else []:
            parts = path.relative_to(base).parts
            if (
                path.is_file()
                and path.suffix in SUFFIXES
                and not EXEMPT_DIRECTORIES.intersection(parts[:-1])
                and not TEST_FILE.search(path.name)
            ):
                found.append(path)
    return found


class NameIndex:
    """The card names of several words, found in a line by the word each begins with: a lookup
    per word of the line, not a scan for every name, so 50,000 names cost no more than 47.
    """

    def __init__(self, names: Iterable[str]) -> None:
        self.by_first_word: dict[str, list[str]] = defaultdict(list)
        for name in names:
            words = WORD.findall(name)
            if len(words) > 1:
                self.by_first_word[words[0]].append(name)
        for candidates in self.by_first_word.values():
            candidates.sort(key=len, reverse=True)

    def in_line(self, line: str) -> list[str]:
        """The names a line holds, in order: each name at a word boundary, the longest first
        where several begin at one place (Jace, the Mind Sculptor over Jace)."""
        found: list[tuple[int, str]] = []
        for word in WORD.finditer(line):
            for name in self.by_first_word.get(word.group(0), ()):
                start = word.start()
                end = start + len(name)
                if not line.startswith(name, start):
                    continue
                if end < len(line) and (line[end].isalnum() or line[end] == "_"):
                    continue
                # A hyphenated compound such as `Jump-start` is one word, not the card `Jump`.
                if (
                    start >= 2
                    and line[start - 1] == "-"
                    and (line[start - 2].isalnum() or line[start - 2] == "_")
                ) or (
                    end + 1 < len(line)
                    and line[end] == "-"
                    and (line[end + 1].isalnum() or line[end + 1] == "_")
                ):
                    continue
                found.append((start, name))
                break
        found += [(m.start(), m.group(0)) for m in CONSTANT_PATH.finditer(line)]
        return [name for _, name in sorted(found)]


def all_card_names() -> list[str]:
    """The name of every card in the card store, implemented or not."""
    with card_store.Store() as store:
        return store.names("card")


def _in_scope_rel(rel: str) -> bool:
    for directory in SCOPE:
        prefix = f"{directory}/"
        if rel.startswith(prefix):
            rest = rel.removeprefix(prefix)
            parts = rest.split("/")
            return (
                Path(rest).suffix in SUFFIXES
                and not EXEMPT_DIRECTORIES.intersection(parts[:-1])
                and not TEST_FILE.search(parts[-1])
            )
    return False


def scan(
    root: Path, index: NameIndex, only: Sequence[str] | None = None
) -> dict[str, list[tuple[int, str]]]:
    """Each in-scope file under `root` that names a card, by its path from `root`, with the
    line and name of each hit."""
    if only is None:
        paths_to_scan = in_scope_files(root)
    else:
        paths_to_scan = [
            root / rel
            for rel in sorted(set(only))
            if _in_scope_rel(rel) and (root / rel).is_file()
        ]
    hits: dict[str, list[tuple[int, str]]] = {}
    for path in paths_to_scan:
        file_hits = [
            (number, name)
            for number, line in enumerate(code_of(path).splitlines(), 1)
            for name in index.in_line(line)
        ]
        if file_hits:
            hits[path.relative_to(root).as_posix()] = file_hits
    return hits


# One-card mechanics by identifier, `Type::member`. A member exists when a `struct`, `enum`,
# `impl` or `trait` block of `Type` mentions it.
def rust_sources(root: Path) -> list[str]:
    """Every crate's Rust source with comments and literals blanked, tests included."""
    return [
        lex_c_like(p.read_text(errors="replace"), rust=True)[1]
        for p in sorted((root / "engine" / "crates").glob("*/src/**/*.rs"))
        if not EXEMPT_DIRECTORIES.intersection(p.parts[:-1])
    ]


def blocks_of(sources: list[str], type_name: str) -> list[str]:
    """The bodies of the items `struct`, `enum`, `impl` and `trait` of `type_name`."""
    header = re.compile(
        rf"\b(?:struct|enum|trait|impl(?:<[^>]*>)?(?:\s+\w+\s+for)?)\s+{re.escape(type_name)}\b[^{{;]*\{{"
    )
    bodies: list[str] = []
    for skeleton in sources:
        for m in header.finditer(skeleton):
            depth = 0
            for k in range(m.end() - 1, len(skeleton)):
                depth += {"{": 1, "}": -1}.get(skeleton[k], 0)
                if depth == 0:
                    bodies.append(skeleton[m.end() : k])
                    break
    return bodies


def missing_mechanics(listed: list[str], sources: list[str]) -> list[str]:
    """The listed `Type::member` identifiers that no longer exist."""
    missing = []
    for identifier in listed:
        type_name, _, member = identifier.partition("::")
        pattern = re.compile(rf"(?<!\w){re.escape(member)}(?!\w)")
        if not any(pattern.search(b) for b in blocks_of(sources, type_name)):
            missing.append(identifier)
    return missing


def load_allowlist(path: Path = ALLOWLIST) -> tuple[dict[str, int], list[str]]:
    """The allowlist's card-name counts by path, and its one-card mechanics."""
    data = json.loads(path.read_text())
    return {str(p): int(c) for p, c in data["names"].items()}, [
        str(m) for m in data["mechanics"]
    ]


def problems(
    hits: dict[str, list[tuple[int, str]]],
    allowed: dict[str, int],
    listed: list[str],
    sources: list[str],
) -> list[str]:
    """Why the allowlist and the code disagree, one line each; none when they agree."""
    found: list[str] = []
    for path, file_hits in sorted(hits.items()):
        count = len(file_hits)
        shown = "; ".join(f"{n}: {name}" for n, name in file_hits[:5])
        if path not in allowed:
            found.append(
                f"{path}: names {count} card(s) ({shown}) and is not on the allowlist: "
                "generic code names no card"
            )
        elif count > allowed[path]:
            found.append(
                f"{path}: {count} card names, up from {allowed[path]} on the allowlist "
                f"({shown}): generic code names no card"
            )
    for path, count in sorted(allowed.items()):
        have = len(hits.get(path, []))
        if have < count:
            found.append(
                f"{path}: {have} card names, below the allowlist's {count}: "
                + ("remove the entry" if have == 0 else f"lower it to {have}")
                + f" in {ALLOWLIST.relative_to(paths.REPO)}"
            )
    for identifier in missing_mechanics(listed, sources):
        found.append(
            f"{identifier}: gone from the code but still listed under mechanics: remove it "
            f"from {ALLOWLIST.relative_to(paths.REPO)}"
        )
    return found


def current_index() -> NameIndex:
    return NameIndex(all_card_names())


def check(
    root: Path,
    allowlist: Path,
    index: NameIndex,
    shrink: bool = False,
    only: Sequence[str] | None = None,
) -> list[str]:
    """What is wrong with the code under `root` against the `allowlist` file. With `shrink`
    the file is first lowered to what the code has: only down, so a count that rose, or a new
    file, still fails. When `only` is given, only those repository-relative paths are checked
    against the allowlist."""
    allowed, listed = load_allowlist(allowlist)
    if only is not None and not shrink and not listed:
        subset = {
            rel: allowed[rel]
            for rel in sorted(set(only))
            if rel in allowed and _in_scope_rel(rel)
        }
        hits = scan(root, index, only=only)
        return problems(hits, subset, [], [])
    hits = scan(root, index)
    sources = rust_sources(root) if listed else []
    if shrink:
        allowed = {
            p: min(c, len(hits[p])) for p, c in sorted(allowed.items()) if p in hits
        }
        listed = [m for m in listed if m not in missing_mechanics(listed, sources)]
        allowlist.write_text(
            json.dumps({"names": allowed, "mechanics": listed}, indent=2) + "\n"
        )
    return problems(hits, allowed, listed, sources)


def step(*args: str) -> int:
    """The `card-names` check; `--shrink` also lowers the allowlist to what the code has."""
    found = check(paths.REPO, ALLOWLIST, current_index(), "--shrink" in args)
    for line in found:
        print(f"card-names: {line}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(step(*sys.argv[1:]))
