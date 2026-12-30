"""Losing keywords: Phase's `RemoveKeyword` as `Modification::LoseKeywords`, and "can't
have or gain" as `Modification::CantHaveKeywords`.

Phase writes each keyword an effect takes away as one `RemoveKeyword` modification:
Shadowspear's "Permanents your opponents control lose hexproof and indestructible until end
of turn" is two of them in one `GenericEffect`. Vellum says the whole set in one
`LoseKeywords`, so the fold merges them into one union where the first stood.

Phase drops "can't have or gain": Archetype of Courage's "lose first strike and can't have
or gain first strike" is `RemoveKeyword` of first strike twice. Only when the ability's
Oracle text says exactly "lose [keywords] and can't have or gain [the same keywords]" does
the fold add the `CantHaveKeywords` of the same set; any other wording is the loss alone.

A keyword with a parameter (protection from a color, ward, landwalk of a land type Vellum
has no flag for) is refused as `RemoveKeyword:<keyword>`.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported
from ..registry import MODIFICATION_FOLDS, MODIFICATIONS

# The `Keywords` flags a keyword can be lost by: Phase's name for each is the flag's name in
# CamelCase, `FirstStrike` for `FIRST_STRIKE`.
FLAGS: frozenset[str] = frozenset(
    {
        "DEATHTOUCH",
        "DEFENDER",
        "DOUBLE_STRIKE",
        "FEAR",
        "FIRST_STRIKE",
        "FLANKING",
        "FLYING",
        "HASTE",
        "HEXPROOF",
        "HORSEMANSHIP",
        "INDESTRUCTIBLE",
        "INFECT",
        "INTIMIDATE",
        "LIFELINK",
        "MENACE",
        "PHASING",
        "REACH",
        "SHADOW",
        "SHROUD",
        "SKULK",
        "TRAMPLE",
        "VIGILANCE",
        "WITHER",
    }
)


def flag(keyword: str) -> str | None:
    """The `Keywords` flag Phase's keyword name is, if it is one."""
    name = re.sub(r"(?<!^)(?=[A-Z])", "_", keyword).upper()
    return name if name in FLAGS else None


LOST: re.Pattern[str] = re.compile(r"Modification::LoseKeywords\(Keywords::(\w+)\)")
# "lose first strike and can't have or gain first strike", the same words twice.
CANT_HAVE: re.Pattern[str] = re.compile(
    r"\blose (.+) and can't have or gain \1\.?$", re.IGNORECASE
)


def remove_keyword(node: Node, build: Build) -> str:
    """One keyword lost, which `fold` merges with the others of its effect."""
    keyword = node.take("keyword")
    found = flag(keyword) if isinstance(keyword, str) else None
    if found is None:
        name = (
            keyword
            if isinstance(keyword, str)
            else (
                next(iter(keyword))
                if isinstance(keyword, dict) and len(keyword) == 1
                else repr(keyword)
            )
        )
        raise Unsupported(
            f"RemoveKeyword: unsupported {keyword!r}", f"RemoveKeyword:{name}"
        )
    return f"Modification::LoseKeywords(Keywords::{found})"


def fold(modifications: list[str], description: str) -> list[str]:
    """The keywords lost as one `LoseKeywords` where the first was, and after it a
    `CantHaveKeywords` of the same set when the Oracle text says so."""
    flags: list[str] = []
    at = None
    kept: list[str] = []
    for part in modifications:
        lost = LOST.fullmatch(part)
        if lost is None:
            kept.append(part)
            continue
        if at is None:
            at = len(kept)
        if lost.group(1) not in flags:
            flags.append(lost.group(1))
    if at is None:
        return modifications
    keywords = ".union(".join(f"Keywords::{flag}" for flag in flags) + ")" * (
        len(flags) - 1
    )
    parts = [f"Modification::LoseKeywords({keywords})"]
    if CANT_HAVE.search(description.strip()):
        parts.append(f"Modification::CantHaveKeywords({keywords})")
    return kept[:at] + parts + kept[at:]


MODIFICATIONS.register("RemoveKeyword", remove_keyword)
MODIFICATION_FOLDS.add(fold)
