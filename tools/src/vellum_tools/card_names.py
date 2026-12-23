"""The card-names check: no card name in the kernel, rules, session or generic search.

Generic code works from definitions and the protocol. The check compares each generic
file's count of card names with `data/card-names-allowlist.json`, the
project's burn-down list: a count may only fall, and a file the list lacks may not appear. The
list's second section names the one-card mechanics by identifier, so their removal is tracked.
"""

from __future__ import annotations

import ast
import io
import json
import re
import sys
import tokenize
from collections import defaultdict
from collections.abc import Iterable
from pathlib import Path
from typing import cast

from . import card_files, cards, paths

ALLOWLIST: Path = paths.REPO / "data" / "card-names-allowlist.json"

# The generic code, as directories under the repository root. `expert` and `frozen` are the
# expert system and its frozen copy, which this project leaves alone.
SCOPE = (
    "engine/crates/vellum_card/src",
    "engine/crates/vellum_card_build/src",
    "engine/crates/vellum_kernel/src",
    "engine/crates/vellum_rules/src",
    "engine/crates/vellum_engine/src",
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

# The basic land types, which are also the basic lands' names; the rules define them
# (CR 205.3i, 305.6), so generic code may use the words. A `names::ISLAND` still counts: it
# looks a card up by name.
BASIC_LAND_TYPES = {"Plains", "Island", "Swamp", "Mountain", "Forest"}

# A card's name is one or more words; a word has its apostrophes inside, as in Aang's.
WORD: re.Pattern[str] = re.compile(r"\w+(?:['’]\w+)*")
# A name given as a constant of `vellum_cards::names` or a deck of `vellum_cards::decks`.
CONSTANT_PATH: re.Pattern[str] = re.compile(r"\b(names|decks)::([A-Z][A-Z0-9_]*)\b")

# Generic engine and rules vocabulary types in Rust whose variants and type names are rules
# concepts, as in `Effect::Regenerate`. Ordinary identifiers, strings and other enums count.
RUST_VOCABULARY_TYPES: tuple[str, ...] = (
    "Candidates",
    "CastingName",
    "Catalog",
    "CounterKind",
    "Designation",
    "Effect",
    "KeywordEffect",
    "PaidCost",
    "Purpose",
    "ReducingKeyword",
    "Shape",
    "ShapeBody",
    "Shaped",
    "Subtype",
)
# These type names are also card identifiers, so only imports from these modules are vocabulary.
RUST_TYPE_MODULES: dict[str, str] = {
    "Status": r"crate|super|(?:crate::)?protocol|vellum_session|vellum_view",
    "Regeneration": r"crate|(?:crate::)?effect|terms|vellum_card",
}
_RUST_TYPE_ALT: str = "|".join(RUST_TYPE_MODULES)
# The check recognizes these variants by their declarations and paths. The contents
# of their match arms, including strings that repeat a variant name, still count.
RUST_REVIEWED_VARIANTS: dict[str, tuple[str, ...]] = {
    "Capability": ("Lifelink", "Replicate"),
    "CastingKind": ("Replicate",),
    "CastingName": ("Replicate",),
    "CastingOption": ("Replicate",),
    "CastStep": ("Replicate",),
    "Continuous": ("Regeneration",),
    "Counter": ("Charge",),
    "CounterKeyword": ("Vanishing",),
    "MarkedAbility": ("Lifelink", "Vigilance"),
    "OptionKind": ("Replicate",),
    "PaidCost": ("Replicate",),
    "Payload": ("Regeneration",),
    "Purpose": ("Replicate",),
}
_RUST_VOCAB_ALT: str = "|".join(RUST_VOCABULARY_TYPES)
RUST_VOCAB_PATH: re.Pattern[str] = re.compile(
    rf"\b({_RUST_VOCAB_ALT})::([A-Za-z_][A-Za-z0-9_]*)\b"
)
RUST_VOCAB_ENUM: re.Pattern[str] = re.compile(
    rf"\benum\s+({_RUST_VOCAB_ALT}|{'|'.join(RUST_REVIEWED_VARIANTS)})\b[^{{;]*\{{"
)
RUST_VOCAB_TYPE_USES: list[re.Pattern[str]] = [
    re.compile(
        rf"\b(?:struct|enum|trait|impl(?:<[^>]*>)?(?:\s+\w+\s+for)?)\s+({_RUST_VOCAB_ALT})\b"
    ),
    re.compile(rf"\buse\s+[A-Za-z0-9_:]+::({_RUST_VOCAB_ALT})\b"),
    re.compile(
        rf"(?:[:<,(]|->)\s*(?:&\s*(?:'[a-z_]+\s+)?(?:mut\s+)?)?({_RUST_VOCAB_ALT})\b"
    ),
    re.compile(rf"\b({_RUST_VOCAB_ALT})\s*\{{"),
    re.compile(rf"\b({_RUST_TYPE_ALT})(?=::)"),
    *(
        re.compile(rf"\b{enum}::({'|'.join(variants)})\b")
        for enum, variants in RUST_REVIEWED_VARIANTS.items()
    ),
    *(
        re.compile(
            rf"(?:\benum\b|(?<!:):|(?<=\w)<|->)\s*(?:&\s*(?:mut\s+)?)?"
            rf"(?:(?:{modules})::)?({name})\b"
        )
        for name, modules in RUST_TYPE_MODULES.items()
    ),
    *(
        re.compile(
            rf"\buse\s+(?:{modules})::(?:\{{(?:\s*\w+\s*,)*\s*)?({name})(?=\s*[,}};])"
        )
        for name, modules in RUST_TYPE_MODULES.items()
    ),
]
PURPOSES_MACRO: re.Pattern[str] = re.compile(r"\bpurposes!\s*\{")
PURPOSES_ENTRY: re.Pattern[str] = re.compile(
    r"([A-Za-z_][A-Za-z0-9_]*)\s*=\s*=>\s*([A-Za-z_][A-Za-z0-9_]*)\b"
)
NUMBERED_KEYWORD_FORMAT: re.Pattern[str] = re.compile(
    r'format!\(\s*"([A-Z][a-z]+)\s+\{(?:n|count|cost|amount)\}(?:"|\s+\()'
)
# A keyword that a card is also named after. The renderer writes it as rules text, alone or
# before its reminder text, so there the string names the keyword.
RENDERED_KEYWORDS = ("Vanishing",)
RENDERED_KEYWORD: re.Pattern[str] = re.compile(
    rf'"({"|".join(RENDERED_KEYWORDS)})(?="| \()'
)
RENDER_DIRECTORY = "engine/crates/vellum_card/src/render"

# Module-level Python tables declaring generic counter, keyword, or effect vocabularies.
PYTHON_VOCABULARY_TABLES: frozenset[str] = frozenset(
    {
        "PT_COUNTERS",
        "KEYWORD_COUNTERS",
        "_SHARED_WORD_COUNTERS",
        "_FORGE_ONLY_WORD_COUNTERS",
        "_XMAGE_ONLY_WORD_COUNTERS",
        "COUNTER_KINDS",
        "OPTION_KEYWORDS",
        "GRAVEYARD_KEYWORDS",
        "FACE_DOWN_KEYWORDS",
        "REPEATED_KEYWORDS",
        "NUMBERED",
        "RENDERED_KEYWORDS",
        "UNBUILT_KEYWORDS",
        "UNSUPPORTED_KEYWORDS",
        "OBJECT_EFFECTS",
        "PLAYER_COUNTS",
        "RUST_VOCABULARY_TYPES",
        "RUST_TYPE_MODULES",
        "RUST_REVIEWED_VARIANTS",
    }
)
RUST_FIELD_LINE: re.Pattern[str] = re.compile(r"^\s*[a-z_][a-z0-9_]*\s*:")
RUST_QUALIFIED_TYPE_PATH: re.Pattern[str] = re.compile(
    r"\b(?!(?:names|decks)::)(?:[a-z][a-z0-9_]*::){2,}[A-Z][A-Za-z0-9_]*\b"
)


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


def _matching_brace(skeleton: str, open_index: int) -> int:
    depth = 0
    for k in range(open_index, len(skeleton)):
        depth += {"{": 1, "}": -1}.get(skeleton[k], 0)
        if depth == 0:
            return k
    return len(skeleton) - 1


def _blank_rust_enum_variants(
    chars: list[str], skeleton: str, body_start: int, body_end: int, enum: str
) -> None:
    """Blank top-level variant identifiers declared inside a reviewed Rust vocabulary enum."""
    reviewed = None if enum in RUST_VOCABULARY_TYPES else RUST_REVIEWED_VARIANTS[enum]
    brace = paren = bracket = 0
    expect_variant = True
    i = body_start
    while i < body_end:
        c = skeleton[i]
        if c in "[]":
            bracket = max(0, bracket + (1 if c == "[" else -1))
        elif bracket > 0 or c == "#":
            pass
        elif c in "{}":
            brace = max(0, brace + (1 if c == "{" else -1))
            if c == "{":
                expect_variant = False
        elif c in "()":
            paren = max(0, paren + (1 if c == "(" else -1))
            if c == "(":
                expect_variant = False
        elif brace == 0 and paren == 0:
            if c == ",":
                expect_variant = True
            elif expect_variant and (c.isalpha() or c == "_"):
                j = i + 1
                while j < body_end and (skeleton[j].isalnum() or skeleton[j] == "_"):
                    j += 1
                if reviewed is None or skeleton[i:j] in reviewed:
                    _blank_span(chars, i, j)
                expect_variant = False
                i = j
                continue
            elif not c.isspace():
                expect_variant = False
        i += 1


def _skip_rust_pattern_payload(skeleton: str, pos: int) -> int:
    """Advance past whitespace and an optional `{ ... }` or `( ... )` pattern payload."""
    n = len(skeleton)
    while pos < n and skeleton[pos].isspace():
        pos += 1
    if pos < n and skeleton[pos] in "{(":
        open_c, close_c = skeleton[pos], ("}" if skeleton[pos] == "{" else ")")
        depth = 0
        while pos < n:
            depth += (skeleton[pos] == open_c) - (skeleton[pos] == close_c)
            pos += 1
            if depth == 0:
                break
        while pos < n and skeleton[pos].isspace():
            pos += 1
    return pos


def _rust_match_arm_end(skeleton: str, start: int) -> int:
    """End index of a Rust match arm body starting at `start`."""
    n = len(skeleton)
    while start < n and skeleton[start].isspace():
        start += 1
    if start < n and skeleton[start] == "{":
        return _matching_brace(skeleton, start) + 1
    brace = paren = bracket = 0
    for i in range(start, n):
        c = skeleton[i]
        if c == "}" and brace == paren == bracket == 0:
            return i
        if c == "," and brace == paren == bracket == 0:
            return i
        brace = max(0, brace + (c == "{") - (c == "}"))
        paren = max(0, paren + (c == "(") - (c == ")"))
        bracket = max(0, bracket + (c == "[") - (c == "]"))
    return n


def blank_rust_vocabulary(code: str, skeleton: str) -> str:
    """Blank reviewed Rust generic vocabulary uses while preserving strings and card checks."""
    chars = list(code)
    for m in RUST_VOCAB_PATH.finditer(skeleton):
        _blank_span(chars, m.start(), m.end())
        enum, variant = m.groups()
        if variant in RUST_REVIEWED_VARIANTS.get(enum, ()):
            continue
        after = _skip_rust_pattern_payload(skeleton, m.end())
        if skeleton.startswith("=>", after):
            arm_start = after + 2
            arm_end = _rust_match_arm_end(skeleton, arm_start)
            arm_text = code[arm_start:arm_end]
            for hit in re.finditer(rf"\b{re.escape(variant)}\b", arm_text):
                _blank_span(chars, arm_start + hit.start(), arm_start + hit.end())
    for m in RUST_VOCAB_ENUM.finditer(skeleton):
        close = _matching_brace(skeleton, m.end() - 1)
        _blank_rust_enum_variants(chars, skeleton, m.end(), close, m.group(1))
    for pattern in RUST_VOCAB_TYPE_USES:
        for m in pattern.finditer(skeleton):
            _blank_span(chars, m.start(1), m.end(1))
    for m in PURPOSES_MACRO.finditer(skeleton):
        close = _matching_brace(skeleton, m.end() - 1)
        block = skeleton[m.end() : close]
        for entry in PURPOSES_ENTRY.finditer(block):
            _blank_span(chars, m.end() + entry.start(1), m.end() + entry.end(1))
            _blank_span(chars, m.end() + entry.start(2), m.end() + entry.end(2))
    for m in NUMBERED_KEYWORD_FORMAT.finditer(code):
        _blank_span(chars, m.start(1), m.end(1))
    return "".join(chars)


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


def _blank_regex_in_node(
    blanked: list[list[str]],
    node: ast.AST,
    pattern: re.Pattern[str],
    *,
    rust_field_only: bool = False,
) -> None:
    bounds = _node_bounds(node)
    if bounds is None:
        return
    lineno, col_offset, end_lineno, end_col_offset = bounds
    for r in range(lineno - 1, end_lineno):
        a = col_offset if r == lineno - 1 else 0
        b = end_col_offset if r == end_lineno - 1 else len(blanked[r])
        segment = "".join(blanked[r][a : min(b, len(blanked[r]))])
        if rust_field_only and not RUST_FIELD_LINE.match(segment):
            continue
        for m in pattern.finditer(segment):
            _blank_span(blanked[r], a + m.start(), a + m.end())


def _blank_python_vocabulary(blanked: list[list[str]], tree: ast.Module) -> None:
    """Blank reviewed Python vocabulary declarations and keyword handler self-references."""
    registered_handlers: dict[str, set[str]] = defaultdict(set)
    for stmt in tree.body:
        if isinstance(stmt, ast.Assign):
            if stmt.targets and all(
                isinstance(t, ast.Name) and t.id in PYTHON_VOCABULARY_TABLES
                for t in stmt.targets
            ):
                _blank_node_span(blanked, stmt.value)
        elif (
            isinstance(stmt, ast.AnnAssign)
            and isinstance(stmt.target, ast.Name)
            and stmt.target.id in PYTHON_VOCABULARY_TABLES
            and stmt.value is not None
        ):
            _blank_node_span(blanked, stmt.value)

    for node in ast.walk(tree):
        # `KEYWORDS.register("Afflict", ...)` and its handler function.
        if (
            isinstance(node, ast.Call)
            and isinstance(node.func, ast.Attribute)
            and node.func.attr == "register"
            and isinstance(node.func.value, ast.Name)
            and node.func.value.id == "KEYWORDS"
            and len(node.args) >= 2
        ):
            first_arg = node.args[0]
            if isinstance(first_arg, ast.Constant) and isinstance(first_arg.value, str):
                kw = first_arg.value
                _blank_node_span(blanked, first_arg)
                handler = node.args[1]
                if isinstance(handler, ast.Name):
                    registered_handlers[handler.id].add(kw)
                else:
                    kw_pat = re.compile(rf"\b{re.escape(kw)}\b")
                    for sub in ast.walk(handler):
                        if isinstance(sub, ast.Constant) and isinstance(sub.value, str):
                            _blank_regex_in_node(blanked, sub, kw_pat)
        # `for keyword, handler in (("Harmonize", harmonize), ...):`
        elif isinstance(node, ast.For):
            target = node.target
            loop_iter = node.iter
            if (
                isinstance(target, ast.Tuple)
                and target.elts
                and isinstance(loop_iter, (ast.Tuple, ast.List))
            ):
                first_target = target.elts[0]
                if isinstance(first_target, ast.Name) and first_target.id == "keyword":
                    for elt in loop_iter.elts:
                        if isinstance(elt, ast.Tuple) and len(elt.elts) >= 2:
                            first_elt, second_elt = elt.elts[0], elt.elts[1]
                            if isinstance(first_elt, ast.Constant) and isinstance(
                                first_elt.value, str
                            ):
                                _blank_node_span(blanked, first_elt)
                                if isinstance(second_elt, ast.Name):
                                    registered_handlers[second_elt.id].add(
                                        first_elt.value
                                    )
        # `if keyword in ("Foretell", "Harmonize", ...):`
        elif (
            isinstance(node, ast.Compare)
            and isinstance(node.left, ast.Name)
            and node.left.id == "keyword"
            and len(node.ops) == 1
            and isinstance(node.ops[0], (ast.In, ast.NotIn))
            and len(node.comparators) == 1
        ):
            comp = node.comparators[0]
            if isinstance(comp, (ast.Tuple, ast.List, ast.Set)) and all(
                isinstance(e, ast.Constant) and isinstance(e.value, str)
                for e in comp.elts
            ):
                _blank_node_span(blanked, comp)
        # Lima prints VM fields with Go templates. Only skip field selectors in its format.
        elif isinstance(node, ast.List) and len(node.elts) >= 4:
            command = [getattr(e, "value", None) for e in node.elts[:3]]
            fmt = node.elts[3]
            if command == ["limactl", "list", "--format"] and isinstance(
                fmt, ast.Constant
            ):
                _blank_regex_in_node(blanked, fmt, re.compile(r"\{\{\.\w+\}\}"))
        # Rust field-type declarations containing a qualified Rust type path, e.g.
        # `probe: Option<game_probe::explain::Probe>`.
        elif isinstance(node, ast.Constant) and isinstance(node.value, str):
            _blank_regex_in_node(
                blanked, node, RUST_QUALIFIED_TYPE_PATH, rust_field_only=True
            )

    for stmt in tree.body:
        if isinstance(stmt, ast.FunctionDef) and stmt.name in registered_handlers:
            kws = registered_handlers[stmt.name]
            kw_pat = re.compile(
                "|".join(
                    rf"\b{re.escape(kw)}\b" for kw in sorted(kws, key=len, reverse=True)
                )
            )
            for sub in ast.walk(stmt):
                if isinstance(sub, ast.Constant) and isinstance(sub.value, str):
                    _blank_regex_in_node(blanked, sub, kw_pat)


def python_code(source: str) -> str:
    """Python `source` without comments, docstrings, or reviewed generic vocabulary tables."""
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
    _blank_python_vocabulary(blanked, tree)
    return "".join("".join(row) for row in blanked)


def code_of(path: Path) -> str:
    """What of `path` counts: its code and string literals, not comments or test items."""
    source = path.read_text(errors="replace")
    if path.suffix == ".py":
        return python_code(source)
    code, skeleton = lex_c_like(source, rust=path.suffix == ".rs")
    if path.suffix != ".rs":
        return code
    code = blank_test_items(code, skeleton)
    skeleton = blank_test_items(skeleton, skeleton)
    code = blank_rust_vocabulary(code, skeleton)
    if RENDER_DIRECTORY in path.as_posix():
        code = RENDERED_KEYWORD.sub(lambda m: '"' + " " * len(m.group(1)), code)
    return code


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
    """The card names, found in a line by the word each begins with: a lookup per word of the
    line, not a scan for every name, so 50,000 names cost no more than 47."""

    def __init__(self, names: Iterable[str], constants: set[str]) -> None:
        self.by_first_word: dict[str, list[str]] = defaultdict(list)
        for name in names:
            first = WORD.search(name)
            if first:
                self.by_first_word[first.group(0)].append(name)
        for candidates in self.by_first_word.values():
            candidates.sort(key=len, reverse=True)
        self.constants = constants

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
        for m in CONSTANT_PATH.finditer(line):
            if m.group(1) == "decks" or m.group(2) in self.constants:
                found.append((m.start(), m.group(0)))
        return [name for _, name in sorted(found)]


def card_names_in(directory: Path, index: NameIndex) -> list[str]:
    """Each place the files under `directory` name a card, as `path:line: name`."""
    found: list[str] = []
    for path in sorted(p for p in directory.rglob("*") if p.is_file()):
        for number, line in enumerate(path.read_text().splitlines(), 1):
            found += [f"{path}:{number}: {name}" for name in index.in_line(line)]
    return found


def all_card_names() -> set[str]:
    """The cards and tokens of the card data, but a token named by one word, such as Copy,
    which is no name in prose, and the basic land types."""
    names: set[str] = set()
    deck_cards, deck_tokens = cards.listed()
    tokens = {str(t["name"]) for t in deck_tokens}
    for entry in [*deck_cards, *deck_tokens]:
        names.add(str(entry["name"]))
        names.update(
            str(face["name"]) for face in cast(list[dict[str, object]], entry["faces"])
        )
    return {
        n for n in names if (" " in n or n not in tokens) and n not in BASIC_LAND_TYPES
    }


def name_constants() -> set[str]:
    """The identifiers of `vellum_cards::names`."""
    return set(card_files.constants())


def scan(root: Path, index: NameIndex) -> dict[str, list[tuple[int, str]]]:
    """Each in-scope file under `root` that names a card, by its path from `root`, with the
    line and name of each hit."""
    hits: dict[str, list[tuple[int, str]]] = {}
    for path in in_scope_files(root):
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
    return NameIndex(all_card_names(), name_constants())


def check(
    root: Path, allowlist: Path, index: NameIndex, shrink: bool = False
) -> list[str]:
    """What is wrong with the code under `root` against the `allowlist` file. With `shrink`
    the file is first lowered to what the code has: only down, so a count that rose, or a new
    file, still fails."""
    allowed, listed = load_allowlist(allowlist)
    hits = scan(root, index)
    sources = rust_sources(root)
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
