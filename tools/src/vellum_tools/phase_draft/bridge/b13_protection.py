"""Protection a card prints as its own keyword, "Protection from white and from blue".

Phase lists one `{"Protection": ...}` keyword for each quality, while Oracle prints the
qualities of one line together and the card file writes them as one static ability,
`Modification::AddProtection` over `this()`. The keyword reader therefore only holds each
value in `Build.protections`, and `lines`, which runs after every keyword is read, checks
that the face's lines name exactly the held qualities and writes one ability per line.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from functools import partial

from ..build import Ability, Build
from ..keywords_params import parts
from ..node import Json, Node, Unsupported, items, number
from ..registry import KEYWORD_FINISHERS, KEYWORDS
from .b15_protection import WORDS
from .b15_protection import quality as expression

PREFIX = "protection from "
# The colors in the order the renderer says them, but for these pairs.
ORDER = ("white", "blue", "black", "red", "green")
PAIRS = (["red", "white"], ["green", "white"], ["green", "blue"])
COMPARISONS = {"CmcGE": " or greater", "CmcLE": " or less", "CmcEQ": ""}


def held(value: object, build: Build) -> None:
    build.protections.append(value)


def reject(why: str, message: str) -> Unsupported:
    return Unsupported(f"keyword Protection: {message}", f"keyword:Protection.{why}")


def quality(value: object) -> str:
    """The words Oracle prints for a Phase `Protection` value, in lower case."""
    if isinstance(value, str) and value in WORDS:
        return value.lower()
    if isinstance(value, dict) and len(value) == 1:
        [(key, text)] = value.items()
        if key in ("Color", "CardType", "Quality") and isinstance(text, str):
            return text.lower()
        if key == "Filter" and isinstance(text, dict):
            return filtered(text)
        raise reject(str(key), f"unsupported {value!r}")
    raise reject(str(value), f"unsupported {value!r}")


def filtered(value: Json) -> str:
    """The words of a filter of one property. The expression's reader consumes the rest."""
    properties = items(value.get("properties", []))
    if len(properties) == 1:
        node = Node(properties[0], "protection property")
        kind, what = node.take("type"), node.take("value")
        if kind == "HasSupertype" and isinstance(what, str):
            return what.lower()
        if isinstance(kind, str) and kind in COMPARISONS:
            amount = Node(what, "protection value")
            amount.expect("type", "Fixed", required=True)
            limit = number(amount.take("value"), 0, 127)
            return f"mana value {limit}{COMPARISONS[kind]}"
    raise reject("Filter", f"unsupported {value!r}")


def modification(qualities: list[str], values: dict[str, object]) -> str:
    """The one `Protection` that says all of a line's qualities, in the line's order."""
    if all(q in ORDER for q in qualities):
        ordered = sorted(set(qualities), key=ORDER.index)
        if ordered[::-1] in PAIRS:
            ordered.reverse()
        if qualities != ordered:
            raise reject("order", "the renderer says these colors in another order")
        colors = [f"Colors::{q.upper()}" for q in qualities]
        union = colors[0] + "".join(f".union({color})" for color in colors[1:])
        return f"Protection::Colors({union})"
    [word] = qualities
    return expression(
        values.get(word, {"CardType": word}), "keyword:Protection.quality"
    )


def ability(
    qualities: list[str], values: dict[str, object] | None = None
) -> list[Ability]:
    # Colors are one `Protection`; each other quality is one of its own.
    groups = (
        [qualities] if all(q in ORDER for q in qualities) else [[q] for q in qualities]
    )
    said = ", ".join(
        f"Modification::AddProtection({modification(group, values or {})})"
        for group in groups
    )
    return [
        Ability(
            "Ability::static_ability(&LayerSpec { affected: this(), condition: None, "
            f"modifications: &[{said}] }})"
        )
    ]


def fail(error: Unsupported) -> list[Ability]:
    raise error


def lines(build: Build) -> list[tuple[str, Callable[[], list[Ability]]]]:
    """The candidate of each protection line of the face, or one rejection when the lines
    and Phase's values disagree."""
    if not build.protections:
        return []
    found: list[str] = []
    listing = False
    for part in parts(build):
        if part.lower().startswith(PREFIX):
            found.append(part)
            listing = True
        elif listing and re.match(r"(?:and )?from ", part):
            # "from Vampires, from Werewolves, and from Zombies" is one line.
            found[-1] += f", {part}"
        else:
            listing = False
    printed = [
        re.split(r" and from |, (?:and )?from ", part[len(PREFIX) :].lower())
        for part in found
    ]
    text = found[0] if found else ""
    try:
        values = {quality(value): value for value in build.protections}
        if sorted(values) == sorted(ORDER) and printed == [["each color"]]:
            values = {"each color": {"CardType": "each color"}}
        printed_once = [q for qualities in printed for q in qualities]
        if sorted(values) != sorted(printed_once):
            raise reject("line", "the Oracle text names other qualities than Phase")
    except Unsupported as error:
        return [(text, partial(fail, error))]
    return [
        (part, partial(ability, qualities, values))
        for part, qualities in zip(found, printed, strict=True)
    ]


KEYWORDS.register("Protection", held)
KEYWORD_FINISHERS.add(lines)
