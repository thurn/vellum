"""Read a granted `Protection` keyword: protection from a color, from the color the
controller chooses, or from creatures or artifacts."""

from __future__ import annotations

from ..build import Build
from ..node import COLORS, Unsupported
from ..registry import GRANTED_KEYWORDS

KIND = "AddKeyword:Protection"
SOURCES = {"creatures": "Creatures", "artifacts": "Artifacts"}


def reject(value: object, why: str) -> Unsupported:
    return Unsupported(f"AddKeyword Protection: {why} {value!r}", KIND)


def protection(value: object, build: Build) -> str:
    """`Modification::AddProtection` of what Phase says the protection is from.

    Phase writes `{"Color": "Black"}`, `"ChosenColor"`, or a `{"CardType": text}` whose text
    is a phrase it did not parse. Only the exact phrases the engine has a quality for are
    read: "each color", "colorless", "each of your opponents" and combined alternatives
    ("artifacts or from the color of your choice") are refused, as is any other string.
    """
    if value == "ChosenColor":
        return "Modification::AddProtection(Protection::ChosenColor)"
    if isinstance(value, dict) and len(value) == 1:
        key = next(iter(value))
        text = value[key]
        if key == "Color" and isinstance(text, str) and text in COLORS:
            if text == "Colorless":
                raise reject(value, "colorless")
            return f"Modification::AddProtection(Protection::Colors(Colors::{text.upper()}))"
        if key == "CardType" and isinstance(text, str):
            if text in SOURCES:
                return (
                    "Modification::AddProtection(Protection::From("
                    f"SourceClass::{SOURCES[text]}))"
                )
            # The text alone does not say the color is chosen by the controller of the
            # resolving effect; the ability's own words must.
            if (
                text == "the color of your choice"
                and "of your choice" in build.description
            ):
                return "Modification::AddProtection(Protection::ChosenColor)"
        raise reject(value, "unsupported")
    raise reject(value, "unsupported")


GRANTED_KEYWORDS.register("Protection", protection)
