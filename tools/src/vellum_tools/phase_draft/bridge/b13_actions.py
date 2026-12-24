"""Phase readers for amass, explore, populate, incubate and venture into the dungeon.

Phase does not say who carries these out. Amass, populate, incubate and venture are read
only where the Oracle text gives the bare instruction, so that "its controller incubates"
is refused. Explore acts on a permanent: Phase's `Explore` without a `target` is read as
the permanent with the ability, and only where the text says so.
"""

from __future__ import annotations

import re

from ..amounts import amount
from ..build import Build
from ..effects import object_effect
from ..node import Node, Unsupported, fixed, tag
from ..registry import EFFECTS, Reader
from .b7_effects_actions import description, unscoped

# What may stand before an instruction that the ability's controller carries out. Another
# player's action is worded with the verb's "s" ("its controller amasses").
IMPERATIVE: str = r"(?:^|\n|[.,:—•] |\bthen |\band |\byou (?:may )?)"
ARMIES: dict[str, tuple[str, str]] = {
    "Orc": ("crate::tokens::ORCS", "&crate::tokens::ORC_ARMY"),
    "Zombie": ("crate::tokens::ZOMBIES", "&crate::tokens::ZOMBIE_ARMY"),
    "Goblin": ("crate::tokens::GOBLINS", "&crate::tokens::GOBLIN_ARMY"),
}
AMASS: re.Pattern[str] = re.compile(
    IMPERATIVE + r"amass (orcs|zombies|goblins) (?:\d+|x)\b", re.I
)
INCUBATE: re.Pattern[str] = re.compile(IMPERATIVE + r"incubate (?:\d+|x)\b", re.I)
POPULATE: re.Pattern[str] = re.compile(IMPERATIVE + r"populate(?=[.,]| and |$)", re.I)
VENTURE: re.Pattern[str] = re.compile(
    IMPERATIVE + r"venture into the dungeon(?=[.,]| and |$)", re.I
)
# The dungeons a venturing card brings. Only the crate of their set has them, so a card
# of another crate that ventures fails to build and is not written.
DUNGEONS: tuple[str, ...] = tuple(
    f"&crate::tafr::{name}::CARD"
    for name in (
        "lost_mine_of_phandelver",
        "dungeon_of_the_mad_mage",
        "tomb_of_annihilation",
    )
)
EXPLORES: re.Pattern[str] = re.compile(r"(\S+) explores\b")
# A trigger about the permanent itself and nothing else, so that "it" is that permanent.
ITSELF_TRIGGER: re.Pattern[str] = re.compile(
    r"^(?:When|Whenever) ~ (?:enters|dies|attacks|deals (?:combat )?damage to a player), "
    r"it explores\b"
)


def refuse(kind: str, detail: str, message: str) -> Unsupported:
    label = f"effect:{kind}.{detail}"
    return Unsupported(f"{label}: {message}", label)


def instructed(build: Build, kind: str, clause: re.Pattern[str]) -> None:
    """Refuse the action unless the text tells the ability's controller to take it."""
    unscoped(build, kind)
    if not clause.search(description(build)):
        raise refuse(kind, "actor", "the text does not say that you do this")


def make(build: Build, *definitions: str) -> None:
    for definition in definitions:
        if definition not in build.creating:
            build.creating.append(definition)


def size(value: object, build: Build) -> tuple[bool, str]:
    """A count, and whether it is a plain number."""
    if tag(value) == "Fixed":
        return True, str(fixed(value))
    return False, amount(value, build)


def own_text(build: Build) -> str:
    """The ability's Oracle text with "~" for every way it names its permanent."""
    name = build.card_name.split(" // ")[0]
    short = name.split(",")[0]
    names = "|".join(re.escape(each) for each in (name, short) if each)
    pattern = rf"\b(?:[Tt]his (?:creature|artifact|land|enchantment|permanent|Vehicle)"
    pattern += rf"|{names})\b" if names else ")\\b"
    return re.sub(pattern, "~", description(build))


def amass(code: Node, build: Build) -> str:
    instructed(build, "Amass", AMASS)
    subtype = code.take("subtype")
    if not isinstance(subtype, str) or subtype not in ARMIES:
        raise refuse("Amass", "subtype", f"no Army of {subtype!r}")
    army, token = ARMIES[subtype]
    plain, count = size(code.take("count"), build)
    make(build, token)
    if plain:
        return f"amass({army}, {count})"
    return f"Effect::Amass {{ player: you(), army: {army}, count: {count} }}"


def incubate(code: Node, build: Build) -> str:
    instructed(build, "Incubate", INCUBATE)
    plain, count = size(code.take("count"), build)
    make(build, "&crate::tokens::INCUBATOR")
    value = f"Amount::Fixed({count})" if plain else count
    return f"Effect::Keyword(&crate::tokens::incubate({value}))"


def populate(code: Node, build: Build) -> str:
    instructed(build, "Populate", POPULATE)
    return "populate()"


def venture(code: Node, build: Build) -> str:
    instructed(build, "VentureIntoDungeon", VENTURE)
    make(build, *DUNGEONS)
    return "venture(you())"


TARGETED_EXPLORE: Reader = object_effect("Explore", "explore")


def explore(code: Node, build: Build) -> str:
    if "target" in code.fields:
        return TARGETED_EXPLORE(code, build)
    unscoped(build, "Explore")
    text = own_text(build)
    subjects = EXPLORES.findall(text)
    if not subjects or any(
        subject != "~" and not (subject == "it" and ITSELF_TRIGGER.match(text))
        for subject in subjects
    ):
        raise refuse("Explore", "subject", "expected the permanent with the ability")
    return "explore(this())"


EFFECTS.register("Amass", amass)
EFFECTS.register("Explore", explore)
EFFECTS.register("Incubate", incubate)
EFFECTS.register("Populate", populate)
EFFECTS.register("VentureIntoDungeon", venture)
