"""Keywords that a continuous effect gives (`AddKeyword`), and flashback given to cards in
a graveyard.

A keyword that is an ability is granted as `Modification::grant(n)` of that ability, hoisted
into the face's `.grants(..)`. Each reader needs the words of the keyword, with its cost or
number, in the sentence that grants it, because Phase drops some of what a sentence says. A
resolving spell's "gains flashback" is the effect `gain_flashback`, not a modification.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from typing import cast

from ..build import Ability, Build
from ..costs import mana_cost
from ..node import Json, Node, Unsupported
from ..registry import (
    GENERIC_EFFECT_HEADS,
    GRANTED_KEYWORDS,
    MODIFICATION_FOLDS,
)
from ..statics import hoisted
from ..targets import target

SYMBOLS: re.Pattern[str] = re.compile(r"\{[^{}]+\}")
MANA = r"((?:\{[^{}]+\})+)"
# A keyword with no parameter, by Phase's name: the words that say it and its ability.
BARE: dict[str, tuple[str, str]] = {
    "Battlecry": ("battle cry", "Ability::battle_cry()"),
    "Cascade": ("cascade", "Ability::cascade()"),
    "Dethrone": ("dethrone", "Ability::DETHRONE"),
    "Evolve": ("evolve", "Ability::evolve()"),
    "Exalted": ("exalted", "Ability::exalted()"),
    "Exploit": ("exploit", "Ability::exploit()"),
    "Extort": ("extort", "Ability::EXTORT"),
    "Melee": ("melee", "Ability::MELEE"),
    "Mentor": ("mentor", "Ability::mentor()"),
    "Persist": ("persist", "Ability::persist()"),
    "Prowess": ("prowess", "Ability::prowess()"),
    "Training": ("training", "Ability::TRAINING"),
    "Undying": ("undying", "Ability::undying()"),
}
# A keyword with a number: its words, the numbers the engine takes and its ability.
NUMBERED: dict[str, tuple[str, int, int, str]] = {
    "Afflict": ("afflict", 1, 15, "Ability::afflict({n})"),
    "Annihilator": ("annihilator", 1, 255, "Ability::annihilator({n})"),
    "Bushido": ("bushido", 1, 15, "Ability::bushido({n})"),
    "Firebending": ("firebending", 1, 255, "firebending({n})"),
    "Poisonous": ("poisonous", 1, 15, "Ability::poisonous({n})"),
    "Toxic": ("toxic", 1, 255, "Ability::toxic({n})"),
}
# Flanking is a keyword flag and a triggered ability, which are two modifications.
FLANKING: re.Pattern[str] = re.compile(r"\$Flanking\((\d+)\)")
BANDS_WITH_LEGENDS = (
    "Ability::bands_with_other(&Filter::All(&[Filter::Types(Types::CREATURE), "
    "Filter::Supertypes(Supertypes::LEGENDARY)]))"
)
# The sentence that gives the flashback of a card's own mana cost, for "each" or a target.
ITS_COST = r"The flashback cost is equal to (?:its|that card's) mana cost\."
EACH_FLASHBACK: re.Pattern[str] = re.compile(
    r"Each instant and sorcery card in your graveyard gains flashback until end of "
    rf"turn\. {ITS_COST}",
    re.I,
)
TARGET_FLASHBACK: re.Pattern[str] = re.compile(
    r"[^.]*\b[Tt]arget\b[^.]* in your graveyard gains flashback until end of turn\. "
    + ITS_COST
)


def reject(key: str, why: str = "wording") -> Unsupported:
    return Unsupported(
        f"AddKeyword {key}: unsupported {why}", f"AddKeyword:{key}.{why}"
    )


def said(key: str, pattern: str, build: Build) -> re.Match[str]:
    """The words `pattern` in the sentence that grants the keyword."""
    found = re.search(rf"(?<![\w-]){pattern}(?![\w-])", build.description, re.I)
    if found is None:
        raise reject(key)
    return found


def granted(build: Build, expression: str) -> str:
    return hoisted(build, lambda: Ability(expression))


def bare(key: str, words: str, expression: str) -> Callable[[object, Build], str]:
    def read(value: object, build: Build) -> str:
        if value is not None:
            raise reject(key, "parameter")
        said(key, words, build)
        return granted(build, expression)

    return read


def numbered(
    key: str, words: str, least: int, most: int, expression: str
) -> Callable[[object, Build], str]:
    def read(value: object, build: Build) -> str:
        if isinstance(value, dict):
            node = Node(value, f"AddKeyword:{key}")
            node.expect("type", "Fixed", required=True)
            value = node.take("value")
            node.finish()
        if type(value) is not int or not least <= value <= most:
            raise reject(key, "number")
        said(key, rf"{words} {value}", build)
        return granted(build, expression.format(n=value))

    return read


def checked_cost(key: str, value: object, text: str) -> str:
    cost = mana_cost(value)
    if sorted(SYMBOLS.findall(cost) or ["{0}"]) != sorted(SYMBOLS.findall(text)):
        raise reject(key, "cost")
    return cost


def ward(value: object, build: Build) -> str:
    node = Node(value, "AddKeyword:Ward")
    kind = node.take("type")
    if kind == "Mana":
        text = said("Ward", rf"ward {MANA}", build)[1]
        cost = checked_cost("Ward", node.take("data"), text)
        expression = f"Ability::ward(Cost::mana({cost}))"
    elif kind == "PayLife":
        life = node.take("data")
        if (
            type(life) is not int
            or str(life) != said("Ward", r"ward—pay ([0-9]+) life", build)[1]
        ):
            raise reject("Ward", "cost")
        expression = f"Ability::ward(Cost::of_parts(&[CostPart::Life({life})]))"
    elif kind == "DiscardCard":
        # Phase drops "at random" from "discard a card at random".
        said("Ward", r'ward—discard a card(?=\.|"|$)', build)
        expression = "Ability::ward(Cost::part(&CostPart::discard(Filter::Any)))"
    else:
        raise reject("Ward", "cost")
    node.finish()
    return granted(build, expression)


def cumulative_upkeep(value: object, build: Build) -> str:
    key = "CumulativeUpkeep"
    if isinstance(value, dict):
        node = Node(value, f"AddKeyword:{key}")
        node.expect("type", "Mana", required=True)
        text = said(key, rf"cumulative upkeep {MANA}", build)[1]
        cost = f"Cost::mana({checked_cost(key, node.take('cost'), text)})"
        node.finish()
    elif isinstance(value, str) and re.fullmatch(MANA, value):
        if said(key, rf"cumulative upkeep {MANA}", build)[1] != value:
            raise reject(key, "cost")
        cost = f'Cost::mana(mana("{value}"))'
    elif isinstance(value, str) and (life := re.fullmatch(r"Pay ([0-9]+) life", value)):
        said(key, rf"cumulative upkeep—{value}", build)
        cost = f"Cost::of_parts(&[CostPart::Life({life[1]})])"
    else:
        raise reject(key, "cost")
    return granted(build, f"Ability::cumulative_upkeep({cost})")


def bands_with_other(value: object, build: Build) -> str:
    if value != "Legend":
        raise reject("BandsWithOther", "quality")
    said("BandsWithOther", r'"bands with other legendary creatures\."', build)
    return granted(build, BANDS_WITH_LEGENDS)


def flanking(value: object, build: Build) -> str:
    if value is not None:
        raise reject("Flanking", "parameter")
    said("Flanking", "flanking", build)
    index = len(build.grants)
    granted(build, "Ability::flanking()")
    return f"$Flanking({index})"


def split_flanking(parts: list[str], description: str) -> list[str]:
    result: list[str] = []
    for part in parts:
        found = FLANKING.fullmatch(part)
        if found is None:
            result.append(part)
        else:
            result += [
                "Modification::AddKeywords(Keywords::FLANKING)",
                f"Modification::grant({found[1]})",
            ]
    return result


def flashback_grant(code: Node) -> Json | None:
    """The one static ability of an effect that only gives flashback of a card's own mana
    cost, or None for any other effect."""
    statics = code.fields.get("static_abilities")
    if not isinstance(statics, list) or len(statics) != 1:
        return None
    grant = cast(Json, statics[0])
    if grant.get("modifications") != [
        {
            "type": "AddKeyword",
            "keyword": {
                "Flashback": {"type": "Mana", "data": {"type": "SelfManaCost"}}
            },
        }
    ]:
        return None
    return grant


def graveyard_cards(kind: str) -> Json:
    return {
        "type": "Typed",
        "type_filters": [kind],
        "controller": "You",
        "properties": [{"type": "InZone", "zone": "Graveyard"}],
    }


def gains_flashback(code: Node, build: Build) -> str | None:
    """ "[Cards] gain flashback until end of turn. The flashback cost is equal to its mana
    cost." as `gain_flashback(..)` of the targeted card, or of each instant and sorcery card
    in your graveyard."""
    value = flashback_grant(code)
    if value is None:
        return None
    where = "GenericEffect:flashback"
    if build.scope.all_players:
        raise Unsupported(f"{where}: for each player", f"{where}.player_scope")
    grant = Node(value, "generic static")
    code.take("static_abilities")
    grant.expect("mode", "Continuous", required=True)
    for key in ("condition", "affected_zone", "effect_zone"):
        grant.expect(key, None)
    grant.expect("active_zones", [])
    grant.expect("characteristic_defining", False)
    grant.take("description")
    grant.take("modifications")
    affected = grant.take("affected")
    aimed = code.take("target")
    grant.finish()
    durations = {code.take("duration"), build.scope.duration} - {None}
    if durations != {"UntilEndOfTurn"}:
        raise Unsupported(f"{where}: duration {durations}", f"{where}.duration")
    text = build.description
    if aimed is not None:
        if affected != {"type": "ParentTarget"} or not TARGET_FLASHBACK.search(text):
            raise Unsupported(f"{where}: unsupported target", f"{where}.target")
        result = target(aimed, build, build.scope.up_to)
        if not result.objects or result.kind != "GraveyardCard":
            raise Unsupported(f"{where}: unsupported target", f"{where}.target")
        build.add_target(result.spec)
        return f"gain_flashback({result.objects})"
    both = {
        "type": "Or",
        "filters": [graveyard_cards("Instant"), graveyard_cards("Sorcery")],
    }
    if affected != both or not EACH_FLASHBACK.search(text):
        raise Unsupported(f"{where}: unsupported cards", f"{where}.affected")
    return (
        "gain_flashback(Objects::All { zone: Zone::Graveyard, filter: "
        "Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]) })"
    )


for _key, (_words, _expression) in BARE.items():
    GRANTED_KEYWORDS.register(_key, bare(_key, _words, _expression))
for _key, (_words, _least, _most, _expression) in NUMBERED.items():
    GRANTED_KEYWORDS.register(_key, numbered(_key, _words, _least, _most, _expression))
GRANTED_KEYWORDS.register("Ward", ward)
GRANTED_KEYWORDS.register("CumulativeUpkeep", cumulative_upkeep)
GRANTED_KEYWORDS.register("BandsWithOther", bands_with_other)
GRANTED_KEYWORDS.register("Flanking", flanking)
MODIFICATION_FOLDS.add(split_flanking)
GENERIC_EFFECT_HEADS.add(gains_flashback)
