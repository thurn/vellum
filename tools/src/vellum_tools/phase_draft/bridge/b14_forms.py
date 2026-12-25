"""Mutate, prototype and meld cards, which each have one printed face.

- "Mutate {cost}" is `CastingOption::mutate`, which names the face's spell ability that
  targets a non-Human creature and merges with it. Phase writes only the cost, so the
  ability is added here (CR 702.140a).
- "Prototype {cost} — P/T" is a casting option that the card store already gives the
  face, so the line is only checked, and the card is the face with its prototyped form
  (`Face::prototyped`).
- A meld card, and the melded face it turns into, is `card_with_shape` with the store's
  printed shape. Phase writes "if you both own and control ~ and a creature named [partner]"
  as two conditions about permanents, and `meld_shape` joins them into the one `MeldPair`
  condition, whose filter is also what `Effect::Meld` takes.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Ability, Build
from ..node import COLORS, Json, Node, Unsupported, items, number
from ..registry import CONDITIONS, EFFECTS, FACE_FINISHERS, KEYWORDS, TRIGGERS
from ..targets import filter_of
from ..trigger_events import finish
from .b7_keywords_costs import MANA, checked_cost, keyword_line, printed_cost, reject

# The layouts of one printed face that `card_of` assembles, besides a normal card's.
LAYOUTS: frozenset[str] = frozenset({"mutate", "prototype", "meld"})
PROTOTYPE: re.Pattern[str] = re.compile(rf"Prototype ({MANA}) — (\d+)/(\d+)")

# The index of the mutate spell ability is known only once the face lists every ability.
MUTATE_INDEX = "$MUTATE"
MUTATE_SPELL = Ability(
    "Ability::spell()",
    ("Effect::Mutate(target())",),
    (
        "TargetSpec::permanent(Filter::All(&[creature(), "
        "Filter::Not(&Filter::Subtype(Subtype::Human)), "
        "Filter::Owned(&Players::You)]))",
    ),
)


def symbols(cost: str) -> list[str]:
    """The mana symbols of `cost`, each hybrid symbol's colors in one order."""
    return sorted("/".join(sorted(s.split("/"))) for s in re.findall(r"\{([^{}]+)\}", cost))


def hybrid_cost(value: object, build: Build) -> str:
    """A mutate cost with hybrid symbols, which Phase names by their two colors
    ("BlackGreen"), as the card prints it once the two agree."""
    node = Node(value, "keyword:Mutate.cost")
    node.expect("type", "Cost", required=True)
    generic = number(node.take("generic", 0))
    shards = items(node.take("shards", []))
    node.finish()
    said = f"{{{generic}}}" if generic else ""
    for shard in shards:
        colors = re.findall(r"[A-Z][a-z]+", shard) if isinstance(shard, str) else []
        if "".join(colors) != shard or len(colors) not in (1, 2):
            raise reject("Mutate", "cost")
        if not all(color in COLORS for color in colors):
            raise reject("Mutate", "cost")
        said += "{" + "/".join(COLORS[color] for color in colors) + "}"
    printed = keyword_line("Mutate", build, "cost").removeprefix("Mutate ")
    if not re.fullmatch(MANA, printed) or symbols(printed) != symbols(said):
        raise reject("Mutate", "cost")
    return f'mana("{printed}")'


def mutate(value: object, build: Build) -> None:
    shards = cast(Json, value).get("shards") if isinstance(value, dict) else None
    hybrid = any(
        isinstance(shard, str) and shard not in COLORS for shard in items(shards or [])
    )
    cost = (
        hybrid_cost(value, build)
        if hybrid
        else printed_cost("Mutate", value, build)
    )
    build.casting.append(f"CastingOption::mutate({cost}, {MUTATE_INDEX})")


def mutate_ability(face: Json, abilities: list[Ability], build: Build) -> list[Ability]:
    found = [i for i, option in enumerate(build.casting) if MUTATE_INDEX in option]
    if not found:
        return abilities
    for i in found:
        build.casting[i] = build.casting[i].replace(MUTATE_INDEX, str(len(abilities)))
    return [*abilities, MUTATE_SPELL]


def prototype(value: object, build: Build) -> None:
    match = PROTOTYPE.fullmatch(keyword_line("Prototype", build))
    if match is None:
        raise reject("Prototype", "template")
    node = Node(value, "keyword:Prototype")
    checked_cost("Prototype", node.take("cost"), match[1])
    power, toughness = node.take("power"), node.take("toughness")
    node.finish()
    if (power, toughness) != (int(match[2]), int(match[3])):
        raise reject("Prototype", "stats")


def card_of(layout: str, face: str, name: str, build: Build) -> tuple[str, str] | None:
    """What goes above `pub static CARD` and its expression, for a face whose card is more
    than `face.card()`, or None for any other."""
    if layout == "meld":
        shaped = f"card_with_shape(\n    Card::{name},\n    PrintedShape::{name},\n"
        return "", f"{shaped}    &[{face}],\n)"
    if layout == "prototype":
        return prototype_card(face, name)
    return None


def prototype_card(face: str, name: str) -> tuple[str, str]:
    """The card of a prototype face. The face is a `const`, in which a list of abilities
    written inside a method's argument does not live long enough, so the list is a
    `static`."""
    above = ""
    head, opened, rest = face.partition(".abilities(&[\n")
    listed, closed, tail = rest.partition("\n])")
    if opened and closed:
        above = f"static ABILITIES: &[Ability] = &[\n{listed}\n];\n"
        face = f"{head}.abilities(ABILITIES){tail}"
    return (
        f"{above}const FACE: Face = {face};\n",
        f"card(Card::{name}, &[FACE, FACE.prototyped()])",
    )


def mutates(node: Node, build: Build) -> list[Ability]:
    """ "Whenever this creature mutates" (CR 702.140d)."""
    node.expect("valid_card", SELF, required=True)
    node.expect("trigger_zones", ["Battlefield"], required=True)
    for key in ("valid_target", "valid_source", "origin", "destination", "phase"):
        node.expect(key, None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("batched", False)
    return finish(node, build, "Ability::triggered(&Trigger::MUTATES)")


# --- Meld ------------------------------------------------------------------------------

OWNED: Json = {"type": "Owned", "controller": "You"}
SELF: Json = {"type": "SelfRef"}
OWNED_SELF: Json = {
    "type": "And",
    "filters": [
        SELF,
        {
            "type": "Typed",
            "type_filters": [],
            "controller": "You",
            "properties": [OWNED],
        },
    ],
}
# A trigger states each half of the pair as a count of permanents, and an activated ability
# as a test of the source and of what its controller controls.
SELF_HALVES: tuple[Json, ...] = (
    {"type": "ControlCount", "minimum": 1, "filter": OWNED_SELF},
    {"type": "SourceMatchesFilter", "filter": OWNED_SELF},
)
PARTNER_HALVES: tuple[Json, ...] = (
    {"type": "ControlCount", "minimum": 1},
    {"type": "ControllerControlsMatching"},
)


def partner(condition: object) -> tuple[str, Json] | None:
    """The name and card types of the other card, when `condition` says that its
    controller owns and controls a permanent of those types with that name."""
    if not isinstance(condition, dict):
        return None
    half = dict(cast(Json, condition))
    wanted = half.pop("filter", None)
    if half not in PARTNER_HALVES or not isinstance(wanted, dict):
        return None
    wanted = cast(Json, wanted)
    properties = items(wanted.get("properties", []))
    named = [p for p in properties if isinstance(p, dict) and "name" in p]
    if len(named) != 1 or len(properties) != 2 or OWNED not in properties:
        return None
    name = cast(Json, named[0])["name"]
    if (
        cast(Json, named[0]) != {"type": "Named", "name": name}
        or not isinstance(name, str)
        or wanted.get("type") != "Typed"
        or wanted.get("controller") != "You"
        or set(wanted) != {"type", "type_filters", "controller", "properties"}
    ):
        return None
    return name, {**wanted, "controller": None, "properties": []}


def meld_condition(condition: object) -> tuple[Json, str, Json] | None:
    """`condition` with its two halves of a meld pair joined, and the partner's name and
    filter."""
    if not isinstance(condition, dict):
        return None
    node = cast(Json, condition)
    if set(node) != {"type", "conditions"} or node["type"] != "And":
        return None
    parts = items(node["conditions"])
    own = [p for p in parts if p in SELF_HALVES]
    others = [p for p in parts if partner(p) is not None]
    if len(own) != 1 or len(others) != 1:
        return None
    name, wanted = cast("tuple[str, Json]", partner(others[0]))
    pair: Json = {"type": "MeldPair", "partner": wanted}
    rest = [p for p in parts if p not in (own[0], others[0])]
    joined: Json = pair
    if rest:
        joined = {"type": "And", "conditions": [*rest, pair]}
    return joined, name, wanted


def meld_effect(effect: Json, card: str, name: str, wanted: Json) -> Json:
    """`effect` with only the partner's filter, when it melds this card with the partner
    the condition names; otherwise unchanged, for the reader to reject."""
    filters = effect.get("partner_filter")
    if (
        set(effect)
        != {
            "type",
            "source",
            "partner",
            "result",
            "source_filter",
            "partner_filter",
            "entry",
        }
        or effect["source"] != card
        or effect["partner"] != name
        or effect["source_filter"] not in (SELF, OWNED_SELF)
        or effect["entry"] != {"type": "Normal"}
        or not (filters == {"type": "Any"} or partner_filter(filters) == (name, wanted))
    ):
        return effect
    return {"type": "Meld", "filter": wanted}


def partner_filter(value: object) -> tuple[str, Json] | None:
    return partner({"type": "ControllerControlsMatching", "filter": value})


def meld_chain(value: object, card: str, name: str, wanted: Json) -> object:
    """An ability and the links after it, with each meld effect and each repeat of the
    pair's condition joined."""
    if not isinstance(value, dict):
        return value
    link = dict(cast(Json, value))
    effect = link.get("effect")
    if isinstance(effect, dict) and cast(Json, effect).get("type") == "Meld":
        link["effect"] = meld_effect(cast(Json, effect), card, name, wanted)
    found = meld_condition(link.get("condition"))
    if found is not None and found[1:] == (name, wanted):
        link["condition"] = found[0]
    if link.get("sub_ability") is not None:
        link["sub_ability"] = meld_chain(link["sub_ability"], card, name, wanted)
    return link


def meld_shape(entry: Json, card: str) -> Json:
    """Phase's entry with each ability that melds `card` in the shape the readers take."""
    result = dict(entry)
    for field in ("abilities", "triggers"):
        listed: list[object] = []
        for raw in items(entry.get(field, [])):
            found = (
                meld_condition(cast(Json, raw).get("condition"))
                if isinstance(raw, dict)
                else None
            )
            if found is None:
                listed.append(raw)
                continue
            joined, name, wanted = found
            if field == "abilities":
                listed.append(meld_chain(raw, card, name, wanted))
            else:
                trigger = dict(cast(Json, raw))
                trigger["condition"] = joined
                trigger["execute"] = meld_chain(
                    trigger.get("execute"), card, name, wanted
                )
                listed.append(trigger)
        if field in entry:
            result[field] = listed
    return result


def meld_filter(node: Node, build: Build, field: str) -> str:
    wanted = Node(node.take(field), f"{node.path}.{field}")
    wanted.expect("type", "Typed", required=True)
    result = filter_of(wanted, build)
    wanted.finish()
    return result


def meld_pair(node: Node, build: Build) -> str:
    return f"own_and_control_meld_pair({meld_filter(node, build, 'partner')})"


def meld(node: Node, build: Build) -> str:
    return f"meld({meld_filter(node, build, 'filter')})"


KEYWORDS.register("Mutate", mutate)
KEYWORDS.register("Prototype", prototype)
FACE_FINISHERS.add(mutate_ability)
TRIGGERS.register("Mutates", mutates)
CONDITIONS.register("MeldPair", meld_pair)
EFFECTS.register("Meld", meld)
