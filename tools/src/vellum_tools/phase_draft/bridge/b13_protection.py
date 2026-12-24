"""Protection a card prints as its own keyword, "Protection from white and from blue".

Phase lists one `{"Protection": ...}` keyword for each quality, while Oracle prints the
qualities of one line together and the card file writes them as one static ability,
`Modification::AddProtection` over `this()`. The keyword reader therefore only holds each
value in `Build.protections`, and `lines`, which runs after every keyword is read, checks
that the face's lines name exactly the held qualities and writes one ability per line.
"""

from __future__ import annotations

from collections.abc import Callable
from functools import partial

from ... import render_diff
from ..build import Ability, Build
from ..keywords_params import parts
from ..node import Unsupported
from ..registry import KEYWORD_FINISHERS, KEYWORDS
from ..subtypes import subtype_variants

PREFIX = "protection from "
# The colors in the order the renderer says them.
ORDER = ("white", "blue", "black", "red", "green")
CLASSES = {"creatures": "Creatures", "artifacts": "Artifacts", "instants": "Instants"}


def held(value: object, build: Build) -> None:
    build.protections.append(value)


def reject(why: str, message: str) -> Unsupported:
    return Unsupported(f"keyword Protection: {message}", f"keyword:Protection.{why}")


def quality(value: object) -> str:
    """The words Oracle prints for a Phase `Protection` value, in lower case."""
    if isinstance(value, dict) and len(value) == 1:
        [(key, text)] = value.items()
        if key in ("Color", "CardType") and isinstance(text, str):
            return text.lower()
        raise reject(str(key), f"unsupported {value!r}")
    raise reject(str(value), f"unsupported {value!r}")


def modification(qualities: list[str]) -> str:
    """The one `Protection` that says all of a line's qualities, in the line's order."""
    if all(q in ORDER for q in qualities):
        if qualities != sorted(set(qualities), key=ORDER.index):
            raise reject("order", "the renderer says these colors in another order")
        colors = [f"Colors::{q.upper()}" for q in qualities]
        union = colors[0] + "".join(f".union({color})" for color in colors[1:])
        return f"Protection::Colors({union})"
    if len(qualities) != 1:
        raise reject("several", "no one `Protection` says these qualities")
    [word] = qualities
    if word in CLASSES:
        return f"Protection::From(SourceClass::{CLASSES[word]})"
    for name, variant in subtype_variants().items():
        if render_diff.plural(name).lower() == word:
            return f"Protection::From(SourceClass::Subtype(Subtype::{variant}))"
    raise reject("quality", f"no source class for {word!r}")


def ability(qualities: list[str]) -> list[Ability]:
    return [
        Ability(
            "Ability::static_ability(&LayerSpec { affected: this(), condition: None, "
            "modifications: &[Modification::AddProtection("
            f"{modification(qualities)})] }})"
        )
    ]


def fail(error: Unsupported) -> list[Ability]:
    raise error


def lines(build: Build) -> list[tuple[str, Callable[[], list[Ability]]]]:
    """The candidate of each protection line of the face, or one rejection when the lines
    and Phase's values disagree."""
    if not build.protections:
        return []
    found = [part for part in parts(build) if part.lower().startswith(PREFIX)]
    printed = [part.lower()[len(PREFIX) :].split(" and from ") for part in found]
    text = found[0] if found else ""
    try:
        values = sorted(quality(value) for value in build.protections)
        if values == sorted(ORDER) and printed == [["each color"]]:
            raise reject("each", "the renderer names each color")
        if values != sorted(q for qualities in printed for q in qualities):
            raise reject("line", "the Oracle text names other qualities than Phase")
    except Unsupported as error:
        return [(text, partial(fail, error))]
    return [
        (part, partial(ability, qualities))
        for part, qualities in zip(found, printed, strict=True)
    ]


KEYWORDS.register("Protection", held)
KEYWORD_FINISHERS.add(lines)
