"""Activation costs and restrictions."""

from __future__ import annotations

import re

from .amounts import condition
from .build import Build
from .cost_words import SUBTYPE, confirm, confirm_either, phrases
from .node import COLORS, TYPES, Node, Unsupported, fixed, items, node_kind, number, tag
from .registry import COSTS, RESTRICTIONS

NONE = "ManaCost::NONE"
CHOSEN_USE = "use vellum_card::cost::{Chosen, Measure};"


def mana_cost(value: object) -> str:
    node = Node(value, "mana cost")
    node.expect("type", "Cost")
    generic = number(node.take("generic", 0))
    shards = items(node.take("shards", []))
    node.finish()
    symbols = f"{{{generic}}}" if generic else ""
    for shard in shards:
        if not isinstance(shard, str) or shard not in COLORS:
            raise Unsupported(f"mana cost.shards: unsupported shard {shard!r}")
        symbols += f"{{{COLORS[shard]}}}"
    return f'mana("{symbols}")' if symbols else "ManaCost::NONE"


# Shards of a card's own printed mana cost that the engine's cost notation cannot hold.
# The card file's cost is generated from the card store, so a draft of such a card would
# fail to build whatever its abilities say.
UNHOLDABLE_SHARDS: frozenset[str] = frozenset({"Snow"})


def check_printed_cost(value: object) -> None:
    """Rejects a card whose printed mana cost has a symbol a cost cannot hold (snow)."""
    if not isinstance(value, dict):
        return
    for shard in items(value.get("shards", [])):
        if shard in UNHOLDABLE_SHARDS:
            raise Unsupported(
                f"mana cost.shards: a cost cannot hold {shard!r}",
                f"mana cost.shards:{shard}",
            )


def cost_parts(value: object, build: Build) -> tuple[str, list[str]]:
    node = Node(value, "cost")
    kind = node.take("type")
    if kind not in COSTS:
        raise Unsupported(
            f"cost.type: unsupported value {kind!r}", node_kind("cost", kind)
        )
    result = COSTS.reader(kind)(node, build)
    node.finish()
    return result


def cost(value: object, build: Build) -> str:
    mana, parts = cost_parts(value, build)
    if not parts:
        return f"Cost::mana({mana})"
    if mana != "ManaCost::NONE":
        return f"Cost::of({mana}, &[{', '.join(parts)}])"
    if parts == ["CostPart::TAP"]:
        return "Cost::TAP"
    if parts == ["CostPart::TAP", "CostPart::SACRIFICE"]:
        return "tap_and_sacrifice()"
    if any(part.startswith("CostPart::Loyalty(") for part in parts):
        # A loyalty ability's cost is its loyalty change alone (CR 606.1).
        found = re.fullmatch(r"CostPart::Loyalty\((-?\d+)\)", parts[0])
        if len(parts) != 1 or found is None:
            raise Unsupported("cost: a loyalty cost with other parts", "cost.Loyalty")
        return f"Cost::loyalty({found.group(1)})"
    if "CostPart::LoyaltyX" in parts:
        if len(parts) != 1:
            raise Unsupported("cost: a loyalty cost with other parts", "cost.Loyalty")
        return "Cost::loyalty_x()"
    return f"Cost::of_parts(&[{', '.join(parts)}])"


def restrictions(values: object, ability_expr: str, build: Build | None = None) -> str:
    """The ability expression limited by each activation or casting restriction. `build`
    is the ability's, which a `RequiresCondition` reads its condition with."""
    for value in items(values):
        node = Node(value, "restriction")
        kind = node.take("type")
        reader = RESTRICTIONS.reader(kind)
        if kind == "RequiresCondition" and build is not None:
            ability_expr = requires_condition(node, ability_expr, build)
        else:
            ability_expr = reader(node, ability_expr)
        node.finish()
    return ability_expr


def mana_part(node: Node, build: Build) -> tuple[str, list[str]]:
    # The bridge module is imported when a translation runs, as it imports this module.
    from .bridge.b13_costx import activation_mana

    return activation_mana(node.take("cost"), build), []


def tap(node: Node, build: Build) -> tuple[str, list[str]]:
    build.non_graveyard_cost = True
    return "ManaCost::NONE", ["CostPart::TAP"]


def sacrifice(node: Node, build: Build) -> tuple[str, list[str]]:
    if tag(node.fields.get("target")) == "SelfRef":
        self_ref(node, "target")
        if count_of(node) != 1:
            raise Unsupported("cost: sacrifice of itself twice", "cost.count")
        build.non_graveyard_cost = True
        return NONE, ["CostPart::SACRIFICE"]
    if tag(node.fields.get("target")) == "Or":
        return sacrifice_either(node, build)
    if tag(node.fields.get("target")) != "Typed":
        kind = tag(node.fields.get("target"))
        raise Unsupported(
            f"cost.target: unsupported {kind}", node_kind("cost.target", kind)
        )
    return sacrifice_typed(node, build)


def composite(node: Node, build: Build) -> tuple[str, list[str]]:
    mana = "ManaCost::NONE"
    parts: list[str] = []
    for entry in items(node.take("costs")):
        child_mana, child_parts = cost_parts(entry, build)
        if child_mana != "ManaCost::NONE":
            if mana != "ManaCost::NONE":
                raise Unsupported("cost: multiple mana components")
            mana = child_mana
        parts.extend(child_parts)
    return mana, parts


def count_of(node: Node, least: int = 1, most: int = 255) -> int:
    """The `count` of a cost, a number or a `Fixed` amount, within `least` and `most`."""
    value = node.take("count")
    try:
        return (
            fixed(value, least, most)
            if isinstance(value, dict)
            else number(value, least, most)
        )
    except Unsupported as error:
        raise Unsupported(str(error), node.field_kind("count")) from error


def amount_of(node: Node, field: str, least: int = 1, most: int = 255) -> int:
    """A cost's fixed number of life, energy or loyalty. A computed one is rejected."""
    value = node.take(field)
    try:
        return (
            fixed(value, least, most)
            if isinstance(value, dict)
            else number(value, least, most)
        )
    except Unsupported as error:
        raise Unsupported(str(error), node.field_kind(field)) from error


def self_ref(node: Node, field: str) -> None:
    """Takes a `SelfRef` `target` or `filter`: the object the cost is on."""
    node.expect(field, {"type": "SelfRef"}, required=True)


def chosen_filter(
    value: object,
    build: Build,
    verb: str,
    count: int,
    zone: str | None,
    what: str,
    tail: frozenset[str] = frozenset(),
    members: list[tuple[set[str], set[str], set[str]]] | None = None,
) -> tuple[str, bool, list[str]]:
    """The `Filter` of the objects a cost chooses, whether they are "another", and the
    words of the filter the Oracle text must say, with the wording confirmed.

    Only a type, a subtype, a token, "another" and "you control" are read, and the Oracle
    cost must say exactly those words (`cost_words`). `zone` is None for the battlefield.
    With `members`, the words are appended there for the caller to confirm as one "A or B".
    """
    slug = what.replace(" ", "_")
    node = Node(value, what)
    node.expect("type", "Typed", required=True)
    card = zone is not None
    nouns: set[str] = {"Card"} if card else set()
    subtypes: set[str] = set()
    filters: list[str] = []
    for entry in items(node.take("type_filters")):
        if isinstance(entry, str) and entry in TYPES:
            nouns.add(entry)
            filters.append(f"Filter::Types({TYPES[entry]})")
        elif entry == "Permanent" and not card:
            nouns.add("Permanent")
        elif entry == "Card" and card:
            pass
        elif (
            isinstance(entry, dict)
            and set(entry) == {"Subtype"}
            and isinstance(entry["Subtype"], str)
            and SUBTYPE.match(entry["Subtype"])
        ):
            subtypes.add(entry["Subtype"])
            filters.append(f"Filter::Subtype(Subtype::{entry['Subtype']})")
        else:
            raise Unsupported(
                f"{what}.type_filters: unsupported {entry!r}", f"{slug}.type_filters"
            )
    other = False
    for entry in items(node.take("properties", [])):
        kind = tag(entry)
        if kind == "Another":
            other = True
        elif kind == "Token" and not card:
            nouns.add("Token")
            filters.append("Filter::Token")
        elif (
            kind == "InZone"
            and card
            and isinstance(entry, dict)
            and (entry.get("zone") == zone)
        ):
            pass
        else:
            raise Unsupported(
                f"{what}.properties: unsupported {kind}", node_kind(slug, kind)
            )
    controller = node.take("controller")
    extra: set[str] = set(tail)
    if controller == "You":
        if not card:
            filters.append("Filter::Whose(&Players::You)")
            extra |= {"you", "control"}
    elif controller is not None:
        raise Unsupported(
            f"{what}.controller: unsupported {controller!r}", f"{slug}.controller"
        )
    node.finish()
    if not nouns and not subtypes:
        nouns.add("Permanent")
    if zone is not None:
        extra |= {"from", "your", zone.lower()}
    if members is not None:
        members.append((nouns, extra, subtypes))
    else:
        confirm(build, verb, count, nouns, extra, subtypes, other, what)
    if len(filters) > 1:
        return f"Filter::All(&[{', '.join(filters)}])", other, filters
    return (filters[0] if filters else "Filter::Any"), other, filters


def sacrifice_typed(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Sacrifice a creature", "Sacrifice two artifacts", "Sacrifice another creature"."""
    count = count_of(node)
    filter_code, other, _ = chosen_filter(
        node.take("target"), build, "Sacrifice", count, None, "cost target"
    )
    if other and count != 1:
        raise Unsupported("cost: sacrifice of several others", "Sacrifice.another")
    if other:
        part = f"CostPart::sacrifice_another({filter_code})"
    elif count == 1:
        part = f"CostPart::sacrifice({filter_code})"
    else:
        part = f"CostPart::sacrifice_n({filter_code}, {count})"
    return NONE, [part]


def sacrifice_either(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Sacrifice an artifact or creature": Phase's `Or` of `Typed` filters, read as one
    `Filter::AnyOf`. Every alternative must say "another" or none may."""
    count = count_of(node)
    union = Node(node.take("target"), "cost target")
    union.expect("type", "Or", required=True)
    alternatives = items(union.take("filters"))
    union.finish()
    if len(alternatives) < 2:
        raise Unsupported("cost: an Or of fewer than two", "cost_target.filters")
    members: list[tuple[set[str], set[str], set[str]]] = []
    codes: list[str] = []
    flags: list[bool] = []
    for alternative in alternatives:
        code, other, _ = chosen_filter(
            alternative, build, "Sacrifice", count, None, "cost target", members=members
        )
        codes.append(code)
        flags.append(other)
    if any(flags) and not all(flags):
        raise Unsupported("cost: another of only some", "Sacrifice.another")
    other = all(flags)
    confirm_either(build, "Sacrifice", count, members, other, "cost target")
    if other and count != 1:
        raise Unsupported("cost: sacrifice of several others", "Sacrifice.another")
    filter_code = f"Filter::AnyOf(&[{', '.join(codes)}])"
    if other:
        part = f"CostPart::sacrifice_another({filter_code})"
    elif count == 1:
        part = f"CostPart::sacrifice({filter_code})"
    else:
        part = f"CostPart::sacrifice_n({filter_code}, {count})"
    return NONE, [part]


def discard(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Discard this card", "Discard a card" and "Discard a land card". Phase can drop a
    discard cost's filter, so a null one needs the Oracle text to say "a card"."""
    if count_of(node) != 1:
        raise Unsupported("cost: discard of several cards", "Discard.count")
    node.expect("random", False)
    filtered = node.take("filter")
    if filtered is not None:
        from .bridge.b13_sacfilter import discard_filtered

        node.expect("self_ref", False)
        return NONE, [discard_filtered(filtered, build)]
    if node.take("self_ref") is True:
        build.non_graveyard_cost = True
        return NONE, ["CostPart::DISCARD"]
    found = phrases(build, "Discard")
    if not found or any(phrase.lower() != "a card" for phrase in found):
        raise Unsupported(
            'cost: the Oracle text does not say "Discard a card"', "Discard@wording"
        )
    return NONE, ["CostPart::discard(Filter::Any)"]


def exile(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Exile this card from your graveyard", "Exile two creature cards from your
    graveyard", "Exile a creature you control"."""
    count = count_of(node)
    zone = node.take("zone")
    filter_node = node.take("filter")
    if tag(filter_node) == "SelfRef":
        if count != 1 or zone not in (None, "Graveyard", "Hand"):
            raise Unsupported("cost: exile of itself", "Exile.zone")
        if zone == "Graveyard":
            build.in_graveyard = True
        else:
            build.non_graveyard_cost = True
        return NONE, ["CostPart::This(CostAction::Exile)"]
    if zone not in (None, "Graveyard", "Hand"):
        raise Unsupported(f"cost.zone: unsupported {zone!r}", f"Exile.zone:{zone}")
    filter_code, other, _ = chosen_filter(
        filter_node, build, "Exile", count, zone, "cost filter"
    )
    place = f"Zone::{zone}" if zone else "Zone::Battlefield"
    maker = "exile_other" if other else "exile"
    return NONE, [f"CostPart::{maker}({count}, {place}, {filter_code})"]


def return_to_hand(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Return a land you control to its owner's hand"."""
    count = count_of(node)
    if count != 1:
        raise Unsupported("cost: return of several", "ReturnToHand.count")
    filter_code, other, _ = chosen_filter(
        node.take("filter"),
        build,
        "Return",
        1,
        None,
        "cost filter",
        frozenset({"to", "its", "owner's", "hand"}),
    )
    if other:
        raise Unsupported("cost: return of another", "ReturnToHand.another")
    return NONE, [f"CostPart::return_to_hand({filter_code})"]


def tap_creatures(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Tap an untapped creature you control", "Tap two untapped Elves you control"."""
    count = count_of(node)
    filter_code, other, _ = chosen_filter(
        node.take("filter"),
        build,
        "Tap",
        count,
        None,
        "cost filter",
        frozenset({"untapped"}),
    )
    build.uses.add(CHOSEN_USE)
    return NONE, [
        "CostPart::Chosen(CostAction::Tap, Chosen { zone: Zone::Battlefield, "
        f"filter: {filter_code}, other: {str(other).lower()}, "
        f"measure: Measure::Count({count}) }})"
    ]


def pay_life(node: Node, build: Build) -> tuple[str, list[str]]:
    return NONE, [f"CostPart::Life({amount_of(node, 'amount')})"]


def energy(node: Node, build: Build) -> tuple[str, list[str]]:
    """ "Pay {E}{E}": energy counters. Phase's `PayEnergy` of 0 is "Pay X {E}"."""
    n = amount_of(node, "amount")
    return NONE, [f"CostPart::PayCounters(CounterKind::Energy, {n})"]


def loyalty(node: Node, build: Build) -> tuple[str, list[str]]:
    """A loyalty ability's cost. A -X cost, which Phase gives as no number, is rejected."""
    build.non_graveyard_cost = True
    return NONE, [f"CostPart::Loyalty({amount_of(node, 'amount', -127, 127)})"]


def requires_condition(node: Node, expression: str, build: Build) -> str:
    """ "Activate only if ...". Phase gives a null condition for 56 cards that print one,
    so a null one is rejected."""
    data = Node(node.take("data"), "restriction data")
    value = data.take("condition")
    data.finish()
    if value is None:
        raise Unsupported(
            "restriction: a null condition", "activation_restrictions:RequiresCondition"
        )
    if ".only_if(" in expression:
        raise Unsupported("restriction: two conditions", "restriction.condition")
    return f"{expression}.only_if(&{condition(value, build)})"


def requires_condition_alone(node: Node, expression: str) -> str:
    return requires_condition(node, expression, Build())


def once_each_turn(node: Node, expression: str) -> str:
    """ "Activate only once each turn" (CR 602.5b)."""
    if ".once_each_turn()" in expression:
        raise Unsupported("restriction: twice", "restriction.OnlyOnceEachTurn")
    return f"{expression}.once_each_turn()"


for _key, _reader in (
    ("Mana", mana_part),
    ("Tap", tap),
    ("Sacrifice", sacrifice),
    ("Composite", composite),
    ("Discard", discard),
    ("Exile", exile),
    ("ReturnToHand", return_to_hand),
    ("TapCreatures", tap_creatures),
    ("PayLife", pay_life),
    ("Life", pay_life),
    ("Energy", energy),
    ("PayEnergy", energy),
    ("Loyalty", loyalty),
):
    COSTS.register(_key, _reader)
RESTRICTIONS.register("RequiresCondition", requires_condition_alone)
RESTRICTIONS.register("OnlyOnceEachTurn", once_each_turn)
