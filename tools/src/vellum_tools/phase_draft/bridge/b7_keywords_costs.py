"""Keywords whose printed costs or casting rules Phase parses separately."""

from __future__ import annotations

import re
from typing import cast

from ..build import Ability, Build
from ..costs import mana_cost
from ..node import COLORS, Json, Node, Unsupported, node_kind, number
from ..registry import KEYWORDS, KeywordReader

MANA = r"(?:\{[^{}]+\})+"
ESCAPE: re.Pattern[str] = re.compile(
    rf"Escape—({MANA}), Exile (\w+) other cards from your graveyard\."
)
CRAFT: re.Pattern[str] = re.compile(
    rf"Craft with ((?:(?:a|an) )?(?:creature|artifact)|one or more creatures) ({MANA})"
)
SPLICE: re.Pattern[str] = re.compile(rf"Splice onto Arcane ({MANA})")
CAST_COST: re.Pattern[str] = re.compile(rf"(\w[\w ]*) ({MANA})")
NUMBERED: re.Pattern[str] = re.compile(r"(\w+) (\d+)")
EXILE_COUNTS = {"two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "eight": 8}
GIFT = {
    "Card": ("Gift a card", "GIFT_A_CARD", ""),
    "Treasure": ("Gift a Treasure", "GIFT_A_TREASURE", "TREASURE"),
    "Food": ("Gift a Food", "GIFT_A_FOOD", "FOOD"),
    "TappedFish": ("Gift a tapped Fish", "GIFT_A_TAPPED_FISH", "FISH"),
}
CASTING = {
    "Dash": ("CastingOption::Dash({cost})", ("Ability::dash()",)),
    "Warp": ("CastingOption::warp({cost})", ()),
    "Miracle": ("CastingOption::Miracle({cost})", ("Ability::miracle()",)),
    "Disturb": ("CastingOption::Disturb({cost})", ()),
    "MoreThanMeetsTheEye": ("CastingOption::MoreThanMeetsTheEye({cost})", ()),
    "Blitz": (
        "CastingOption::Blitz {{ cost: {cost}, parts: &[] }}",
        ("Ability::blitz()", "Ability::BLITZ_DRAW"),
    ),
    "Emerge": (
        "CastingOption::emerge({cost}, "
        "&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])",
        (),
    ),
    "Offspring": ("CastingOption::Offspring({cost})", ("Ability::offspring()",)),
    "Disguise": ("CastingOption::Disguise(Cost::mana({cost}))", ()),
    "Megamorph": ("CastingOption::Megamorph(Cost::mana({cost}))", ()),
}
UNSUPPORTED_KEYWORDS = (
    "Overload",
    "Entwine",
    "Spree",
    "Impending",
    "Fortify",
)


def reject(name: str, field: str = "") -> Unsupported:
    kind = node_kind("keyword", name)
    if field:
        kind += f".{field}"
    return Unsupported(f"{kind}: unsupported keyword shape", kind)


def keyword_line(name: str, build: Build, field: str = "template") -> str:
    lines = [
        line
        for line in build.oracle_lines
        if line == name or line.startswith((f"{name} ", f"{name}—"))
    ]
    if len(lines) != 1:
        raise reject(name, field)
    build.description = lines[0]
    return lines[0]


def checked_cost(name: str, value: object, printed: str) -> str:
    try:
        cost = mana_cost(value)
    except Unsupported as error:
        raise reject(name, "cost") from error
    # Mana symbols of the same cost can be listed in different orders.
    phase = re.findall(r"\{[^{}]+\}", cost) or ["{0}"]
    if sorted(phase) != sorted(re.findall(r"\{[^{}]+\}", printed)):
        raise reject(name, "cost")
    return cost


def printed_cost(name: str, value: object, build: Build) -> str:
    error_field = "template" if name in {"Blitz", "Emerge"} else "cost"
    matches = [
        match
        for line in build.oracle_lines
        if (match := CAST_COST.fullmatch(line)) is not None
        # "More Than Meets the Eye" is `MoreThanMeetsTheEye` in Phase's data.
        and match[1].replace(" ", "").lower() == name.lower()
    ]
    if len(matches) != 1:
        keyword_line(name, build, error_field)
        raise reject(name, error_field)
    match = matches[0]
    build.description = match[0]
    return checked_cost(name, value, match[2])


def casting(name: str) -> KeywordReader:
    option: str = CASTING[name][0]
    abilities: tuple[str, ...] = CASTING[name][1]

    def read(value: object, build: Build) -> Ability | str:
        cost = printed_cost(name, value, build)
        # CR 702.37a, 702.168a: a card cast face down with these turns face up as a
        # creature, so the engine holds them only on a creature card's face.
        types = build.card_type
        if name in ("Disguise", "Megamorph") and isinstance(types, dict):
            if "Creature" not in cast("list[str]", cast(Json, types).get("core_types")):
                raise reject(name, "noncreature")
        build.casting.append(option.format(cost=cost))
        if name == "Offspring":
            build.excepts.append("CopyException::ONE_ONE")
        if not abilities:
            return ""
        build.following.extend(abilities[1:])
        return Ability(abilities[0])

    return read


def escape(value: object, build: Build) -> Ability:
    match = ESCAPE.fullmatch(keyword_line("Escape", build))
    if match is None:
        raise reject("Escape", "template")
    node = Node(value, "keyword:Escape")
    value_cost = node.take("cost")
    count = node.take("exile_count")
    node.finish()
    if type(count) is not int or EXILE_COUNTS.get(match[2]) != count:
        raise reject("Escape", "template")
    cost = checked_cost("Escape", value_cost, match[1])
    build.casting.append(
        f"CastingOption::Escape {{ cost: {cost}, "
        f"parts: &[CostPart::exile_other({count}, Zone::Graveyard, Filter::Any)] }}"
    )
    return Ability("Ability::escape()")


def bare_casting(name: str) -> KeywordReader:
    def read(value: object, build: Build) -> str:
        if value is not None or keyword_line(name, build) != name:
            raise reject(name)
        build.casting.append(f"CastingOption::{name}")
        return ""

    return read


def printed_number(name: str, value: object, build: Build, most: int = 255) -> int:
    line = keyword_line(name, build, "n")
    if re.match(rf"^{name} X\b", line):
        raise reject(name, "x")
    match = NUMBERED.fullmatch(line)
    if match is None:
        raise reject(name, "n")
    try:
        count = number(value, most=most)
    except Unsupported as error:
        raise reject(name, "n") from error
    if str(count) != match[2]:
        raise reject(name, "n")
    return count


def keyword_effect(raw: object, effect: Json, condition: Json | None = None) -> bool:
    return raw == {
        "kind": "Spell",
        "effect": effect,
        "condition": condition,
        "cost": None,
        "sub_ability": None,
        "duration": None,
        "description": None,
        "target_prompt": None,
        "sorcery_speed": False,
        "optional_targeting": False,
        "optional": False,
        "forward_result": False,
    }


def casualty_expansion(field: str, raw: Json) -> bool:
    return (
        field == "triggers"
        and raw
        == {
            "mode": "SpellCast",
            "description": "Casualty — copy this spell when cast with casualty paid",
            "valid_card": {"type": "SelfRef"},
            "origin": None,
            "destination": None,
            "trigger_zones": ["Stack"],
            "phase": None,
            "optional": False,
            "damage_kind": "Any",
            "secondary": False,
            "valid_target": None,
            "valid_source": None,
            "constraint": None,
            "condition": None,
            "batched": False,
            "execute": raw.get("execute"),
        }
        and keyword_effect(
            raw.get("execute"),
            {"type": "CopySpell", "target": {"type": "SelfRef"}},
            {"type": "AdditionalCostPaid"},
        )
    )


def casualty(value: object, build: Build) -> str:
    count = printed_number("Casualty", value, build, most=3)
    build.casting.append(f"CastingOption::Casualty({count})")
    build.drops.append(casualty_expansion)
    return ""


def gift(value: object, build: Build) -> Ability | str | None:
    node = Node(value, "keyword:Gift")
    kind = node.take("type")
    node.finish()
    line: str = keyword_line("Gift", build)
    if not isinstance(kind, str) or kind not in GIFT or line != GIFT[kind][0]:
        raise reject("Gift", "template")
    if "CastingOption::Gift" in build.casting:
        return None
    _, delivery, token = GIFT[kind]
    build.casting.append("CastingOption::Gift")
    imports = []
    if token:
        build.creating.append(f"&{token}")
        imports.append(token)
    if not build.is_spell:
        imports.insert(0, delivery)
        effect: Json = {"type": "GiftDelivery", "kind": {"type": kind}}

        def expansion(field: str, raw: Json) -> bool:
            return (
                field == "triggers"
                and raw
                == {
                    "mode": "ChangesZone",
                    "description": line,
                    "valid_card": {"type": "SelfRef"},
                    "origin": None,
                    "destination": "Battlefield",
                    "trigger_zones": ["Battlefield"],
                    "phase": None,
                    "optional": False,
                    "damage_kind": "Any",
                    "secondary": False,
                    "valid_target": None,
                    "valid_source": None,
                    "constraint": None,
                    "condition": None,
                    "batched": False,
                    "execute": raw.get("execute"),
                }
                and keyword_effect(
                    raw.get("execute"), effect, {"type": "AdditionalCostPaid"}
                )
            )

        # Phase usually lists only the keyword. Some shapes also spell out delivery.
        build.optional_drops.append(expansion)
    if imports:
        names = imports[0] if len(imports) == 1 else f"{{{', '.join(imports)}}}"
        build.uses.add(f"use crate::tokens::{names};")
    return "" if build.is_spell else Ability(f"Ability::gift_enters(&{delivery})")


def encore(value: object, build: Build) -> Ability:
    cost = printed_cost("Encore", value, build)
    index = build.next_index()
    build.following.append("Ability::encore_sacrifice()")
    return Ability.with_relative_index(
        f"Ability::encore({cost}, "
        "&for_each_player(each_opponent(), &sequence(&Ability::encore_steps($INDEX))))",
        index,
        1,
    )


def graveyard_copy(name: str) -> KeywordReader:
    def read(value: object, build: Build) -> Ability:
        cost = printed_cost(name, value, build)
        index = len(build.excepts)
        build.excepts.append({"Embalm": "EMBALMED", "Eternalize": "ETERNALIZED"}[name])
        return Ability(f"Ability::{name.lower()}({cost}, {index})")

    return read


def saddle(value: object, build: Build) -> Ability:
    count = printed_number("Saddle", value, build)
    return Ability(f"Ability::saddle({count})")


def reconfigure(value: object, build: Build) -> Ability:
    cost = printed_cost("Reconfigure", value, build)
    build.following.append(f"Ability::reconfigure_unattach({cost})")
    return Ability(f"Ability::reconfigure_attach({cost})")


def craft(value: object, build: Build) -> Ability:
    match = CRAFT.fullmatch(keyword_line("Craft", build))
    if match is None:
        raise reject("Craft", "template")
    material, printed = match.groups()
    cost = checked_cost("Craft", value, printed)
    target = (
        "Filter::Types(Types::ARTIFACT)"
        if material.endswith("artifact")
        else "creature()"
    )
    measure = "AtLeast" if material == "one or more creatures" else "Count"
    return Ability(
        f"Ability::craft(Cost::of({cost}, "
        f"&CostPart::craft(Chosen::materials({target}, Measure::{measure}(1)))))"
    )


def splice(value: object, build: Build) -> Ability:
    match = SPLICE.fullmatch(keyword_line("Splice", build))
    if isinstance(value, dict) and match is not None:
        node = Node(value, "keyword:Splice")
        node.expect("subtype", "Arcane", required=True)
        checked_cost("Splice", node.take("cost"), match[1])
        node.finish()
        value = "Arcane"
    if value != "Arcane" or match is None:
        raise reject("Splice", "template")
    printed = re.findall(r"\{([^{}]+)\}", match[1])
    colors = {symbol: color for color, symbol in COLORS.items()}
    generic = (
        int(printed.pop(0)) if printed[0].isascii() and printed[0].isdigit() else 0
    )
    cost = checked_cost(
        "Splice",
        {
            "type": "Cost",
            "shards": [colors.get(symbol, symbol) for symbol in printed],
            "generic": generic,
        },
        match[1],
    )
    build.statics.append(
        "static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));"
    )
    return Ability(f"Ability::splice_onto(&ARCANE, {cost})")


def plot(value: object, build: Build) -> Ability:
    cost = printed_cost("Plot", value, build)
    return Ability(f"Ability::plot({cost})")


def waterbend(value: object, build: Build) -> None:
    if value is not None:
        raise reject("Waterbend")
    additional = build.additional_cost
    if isinstance(additional, dict):
        payload = cast(Json, additional).get("data")
        if isinstance(payload, dict) and cast(Json, payload).get("type") == "Waterbend":
            raise reject("Waterbend", "additional_cost")


def unsupported(name: str) -> KeywordReader:
    def read(value: object, build: Build) -> None:
        raise reject(name)

    return read


for _name in CASTING:
    KEYWORDS.register(_name, casting(_name))
for _name in UNSUPPORTED_KEYWORDS:
    KEYWORDS.register(_name, unsupported(_name))
KEYWORDS.register("Escape", escape)
KEYWORDS.register("Retrace", bare_casting("Retrace"))
KEYWORDS.register("Bargain", bare_casting("Bargain"))
KEYWORDS.register("Assist", bare_casting("Assist"))
KEYWORDS.register("Casualty", casualty)
KEYWORDS.register("Gift", gift)
KEYWORDS.register("Encore", encore)
KEYWORDS.register("Embalm", graveyard_copy("Embalm"))
KEYWORDS.register("Eternalize", graveyard_copy("Eternalize"))
KEYWORDS.register("Saddle", saddle)
KEYWORDS.register("Reconfigure", reconfigure)
KEYWORDS.register("Craft", craft)
KEYWORDS.register("Splice", splice)
KEYWORDS.register("Plot", plot)
KEYWORDS.register("Waterbend", waterbend)
