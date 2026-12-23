"""Phase keywords printed as a name, a fixed count, or a Commander designation."""

from __future__ import annotations

import json
import re

from ... import card_store, render_diff
from ..build import Ability, Build, Drop
from ..node import COLORS, Json, Node, Unsupported, node_kind, number
from ..registry import KEYWORDS, KeywordReader

BARE: dict[str, tuple[str, str, tuple[str, ...]]] = {
    "Persist": ("Persist", "Ability::persist()", ()),
    "Undying": ("Undying", "Ability::undying()", ()),
    "Sunburst": ("Sunburst", "Ability::sunburst()", ()),
    "Mentor": ("Mentor", "Ability::mentor()", ()),
    "Evolve": ("Evolve", "Ability::evolve()", ()),
    "Exploit": ("Exploit", "Ability::exploit()", ()),
    "Battlecry": ("Battle cry", "Ability::battle_cry()", ()),
    "SplitSecond": ("Split second", "Ability::split_second()", ()),
    "Daybound": ("Daybound", "Ability::daybound()", ()),
    "Nightbound": ("Nightbound", "Ability::nightbound()", ()),
    "StartYourEngines": ("Start your engines!", "Ability::start_your_engines()", ()),
    "Soulbond": ("Soulbond", "Ability::soulbond()", ("Ability::soulbond_other()",)),
}
# The constructors' bounds and any further abilities of the same Oracle clause.
NUMBERED: dict[str, tuple[int, int, str, tuple[str, ...]]] = {
    "Modular": (1, 10, "Ability::modular({n})", ("Ability::modular_dies()",)),
    "Soulshift": (1, 10, "Ability::soulshift({n})", ()),
    "Fading": (0, 10, "Ability::fading({n})", ("Ability::fading_upkeep()",)),
    "Vanishing": (
        0,
        10,
        "Ability::vanishing({n})",
        ("Ability::vanishing_upkeep()", "Ability::vanishing_sacrifice()"),
    ),
    "Bloodthirst": (0, 10, "Ability::bloodthirst({n})", ()),
    "Annihilator": (1, 15, "Ability::annihilator({n})", ()),
    "Devour": (0, 10, "Ability::devour({n})", ()),
    "Renown": (1, 10, "Ability::renown({n})", ()),
    "Dredge": (0, 255, "Ability::replacing(&Replacement::dredge({n}))", ()),
    "Hideaway": (1, 10, "Ability::hideaway({n})", ()),
    "Firebending": (1, 10, "firebending({n})", ()),
}
UNSUPPORTED = (
    "Backup",
    "Myriad",
    "CommanderNinjutsu",
    "DoubleTeam",
    "TrampleOverPlaneswalkers",
    "ReadAhead",
    "Ripple",
)
NUMBERED_LINE: re.Pattern[str] = re.compile(r"([A-Za-z]+) ([0-9]+)")
VARIABLE_COUNT: re.Pattern[str] = re.compile(r"([A-Za-z]+) X(?:$|[,. ])")
PARTNER_VARIANT: re.Pattern[str] = re.compile(r"Partner—([A-Za-z][A-Za-z &'’-]*)")
COMPANION_LINE: re.Pattern[str] = re.compile(
    r"Companion — Each permanent card in your starting deck has mana value ([0-9]+) or less\."
)


def reject(key: str, field: str = "") -> Unsupported:
    kind = node_kind("keyword", key) + (f".{field}" if field else "")
    return Unsupported(f"{kind}: unsupported keyword shape", kind)


def keyword_node(key: str, value: object) -> Node:
    if not isinstance(value, dict):
        raise reject(key, "type")
    return Node(value, node_kind("keyword", key))


def keyword_parts(build: Build) -> list[str]:
    """Separate keywords only on lines that the Oracle normalizer also splits."""
    return [
        part
        for line in build.oracle_lines
        for part in (
            line.split(", ")
            if ", " in line and render_diff.KEYWORD_LINE.fullmatch(line.lower())
            else [line]
        )
    ]


def exact_line(key: str, printed: str, build: Build) -> None:
    for part in keyword_parts(build):
        if part.casefold() == printed.casefold():
            build.description = part
            return
    raise reject(key, "template")


def bare(
    key: str, printed: str, expression: str, following: tuple[str, ...] = ()
) -> KeywordReader:
    def read(value: object, build: Build) -> Ability:
        exact_line(key, printed, build)
        if value is not None:
            raise reject(key, "type")
        build.following.extend(following)
        return Ability(expression)

    return read


def printed_count(key: str, value: object, build: Build, least: int, most: int) -> int:
    parts = build.oracle_lines if key == "Devour" else keyword_parts(build)
    keyword = key.casefold()
    matches: list[tuple[str, str]] = []
    for part in parts:
        if (variable := VARIABLE_COUNT.match(part)) and variable[
            1
        ].casefold() == keyword:
            build.description = part
            raise reject(key, "x")
        if (fixed := NUMBERED_LINE.fullmatch(part)) and fixed[1].casefold() == keyword:
            matches.append((part, fixed[2]))
    if not matches:
        build.description = next(
            (part for part in parts if part.casefold().startswith(f"{keyword} ")), ""
        )
        raise reject(key, "template")
    build.description = matches[0][0]
    try:
        count = number(value, least, most)
    except Unsupported as error:
        raise reject(key, "n") from error
    # Draft assembly matches candidates against Oracle clauses, including repeated
    # clauses. Giving it the individual keyword lets Oracle determine the count.
    for part, printed in matches:
        if str(count) == printed:
            build.description = part
            return count
    raise reject(key, "cost")


def numbered(
    key: str, least: int, most: int, expression: str, following: tuple[str, ...]
) -> KeywordReader:
    def read(value: object, build: Build) -> Ability:
        count = printed_count(key, value, build, least, most)
        build.following.extend(following)
        return Ability(expression.format(n=count))

    return read


def fabricate(value: object, build: Build) -> Ability:
    count = printed_count("Fabricate", value, build, 0, 5)
    build.uses.add("use crate::tokens::{SERVO, fabricate};")
    build.creating.append("&SERVO")
    return Ability(f"fabricate({count})")


def expansion_spell(
    effect: Json, *, duration: str | None = None, sub_ability: Json | None = None
) -> Json:
    return {
        "kind": "Spell",
        "effect": effect,
        "cost": None,
        "sub_ability": sub_ability,
        "duration": duration,
        "description": None,
        "target_prompt": None,
        "sorcery_speed": False,
        "condition": None,
        "optional_targeting": False,
        "optional": False,
        "forward_result": False,
    }


def token_expansion(
    name: str, count: int, colors: list[str], *, attacking: bool = False
) -> Json:
    return {
        "type": "Token",
        "name": name,
        "power": {"type": "Fixed", "value": 1},
        "toughness": {"type": "Fixed", "value": 1},
        "types": ["Creature", name],
        "colors": colors,
        "keywords": [],
        "tapped": attacking,
        "count": {"type": "Fixed", "value": count},
        "owner": {"type": "Controller"},
        "enters_attacking": attacking,
    }


def expansion(
    description: str, mode: str, execute: Json, *, enters: bool = False
) -> Drop:
    expected: Json = {
        "mode": mode,
        "execute": execute,
        "valid_card": {"type": "SelfRef"} if enters else None,
        "origin": None,
        "destination": "Battlefield" if enters else None,
        "trigger_zones": [],
        "phase": None,
        "optional": False,
        "damage_kind": "Any",
        "secondary": False,
        "valid_target": None,
        "valid_source": None,
        "description": description,
        "constraint": None,
        "condition": None,
        "batched": False,
    }

    def drop(field: str, raw: Json) -> bool:
        return field == "triggers" and raw == expected

    return drop


def mobilize(value: object, build: Build) -> Ability:
    node = keyword_node("Mobilize", value)
    if node.take("type") != "Fixed":
        raise reject("Mobilize", "type")
    count = printed_count("Mobilize", node.take("value"), build, 0, 255)
    node.finish()
    subtype = "Warrior"
    # The expansion names the Warrior token by its bare `printed::token::` constant, which
    # the crate's build script refuses when the printings its cards link differ (each then
    # has a suffixed constant). A token is named for its subtypes plus "Token" (CR 111.4).
    if len(build.crate_token_faces(f"{subtype} Token")) > 1:
        raise Unsupported(
            "keyword:Mobilize: the cards of this crate link Warrior tokens that differ",
            "keyword:Mobilize.token",
        )
    build.drops.append(
        expansion(
            "Mobilize — create Warrior tokens tapped and attacking",
            "Attacks",
            expansion_spell(
                token_expansion(subtype, count, ["Red"], attacking=True),
                duration="UntilEndOfCombat",
            ),
        )
    )
    build.creating.append("&WARRIOR")
    build.statics.append("static WARRIOR: CardDef = Token::WarriorToken.card();")
    index = build.next_index()
    build.following.append("Ability::mobilize_sacrifice()")
    return Ability.with_relative_index(
        f"Ability::mobilize(&sequence(&Ability::mobilize_steps(Amount::Fixed({count}), $INDEX, &WARRIOR)))",
        index,
        1,
    )


def living_weapon(value: object, build: Build) -> Ability:
    exact_line("LivingWeapon", "Living weapon", build)
    if value is not None:
        raise reject("LivingWeapon", "type")
    build.creating.append("&PHYREXIAN_GERM")
    build.uses.add("use crate::tokens::{PHYREXIAN_GERM, living_weapon};")
    return Ability("living_weapon()")


def job_select(value: object, build: Build) -> Ability:
    exact_line("JobSelect", "Job select", build)
    if value is not None:
        raise reject("JobSelect", "type")
    build.drops.append(
        expansion(
            "Job select — create Hero token and attach",
            "ChangesZone",
            expansion_spell(
                token_expansion("Hero", 1, []),
                sub_ability=expansion_spell(
                    {"type": "Attach", "target": {"type": "LastCreated"}}
                ),
            ),
            enters=True,
        )
    )
    build.creating.append("&HERO")
    build.uses.add("use crate::tokens::{HERO, job_select};")
    return Ability("job_select()")


def companion(value: object, build: Build) -> Ability:
    node = keyword_node("Companion", value)
    build.description = next(
        (line for line in build.oracle_lines if line.startswith("Companion — ")), ""
    )
    if node.take("type") != "MaxPermanentManaValue":
        raise reject("Companion", "type")
    raw = node.take("data")
    node.finish()
    match = COMPANION_LINE.fullmatch(build.description)
    if match is None:
        raise reject("Companion", "template")
    try:
        count = number(raw, most=127)
    except Unsupported as error:
        raise reject("Companion", "n") from error
    if str(count) != match[1]:
        raise reject("Companion", "cost")
    return Ability(
        "Ability::companion(&DeckCondition { "
        f"each: Filter::Types(Types::PERMANENT), has: mana_value_at_most({count}) }})"
    )


def hexproof_from(value: object, build: Build) -> str:
    node = keyword_node("HexproofFrom", value)
    build.description = next(
        (
            part
            for part in keyword_parts(build)
            if part.lower().startswith("hexproof from ")
        ),
        "",
    )
    if node.take("type") != "Color":
        raise reject("HexproofFrom", "type")
    color = node.take("data")
    node.finish()
    if not isinstance(color, str) or color == "Colorless" or color not in COLORS:
        raise reject("HexproofFrom", "data")
    exact_line("HexproofFrom", f"Hexproof from {color.lower()}", build)
    return f"Keywords::HEXPROOF_FROM_{color.upper()}"


def partner_with(name: object, build: Build) -> str:
    build.description = next(
        (line for line in build.oracle_lines if line.startswith("Partner with ")), ""
    )
    if not isinstance(name, str) or build.description != f"Partner with {name}":
        raise reject("Partner", "with")
    with card_store.Store() as store:
        if store.card(name) is None:
            raise reject("Partner", "with")
    literal = json.dumps(name, ensure_ascii=False)
    build.following.append(
        f"partner_with_trigger(&may(target_player(), &partner_with_search({literal})))"
    )
    return f"PartnerWith({literal})"


def partner(value: object, build: Build) -> Ability:
    node = keyword_node("Partner", value)
    kind = node.take("type")
    if kind == "With":
        name = node.take("data")
        node.finish()
        variant = partner_with(name, build)
    else:
        node.finish()
        variant = partner_variant(kind, build)
    return Ability(f"Ability::commander_keyword(CommanderKeyword::{variant})")


def partner_variant(kind: object, build: Build) -> str:
    if kind == "Generic":
        for line in build.oracle_lines:
            if line == "Partner":
                build.description = line
                return "Partner"
            if match := PARTNER_VARIANT.fullmatch(line):
                build.description = line
                return f"PartnerVariant({json.dumps(match[1], ensure_ascii=False)})"
        raise reject("Partner", "template")
    if kind == "FriendsForever":
        if "Friends forever" in build.oracle_lines:
            build.description = "Friends forever"
            return "FriendsForever"
        exact_line("Partner", "Partner—Friends forever", build)
        return 'PartnerVariant("Friends forever")'
    if kind == "CharacterSelect":
        exact_line("Partner", "Partner—Character select", build)
        return 'PartnerVariant("Character select")'
    if kind == "ChooseABackground":
        exact_line("Partner", "Choose a Background", build)
        return "ChooseABackground"
    if kind == "DoctorsCompanion":
        exact_line("Partner", "Doctor's companion", build)
        return "DoctorsCompanion"
    raise reject("Partner", "type")


def unsupported(key: str) -> KeywordReader:
    def read(value: object, build: Build) -> Ability:
        raise reject(key)

    return read


for _key, (_printed, _expression, _following) in BARE.items():
    KEYWORDS.register(_key, bare(_key, _printed, _expression, _following))
for _key, (_least, _most, _expression, _following) in NUMBERED.items():
    KEYWORDS.register(_key, numbered(_key, _least, _most, _expression, _following))
for _key in UNSUPPORTED:
    KEYWORDS.register(_key, unsupported(_key))

KEYWORDS.register("Fabricate", fabricate)
KEYWORDS.register("Mobilize", mobilize)
KEYWORDS.register("LivingWeapon", living_weapon)
KEYWORDS.register("JobSelect", job_select)
KEYWORDS.register("Companion", companion)
KEYWORDS.register("HexproofFrom", hexproof_from)
KEYWORDS.register("Partner", partner)
