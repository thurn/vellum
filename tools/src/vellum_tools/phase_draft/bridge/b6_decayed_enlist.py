"""Decayed and enlist: `Keywords::DECAYED` on faces, in `WithKeyword` filters and on
predefined decayed Zombie tokens, and `Ability::enlist()` on faces.

Phase lists decayed and enlist as bare keyword strings (`"Decayed"`, `"Enlist"`), filters
for "creatures with decayed" as `{"type": "WithKeyword", "value": "Decayed"}`, and creates
Jadar's 2/2 black Zombie token with `keywords: ["Decayed"]`. Any parameterized keyword
shape, unknown `WithKeyword` value, or non-matching decayed token is rejected.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Node, Unsupported, fixed
from ..registry import EFFECTS, KEYWORDS, PROPERTIES, Reader
from .b5_arrival import defenders, flag, owner

TWO = {"type": "Fixed", "value": 2}


def printed_line(build: Build, line: str, keyword: str) -> str:
    """`line` as the card prints it, without reminder text, or a rejection."""
    if line not in build.oracle_lines:
        raise Unsupported(
            f"keyword:{keyword}: no Oracle line {line!r}", f"keyword:{keyword}.text"
        )
    build.description = line
    return line


def decayed(value: object, build: Build) -> Ability:
    if value is not None:
        raise Unsupported(f"keyword:Decayed: unsupported {value!r}", "keyword:Decayed")
    printed_line(build, "Decayed", "Decayed")
    # The flag prevents blocking. The attack trigger needs the index of the delayed
    # sacrifice that follows it on this face (Ability::decayed accepts up to 7).
    delayed = build.next_index() + 1
    if delayed > 7:
        raise Unsupported("decayed: delayed ability out of range", "keyword:Decayed")
    build.flags.append("Keywords::DECAYED")
    build.following.append("Ability::decayed_sacrifice()")
    return Ability(f"Ability::decayed({delayed})")


def enlist(value: object, build: Build) -> Ability:
    if value is not None:
        raise Unsupported(f"keyword:Enlist: unsupported {value!r}", "keyword:Enlist")
    printed_line(build, "Enlist", "Enlist")
    return Ability("Ability::enlist()")


def with_keyword(node: Node, build: Build) -> str:
    """`Filter::Keywords(Keywords::DECAYED)` for Phase's `WithKeyword: Decayed`."""
    value = node.take("value")
    if value != "Decayed":
        raise Unsupported(
            f"target property.value: unsupported keyword {value!r}",
            "target_property:WithKeyword.value",
        )
    return "Filter::Keywords(Keywords::DECAYED)"


def wrap_token(inner: Reader) -> Reader:
    """Extends `EFFECTS["Token"]` with the predefined 2/2 black Zombie with decayed."""

    def token(code: Node, build: Build) -> str:
        if code.fields.get("name") == "Zombie" and code.fields.get("keywords") == [
            "Decayed"
        ]:
            code.take("name")
            for key, expected in (
                ("power", TWO),
                ("toughness", TWO),
                ("types", ["Creature", "Zombie"]),
                ("colors", ["Black"]),
                ("keywords", ["Decayed"]),
            ):
                code.expect(key, expected, required=True)
            count = fixed(code.take("count"))
            tapped = flag(code, "tapped")
            attacking = flag(code, "enters_attacking")
            player = owner(code.take("owner"), build)
            build.uses.add("use crate::tokens::ZOMBIE_DECAYED;")
            if "&ZOMBIE_DECAYED" not in build.creating:
                build.creating.append("&ZOMBIE_DECAYED")
            if attacking:
                return (
                    f"create_attacking_tokens({player}, &ZOMBIE_DECAYED, {count}, "
                    f"{defenders(build)})"
                )
            if tapped:
                return f"create_tapped_tokens({player}, &ZOMBIE_DECAYED, {count})"
            return f"create_tokens({player}, &ZOMBIE_DECAYED, {count})"
        return inner(code, build)

    return token


KEYWORDS.register("Decayed", decayed)
KEYWORDS.register("Enlist", enlist)
PROPERTIES.register("WithKeyword", with_keyword)
EFFECTS.readers["Token"] = wrap_token(EFFECTS.reader("Token"))
