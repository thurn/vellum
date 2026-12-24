"""Every `PutOnto` literal the translator writes gives every field of the Rust struct.

A literal that misses a field only fails when a drafted card is built, so a field
added to the struct fails here first. A literal that ends in `..base` takes the
fields it leaves out from `base`, so it may only name fields the struct has.
"""

import ast
import re
from pathlib import Path

ROOT: Path = Path(__file__).parents[2]
TERMS: Path = ROOT / "engine/crates/vellum_card/src/effect/terms.rs"
TRANSLATOR: Path = ROOT / "tools/src/vellum_tools/phase_draft"
OPENING: str = "PutOnto {"


def struct_fields() -> set[str]:
    source = TERMS.read_text(encoding="utf-8")
    body = source.split("pub struct PutOnto {", 1)[1].split("\n}", 1)[0]
    return set(re.findall(r"^    pub (\w+):", body, re.MULTILINE))


def strings(tree: ast.AST) -> list[tuple[int, str]]:
    """Each string in the module, with `_` for every value an f-string fills in."""
    found: list[tuple[int, str]] = []
    parts: set[ast.AST] = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.JoinedStr):
            parts.update(node.values)
            text = "".join(
                str(part.value) if isinstance(part, ast.Constant) else "_"
                for part in node.values
            )
            found.append((node.lineno, text))
        elif (
            isinstance(node, ast.Constant)
            and isinstance(node.value, str)
            and node not in parts
        ):
            found.append((node.lineno, node.value))
    return found


def named_fields(body: str) -> set[str]:
    """The fields named in the text after a literal's opening brace."""
    depth, entry, entries = 0, "", list[str]()
    for char in body:
        if char == "}" and depth == 0:
            return {item.split(":")[0].strip() for item in [*entries, entry] if item}
        depth += (char in "([{") - (char in ")]}")
        if char == "," and depth == 0:
            entries.append(entry.strip())
            entry = ""
        else:
            entry += char
    raise AssertionError(f"a PutOnto literal must be one string: {body!r}")


def wrong_fields(named: set[str], fields: set[str]) -> set[str]:
    """What a literal with the entries `named` misses, or names that the struct lacks."""
    if any(entry.startswith("..") for entry in named):
        # `_` stands for entries the translator fills in.
        return {entry for entry in named if not entry.startswith("..")} - fields - {"_"}
    return named ^ fields


def test_every_put_onto_literal_names_every_field() -> None:
    fields = struct_fields()
    literals = [
        (f"{path.relative_to(ROOT)}:{line}", named_fields(body))
        for path in sorted(TRANSLATOR.rglob("*.py"))
        for line, text in strings(ast.parse(path.read_text(encoding="utf-8")))
        for body in text.split(OPENING)[1:]
    ]
    assert fields and literals
    faults = {
        place: sorted(wrong)
        for place, named in literals
        if (wrong := wrong_fields(named, fields))
    }
    assert not faults, f"fields missing from or unknown to PutOnto: {faults}"
