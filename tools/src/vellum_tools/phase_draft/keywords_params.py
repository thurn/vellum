"""Phase keywords with a cost or a number, read into Vellum's keyword constructors.

Each reader checks the parameter Phase gives against the keyword's printed line in the
Oracle text, because Phase drops some of what a line says (the "at random" of a discard
cost, the quality of a cost). A line that disagrees is `Unsupported`, never guessed.
"""

from __future__ import annotations

import re
from .. import render_diff
from .build import Ability, Build, Drop
from .costs import mana_cost
from .node import Json, Node, Unsupported, node_kind, number
from .registry import KEYWORDS, KeywordReader
from .targets import target

MANA = r"(?:\{[^{}]+\})+"
SYMBOLS: re.Pattern[str] = re.compile(r"\{[^{}]+\}")
BASIC_TYPES = ("Plains", "Island", "Swamp", "Mountain", "Forest")
WORDS = {"a": 1, "an": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6}
SPELL: Json = {
    "kind": "Spell",
    "cost": None,
    "sub_ability": None,
    "duration": None,
    "description": None,
    "target_prompt": None,
    "sorcery_speed": False,
    "condition": None,
    "optional_targeting": False,
    "optional": False,
    "forward_result": False,
}
FIXED_ONE: Json = {"type": "Fixed", "value": 1}


def reject(key: str, field: str = "") -> Unsupported:
    kind = node_kind("keyword", key) + (f".{field}" if field else "")
    return Unsupported(f"{kind}: unsupported keyword shape", kind)


def parts(build: Build) -> list[str]:
    """The keywords of the face's Oracle lines, one per entry, splitting a line such as
    "Flying, prowess" or "Protection from red; banding" the way Oracle groups them."""
    return [
        part
        for line in build.oracle_lines
        for part in (
            re.split(r"[,;] ", line)
            if re.search(r"[,;] ", line)
            and render_diff.KEYWORD_LINE.fullmatch(line.lower())
            else [line]
        )
    ]


def printed(key: str, build: Build, pattern: str) -> re.Match[str]:
    """The one Oracle part that matches `pattern` in full, which sets the description."""
    found = [
        match
        for part in parts(build)
        if (match := re.fullmatch(pattern, part, re.IGNORECASE)) is not None
    ]
    if len(found) != 1:
        build.description = next(
            (p for p in parts(build) if p.casefold().startswith(key.casefold())), ""
        )
        raise reject(key, "template")
    build.description = found[0][0]
    return found[0]


def checked_cost(key: str, value: object, text: str) -> str:
    """The `mana(..)` expression of a Phase mana cost, which must name the symbols the
    Oracle line prints."""
    try:
        cost = mana_cost(value)
    except Unsupported as error:
        raise reject(key, "cost") from error
    phase = SYMBOLS.findall(cost) or ["{0}"]
    if sorted(phase) != sorted(SYMBOLS.findall(text)):
        raise reject(key, "cost")
    return cost


def cost_of(key: str, value: object, build: Build) -> str:
    """The cost of a line such as "Echo {3}{W}{W}"."""
    match = printed(key, build, rf"{key} ({MANA})")
    return checked_cost(key, value, match[1])


def count_of(key: str, value: object, build: Build, least: int, most: int) -> int:
    match = printed(key, build, rf"{key} ([0-9]+)")
    try:
        count = number(value, least, most)
    except Unsupported as error:
        raise reject(key, "n") from error
    if str(count) != match[1]:
        raise reject(key, "n")
    return count


def bare(key: str, expression: str) -> KeywordReader:
    def read(value: object, build: Build) -> Ability:
        if value is not None:
            raise reject(key, "type")
        printed(key, build, key)
        return Ability(expression)

    return read


def casting(key: str, option: str, ability: str = "") -> KeywordReader:
    """A keyword that is a casting option, with the ability it also has, if it does."""

    def read(value: object, build: Build) -> Ability | str:
        cost = cost_of(key, value, build)
        build.casting.append(option.format(cost=cost))
        return Ability(ability) if ability else ""

    return read


def plain_cost(key: str, expression: str) -> KeywordReader:
    def read(value: object, build: Build) -> Ability:
        return Ability(expression.format(cost=cost_of(key, value, build)))

    return read


def unearth(value: object, build: Build) -> Ability:
    cost = cost_of("Unearth", value, build)
    index = build.next_index()
    if index + 1 > 7:
        raise reject("Unearth", "index")
    build.following.append("Ability::unearth_exile()")
    return Ability.with_relative_index(f"Ability::unearth({cost}, $INDEX)", index, 1)


def suspend(value: object, build: Build) -> Ability:
    node = Node(value, "keyword:Suspend")
    count, cost = node.take("count"), node.take("cost")
    node.finish()
    match = printed("Suspend", build, rf"Suspend ([0-9]+)—({MANA})")
    if type(count) is not int or not 1 <= count <= 10 or str(count) != match[1]:
        raise reject("Suspend", "count")
    # Suspend is the keyword ability plus the two special actions that exile the card and
    # cast it from exile, which the definition check requires beside it.
    build.following.extend(["SUSPEND_UPKEEP", "SUSPEND_CAST"])
    return Ability(
        f"Ability::suspend({count}, {checked_cost('Suspend', cost, match[2])})"
    )


def flashback(value: object, build: Build) -> str:
    node = Node(value, "keyword:Flashback")
    kind = node.take("type")
    if kind == "Mana":
        cost = checked_cost(
            "Flashback",
            node.take("data"),
            printed("Flashback", build, rf"Flashback ({MANA})")[1],
        )
        node.finish()
        build.casting.append(f"CastingOption::Flashback {{ cost: {cost}, parts: &[] }}")
        return ""
    # Only "Flashback—Sacrifice [number] creatures." has a printed form Phase keeps whole.
    if kind != "NonMana":
        raise reject("Flashback", "type")
    data = Node(node.take("data"), "keyword:Flashback")
    node.finish()
    if data.take("type") != "Sacrifice":
        raise reject("Flashback", "cost")
    sacrificed, count = data.take("target"), data.take("count")
    data.finish()
    match = printed("Flashback", build, r"Flashback—Sacrifice (\w+) creatures?\.?")
    if (
        sacrificed
        != {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": None,
            "properties": [],
        }
        or type(count) is not int
        or WORDS.get(match[1].lower()) != count
    ):
        raise reject("Flashback", "cost")
    build.casting.append(
        "CastingOption::Flashback { cost: ManaCost::generic(0), "
        f"parts: &[CostPart::sacrifice_n(creature(), {count})] }}"
    )
    return ""


def activated(cost: Json, effect: Json, **extra: object) -> Json:
    return {
        **SPELL,
        "kind": "Activated",
        "cost": cost,
        "effect": effect,
        **extra,
    }


def discard_cost(mana: object) -> Json:
    return {
        "type": "Composite",
        "costs": [
            {"type": "Mana", "cost": mana},
            {
                "type": "Discard",
                "count": 1,
                "filter": None,
                "random": False,
                "self_ref": True,
            },
        ],
    }


def only(expected: Json) -> Drop:
    def drop(field: str, raw: Json) -> bool:
        return field == "abilities" and raw == expected

    return drop


def cycling(value: object, build: Build) -> Ability:
    cost = cost_of("Cycling", value, build)
    # Phase also lists the ability that the keyword stands for.
    build.drops.append(
        only(
            activated(
                discard_cost(value),
                {"type": "Draw", "count": FIXED_ONE},
                activation_zone="Hand",
            )
        )
    )
    return Ability(f"Ability::cycling({cost})")


def typecycling(value: object, build: Build) -> Ability:
    node = Node(value, "keyword:Typecycling")
    cost, subtype = node.take("cost"), node.take("subtype")
    node.finish()
    if subtype == "Basic Land":
        match = printed("Typecycling", build, rf"Basic landcycling ({MANA})")
        filters: Json = {
            "type": "Typed",
            "type_filters": ["Land"],
            "controller": None,
            "properties": [{"type": "HasSupertype", "value": "Basic"}],
        }
        search = (
            "Filter::All(&[Filter::Supertypes(Supertypes::BASIC), "
            "Filter::Types(Types::LAND)])"
        )
    elif subtype in BASIC_TYPES:
        match = printed("Typecycling", build, rf"{subtype}cycling ({MANA})")
        filters = {
            "type": "Typed",
            "type_filters": ["Card", {"Subtype": subtype}],
            "controller": None,
            "properties": [],
        }
        search = f"Filter::Subtype(Subtype::{subtype})"
    else:
        raise reject("Typecycling", "subtype")
    expression = (
        f"Ability::typecycling({checked_cost('Typecycling', cost, match[1])}, "
        f"&typecycling_search({search}))"
    )
    shuffle = {
        **SPELL,
        "effect": {"type": "Shuffle", "target": {"type": "Controller"}},
    }
    build.drops.append(
        only(
            activated(
                discard_cost(cost),
                {
                    "type": "SearchLibrary",
                    "count": FIXED_ONE,
                    "filter": filters,
                    "reveal": True,
                },
                sub_ability=shuffle,
                activation_zone="Hand",
            )
        )
    )
    return Ability(expression)


def ninjutsu(value: object, build: Build) -> Ability:
    cost = cost_of("Ninjutsu", value, build)
    build.drops.append(
        only(
            {
                **SPELL,
                "kind": "Activated",
                "effect": {"handler": "NinjutsuFamily", "type": "RuntimeHandled"},
                "cost": {
                    "type": "NinjutsuFamily",
                    "variant": "Ninjutsu",
                    "mana_cost": value,
                },
            }
        )
    )
    return Ability(f"Ability::ninjutsu({cost})")


def ward(value: object, build: Build) -> Ability:
    node = Node(value, "keyword:Ward")
    kind = node.take("type")
    if kind == "Mana":
        cost = checked_cost(
            "Ward", node.take("data"), printed("Ward", build, rf"Ward ({MANA})")[1]
        )
        node.finish()
        return Ability(f"Ability::ward(Cost::mana({cost}))")
    if kind == "PayLife":
        life = node.take("data")
        node.finish()
        match = printed("Ward", build, r"Ward—Pay ([0-9]+) life\.?")
        if type(life) is not int or str(life) != match[1]:
            raise reject("Ward", "cost")
        return Ability(f"Ability::ward(Cost::of_parts(&[CostPart::Life({life})]))")
    if kind == "DiscardCard":
        node.finish()
        # Phase drops "at random" from "Ward—Discard a card at random."
        printed("Ward", build, r"Ward—Discard a card\.?")
        return Ability("Ability::ward(Cost::part(&CostPart::discard(Filter::Any)))")
    raise reject("Ward", "type")


def cumulative_upkeep(value: object, build: Build) -> Ability:
    if isinstance(value, dict):
        node = Node(value, "keyword:CumulativeUpkeep")
        node.expect("type", "Mana", required=True)
        mana = cost_of("Cumulative upkeep", node.take("cost"), build)
        node.finish()
        return Ability(f"Ability::cumulative_upkeep(Cost::mana({mana}))")
    if not isinstance(value, str):
        raise reject("CumulativeUpkeep", "type")
    if re.fullmatch(MANA, value):
        match = printed("Cumulative upkeep", build, rf"Cumulative upkeep ({MANA})")
        if match[1] != value:
            raise reject("CumulativeUpkeep", "cost")
        cost = f'Cost::mana(mana("{value}"))'
    elif life := re.fullmatch(r"Pay ([0-9]+) life", value):
        printed("Cumulative upkeep", build, rf"Cumulative upkeep—{value}\.?")
        cost = f"Cost::of_parts(&[CostPart::Life({life[1]})])"
    else:
        raise reject("CumulativeUpkeep", "cost")
    return Ability(f"Ability::cumulative_upkeep({cost})")


def numbered(name: str, least: int, most: int, expression: str) -> KeywordReader:
    def read(value: object, build: Build) -> Ability:
        count = count_of(name, value, build, least, most)
        return Ability(expression.format(n=count))

    return read


def landwalk(value: object, build: Build) -> str:
    if value not in BASIC_TYPES:
        raise reject("Landwalk", "type")
    printed("Landwalk", build, f"{value}walk")
    return f"Keywords::{str(value).upper()}WALK"


def affinity(value: object, build: Build) -> Ability:
    if value != {"controller": None, "properties": [], "type_filters": ["Artifact"]}:
        raise reject("Affinity", "filter")
    printed("Affinity", build, "Affinity for artifacts")
    return Ability("Ability::affinity(&AFFINITY_FOR_ARTIFACTS)")


def enchant(value: object, build: Build) -> Ability:
    try:
        result = target(value, build)
    except Unsupported as error:
        raise reject("Enchant", "filter") from error
    if result.kind != "Permanent" or not result.spec:
        raise reject("Enchant", "filter")
    spec = result.spec
    if spec.startswith("TargetSpec::one(TargetKind::Permanent, "):
        spec = (
            "TargetSpec::permanent("
            + spec[len("TargetSpec::one(TargetKind::Permanent, ") :]
        )
    line = [p for p in parts(build) if p.casefold().startswith("enchant ")]
    if len(line) != 1:
        raise reject("Enchant", "template")
    build.description = line[0]
    return Ability("Ability::spell()", targets=(spec,))


def fuse(value: object, build: Build) -> str:
    if value is not None:
        raise reject("Fuse", "type")
    printed("Fuse", build, "Fuse")
    build.casting.append("CastingOption::Fuse")
    return ""


for _key, _expression in (
    ("Prowess", "Ability::prowess()"),
    ("Cascade", "Ability::cascade()"),
    ("Storm", "Ability::storm()"),
    ("Exalted", "Ability::exalted()"),
    ("Rebound", "Ability::rebound()"),
):
    KEYWORDS.register(_key, bare(_key, _expression))
KEYWORDS.register("Cycling", cycling)
KEYWORDS.register("Typecycling", typecycling)
KEYWORDS.register("Flashback", flashback)
KEYWORDS.register("Morph", casting("Morph", "CastingOption::Morph(Cost::mana({cost}))"))
KEYWORDS.register(
    "Madness",
    casting("Madness", "CastingOption::Madness({cost})", "Ability::madness()"),
)
KEYWORDS.register(
    "Foretell",
    casting("Foretell", "CastingOption::Foretell({cost})", "Ability::foretell()"),
)
KEYWORDS.register("Buyback", casting("Buyback", "CastingOption::Buyback({cost})"))
KEYWORDS.register("Echo", plain_cost("Echo", "Ability::echo({cost})"))
KEYWORDS.register("Unearth", unearth)
KEYWORDS.register("Suspend", suspend)
KEYWORDS.register("Ninjutsu", ninjutsu)
KEYWORDS.register("Ward", ward)
KEYWORDS.register("CumulativeUpkeep", cumulative_upkeep)
KEYWORDS.register("Crew", numbered("Crew", 1, 255, "Ability::crew({n})"))
KEYWORDS.register("Toxic", numbered("Toxic", 1, 255, "Ability::toxic({n})"))
KEYWORDS.register("Bushido", numbered("Bushido", 1, 15, "Ability::bushido({n})"))
KEYWORDS.register("Landwalk", landwalk)
KEYWORDS.register("Affinity", affinity)
KEYWORDS.register("Enchant", enchant)
KEYWORDS.register("Fuse", fuse)
