"""Read a granted `Protection` keyword: protection from the color the controller chooses, or
from any quality that `b15_protection` reads."""

from __future__ import annotations

import re

from ..build import Build
from ..node import Unsupported
from ..registry import GRANTED_KEYWORDS
from .b15_protection import quality

KIND = "AddKeyword:Protection"
# Floating Shield's resolving effect reads the color its permanent chose as it entered, and
# asks for none, which `Protection::ChosenColor` of a resolving effect would. Akroma's Blessing
# says the same words of a color that it chooses itself.
REMEMBERED: re.Pattern[str] = re.compile(r"\bgains? protection from the chosen color")
CHOSEN_ENTERING: re.Pattern[str] = re.compile(r"\benters, choose a color")


def reject(value: object, why: str) -> Unsupported:
    return Unsupported(f"AddKeyword Protection: {why} {value!r}", KIND)


def protection(value: object, build: Build) -> str:
    """`Modification::AddProtection` of what Phase says the protection is from.

    Phase writes "the color of your choice" of a resolving effect and "the chosen color" of a
    static ability alike as `"ChosenColor"`, as `Protection::ChosenColor` does, or as the
    text of a `{"CardType": text}` it did not parse. Any other quality is
    `b15_protection.quality`'s, which refuses combined alternatives ("artifacts or from the
    color of your choice").
    """
    chosen = "Modification::AddProtection(Protection::ChosenColor)"
    if value == "ChosenColor":
        if REMEMBERED.search(build.description) and any(
            CHOSEN_ENTERING.search(line) for line in build.oracle_lines
        ):
            raise reject(value, "a resolving effect of the color its permanent chose")
        return chosen
    if value == {"CardType": "the color of your choice"}:
        # The text alone does not say the color is chosen by the controller of the
        # resolving effect; the ability's own words must.
        if "of your choice" in build.description:
            return chosen
        raise reject(value, "unsupported")
    return f"Modification::AddProtection({quality(value, KIND)})"


GRANTED_KEYWORDS.register("Protection", protection)
