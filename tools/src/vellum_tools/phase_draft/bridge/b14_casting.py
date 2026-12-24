"""Costs to cast, costs to activate, and who a static ability is about.

- Phase repeats a squad, conspire or bargain cost as an optional `additional_cost`, which
  the keyword's reader has already read, so the copy is checked against it and dropped.
- A `ReduceAbilityCost` is `Governed::AbilityCosts`: "Activated abilities of [permanents]
  cost {N} less to activate." or "Equip abilities you activate [that target this creature]
  cost {N} less to activate." A dynamic amount, an increase, a zone and any other keyword
  have no reader (`ReduceAbilityCost.<field>`).
- A spell cost change with "As long as this [permanent] is tapped," or "During turns other
  than yours," keeps the rest of `b13_reduce` and takes the condition. "From your
  graveyard" is `Filter::InZone`. "{2} less for each" multiplies the count, and "{G} less
  for each" is `SpellCost::LessManaForEach`.
- A static ability on a `Typed` filter with `InZone` `Battlefield` is about permanents, as
  one without it is, and an `And` of a type with an `Or` of subtypes is one filter.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Ability, Build
from ..node import Json, Node, Unsupported, items, node_kind, number
from ..registry import (
    CARD_FIELDS,
    CONDITIONED_STATIC_MODES,
    STATIC_MODES,
    AbilityReader,
    CardFieldReader,
)
from ..statics import permanent_filter, subtype_filter
from ..statics_rules import quiet
from ..targets import filter_of
from . import b7_statics, b13_reduce

BATTLEFIELD_ZONE: Json = {"type": "InZone", "zone": "Battlefield"}


# --- Optional costs that a keyword has read -------------------------------------------


def optional_data(value: object) -> Node:
    node = Node(value, "card.additional_cost")
    node.expect("type", "Optional", required=True)
    data = Node(node.take("data"), "card.additional_cost.data")
    node.finish()
    return data


def refuse_cost(kind: str) -> Unsupported:
    return Unsupported(
        "additional_cost: an optional cost no keyword pays",
        f"card.additional_cost.data:{kind}",
    )


def squad_copy(value: object, build: Build) -> list[tuple[str, Ability]]:
    """Phase's copy of squad's cost, which has no `type` and repeats."""
    data = optional_data(value)
    cost = Node(data.take("cost"), "card.additional_cost.data.cost")
    cost.expect("type", "Mana", required=True)
    paid = cost.take("cost")
    cost.finish()
    data.expect("repeatable", True, required=True)
    data.finish()
    # Imported here: `costs` imports readers from this package.
    from ..costs import mana_cost

    if f"CastingOption::squad({mana_cost(paid)})" not in build.casting:
        raise refuse_cost("Repeatable")
    return []


CONSPIRE_TAP: Json = {
    "type": "TapCreatures",
    "count": 2,
    "filter": {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": "You",
        "properties": [
            {
                "type": "SharesQuality",
                "quality": "Color",
                "reference": {"type": "SelfRef"},
            }
        ],
    },
}


def conspire_copy(value: object, build: Build) -> list[tuple[str, Ability]]:
    """Phase's copy of conspire's tap."""
    node = Node(value, "card.additional_cost")
    node.expect("type", "Optional", required=True)
    node.expect("data", CONSPIRE_TAP, required=True)
    node.finish()
    if "CastingOption::Conspire" not in build.casting:
        raise refuse_cost("TapCreatures")
    return []


def typed(types: list[object], properties: list[object] | None = None) -> Json:
    return {
        "type": "Typed",
        "type_filters": types,
        "controller": None,
        "properties": properties or [],
    }


BARGAINED: Json = {
    "type": "Sacrifice",
    "target": {
        "type": "Or",
        "filters": [
            typed(["Artifact"]),
            typed(["Enchantment"]),
            typed(["Permanent"], [{"type": "Token"}]),
        ],
    },
    "count": 1,
}
previous_sacrifice: CardFieldReader = CARD_FIELDS.reader(
    "additional_cost:Optional:Sacrifice"
)


def sacrifice_copy(value: object, build: Build) -> list[tuple[str, Ability]]:
    """Phase's copy of bargain's sacrifice; any other is casualty's."""
    node = Node(value, "card.additional_cost")
    if node.fields.get("data") != BARGAINED:
        return previous_sacrifice(value, build)
    if "CastingOption::Bargain" not in build.casting:
        raise refuse_cost("Sacrifice")
    return []


CARD_FIELDS.register("additional_cost:Optional:None", squad_copy)
CARD_FIELDS.register("additional_cost:Optional:TapCreatures", conspire_copy)
CARD_FIELDS.readers["additional_cost:Optional:Sacrifice"] = sacrifice_copy


# --- What activating abilities costs --------------------------------------------------

ABILITIES: re.Pattern[str] = re.compile(
    r"Activated abilities of (?P<who>[^.]+?) cost \{(?P<less>[1-9])\} less to activate\."
    r"(?P<floor> This effect can't reduce the mana in that cost to less than one mana\.)?"
)
EQUIP: re.Pattern[str] = re.compile(
    r"Equip abilities you activate(?P<this> that target this creature)? "
    r"cost \{(?P<less>[1-9])\} less to activate\."
)


def refuse_ability_cost(field: str) -> Unsupported:
    return Unsupported(
        f"ReduceAbilityCost: unsupported {field}", f"ReduceAbilityCost.{field}"
    )


def ability_cost(players: str, fields: str) -> Ability:
    return Ability(
        f"Ability::rule_change(&RuleChange::ability_costs({players}, "
        f"AbilityCost {{ {fields} }}))"
    )


def sources_of(value: object, who: str, build: Build) -> str:
    """The `Filter` of the permanents an `affected` names, whose controller the words
    `who` agree with."""
    node = Node(value, "ReduceAbilityCost.affected")
    node.expect("type", "Typed", required=True)
    controller = node.fields.get("controller")
    if controller not in (None, "You") or (controller == "You") != who.endswith(
        " you control"
    ):
        raise refuse_ability_cost("affected.controller")
    if any(
        isinstance(p, dict) and cast(Json, p).get("type") == "InZone"
        for p in items(node.fields.get("properties", []))
    ):
        raise refuse_ability_cost("affected.zone")
    return filter_of(Node(value, "ReduceAbilityCost.affected"), build)


previous_ability_cost: AbilityReader = STATIC_MODES.reader("ReduceAbilityCost")


def reduce_ability_cost(node: Node, build: Build) -> Ability:
    given = node.fields.get("mode")
    stated = (
        cast(Json, given).get("ReduceAbilityCost") if isinstance(given, dict) else None
    )
    if not isinstance(stated, dict) or "mode" not in stated:
        # A node that names no direction is `b7_statics`'s.
        return previous_ability_cost(node, build)
    mode = Node(node.take("mode"), "static.mode")
    fields = Node(mode.take("ReduceAbilityCost"), "ReduceAbilityCost")
    mode.finish()
    if fields.take("mode") != "Reduce":
        raise refuse_ability_cost("mode")
    keyword = fields.take("keyword")
    less = number(fields.take("amount"), 1, 9)
    floor = fields.take("minimum_mana")
    if fields.take("exemption") != "None":
        raise refuse_ability_cost("exemption")
    activator = fields.take("activator")
    targets = fields.take("targets")
    fields.finish()
    affected = node.take("affected")
    node.expect("modifications", [])
    quiet(node, "ReduceAbilityCost")
    text = b7_statics.text_of(build.description)
    if keyword == "activated":
        found = ABILITIES.fullmatch(text)
        if found is None or int(found["less"]) != less:
            raise refuse_ability_cost("wording")
        if activator is not None or targets is not None:
            raise refuse_ability_cost("activator")
        if floor != (1 if found["floor"] else None):
            raise refuse_ability_cost("minimum_mana")
        sources = sources_of(affected, found["who"], build)
        return ability_cost(
            "Players::EachPlayer",
            f"sources: AbilitySources::Matching({sources}), mana_abilities: true, "
            f"less: {less}, min_mana: {int(bool(found['floor']))}, more: 0, "
            "only: CostedAbilities::Any, targeting: None",
        )
    if keyword == "equip":
        found = EQUIP.fullmatch(text)
        if found is None or int(found["less"]) != less:
            raise refuse_ability_cost("wording")
        if (
            affected is not None
            or floor is not None
            or activator != {"type": "Controller"}
            or targets != ({"type": "SelfRef"} if found["this"] else None)
        ):
            raise refuse_ability_cost("activator")
        targeting = "Some(&Filter::OneOf(&Objects::This))" if found["this"] else "None"
        return ability_cost(
            "Players::You",
            "sources: AbilitySources::Any, mana_abilities: false, "
            f"less: {less}, min_mana: 0, more: 0, only: CostedAbilities::Equip, "
            f"targeting: {targeting}",
        )
    raise Unsupported(
        f"ReduceAbilityCost: unsupported keyword {keyword!r}",
        node_kind("ReduceAbilityCost.keyword", keyword),
    )


STATIC_MODES.readers["ReduceAbilityCost"] = reduce_ability_cost


# --- What casting spells costs --------------------------------------------------------

LEAD: re.Pattern[str] = re.compile(
    r"^(?P<lead>(?P<tapped>As long as (?:~|this \w+) is tapped)"
    r"|During turns other than yours), "
)
FROM_GRAVEYARD = " from your graveyard"
GRAVEYARD_SPELLS: Json = typed(["Card"], [{"type": "InZone", "zone": "Graveyard"}])
OWN_EACH: re.Pattern[str] = re.compile(
    r"This spell costs (?P<mana>\{(?:[2-9]|[WUBRG])\}) less to cast for each "
)


def with_lead(previous: AbilityReader, node: Node, build: Build) -> Ability:
    """The cost change after "As long as this is tapped," or "During turns other than
    yours,", under that condition."""
    text = build.description
    found = LEAD.match(text)
    assert found is not None
    condition = node.fields.get("condition")
    if found["tapped"]:
        expected: object = {"type": "SourceIsTapped"}
        test = "Condition::Is(Objects::This, Filter::Tapped)"
    else:
        expected = {"type": "Not", "condition": {"type": "DuringYourTurn"}}
        test = "Condition::Not(&Condition::TurnOf(Players::You))"
    if condition != expected:
        raise Unsupported("ReduceCost: the condition differs", "ReduceCost.wording")
    node.fields["condition"] = None
    rest = text[found.end() :]
    build.description = rest[:1].upper() + rest[1:]
    drafted = previous(node, build)
    build.description = text
    return Ability(f"{drafted.builder}.only_if(&{test})")


def from_graveyard(previous: AbilityReader, node: Node, build: Build) -> Ability:
    mode = cast(Json, node.fields["mode"])
    fields = dict(cast(Json, mode["ReduceCost"]))
    if fields.get("spell_filter") != GRAVEYARD_SPELLS:
        raise Unsupported("ReduceCost: another zone", "ReduceCost.wording")
    fields["spell_filter"] = None
    node.fields["mode"] = {"ReduceCost": fields}
    text = build.description
    build.description = text.replace(FROM_GRAVEYARD, "", 1)
    drafted = previous(node, build)
    build.description = text
    old = "Players::You, Filter::Any, "
    if drafted.builder.count(old) != 1:
        raise Unsupported("ReduceCost: another caster", "ReduceCost.affected")
    return Ability(
        drafted.builder.replace(old, "Players::You, Filter::InZone(Zone::Graveyard), ")
    )


def for_each(previous: AbilityReader, node: Node, build: Build) -> Ability:
    """ "This spell costs {2} (or {G}) less to cast for each ...": the reader of "{1} less
    for each" reads the count, and the amount of each is put in."""
    text = build.description
    found = OWN_EACH.match(text)
    assert found is not None
    printed = found["mana"]
    mode = cast(Json, node.fields["mode"])
    fields = dict(cast(Json, mode["ReduceCost"]))
    amount = Node(fields.get("amount"), "ReduceCost.amount")
    amount.expect("type", "Cost", required=True)
    shards = items(amount.take("shards", []))
    generic = number(amount.take("generic", 0), 0, 20)
    amount.finish()
    colors = {"W": "White", "U": "Blue", "B": "Black", "R": "Red", "G": "Green"}
    symbol = printed[1:-1]
    expected = ([colors[symbol]], 0) if symbol in colors else ([], int(symbol))
    if (shards, generic) != expected:
        raise Unsupported(
            "ReduceCost: the amount differs", "ReduceCost.amount.per@wording"
        )
    fields["amount"] = {"type": "Cost", "shards": [], "generic": 1}
    node.fields["mode"] = {"ReduceCost": fields}
    build.description = text.replace(printed, "{1}", 1)
    drafted = previous(node, build)
    build.description = text
    head = "SpellCost::LessBy(&"
    before, matched, after = drafted.builder.partition(head)
    end = after.rfind("))).on_the_stack()")
    if not matched or end < 0:
        raise Unsupported("ReduceCost: no count", "ReduceCost.amount.per")
    count, tail = after[:end], after[end + 1 :]
    if symbol in colors:
        change = f'SpellCost::LessManaForEach(&(mana("{printed}"), {count}))'
    else:
        change = f"SpellCost::LessBy(&Amount::Times({symbol}, &{count}))"
    return Ability(f"{before}{change}{tail}")


previous_reduce: AbilityReader = CONDITIONED_STATIC_MODES.reader("ReduceCost")


def reduce_cost(node: Node, build: Build) -> Ability:
    if LEAD.match(build.description):
        return with_lead(previous_reduce, node, build)
    if OWN_EACH.match(build.description):
        return for_each(previous_reduce, node, build)
    if f"cast{FROM_GRAVEYARD} cost " in build.description:
        return from_graveyard(previous_reduce, node, build)
    return previous_reduce(node, build)


CONDITIONED_STATIC_MODES.readers["ReduceCost"] = reduce_cost


# --- Who a static ability is about ----------------------------------------------------


def on_battlefield(value: object) -> object:
    """A `Typed` `affected` without `InZone` `Battlefield`, which every permanent is in."""
    if not isinstance(value, dict) or value.get("type") != "Typed":
        return value
    typed_node = cast(Json, value)
    properties = typed_node.get("properties")
    if not isinstance(properties, list) or BATTLEFIELD_ZONE not in properties:
        return typed_node
    return {
        **typed_node,
        "properties": [p for p in items(properties) if p != BATTLEFIELD_ZONE],
    }


def conjuncts(value: object) -> list[object]:
    if isinstance(value, dict) and value.get("type") == "And":
        node = Node(value, "static_affected:And")
        node.take("type")
        parts = items(node.take("filters"))
        node.finish()
        return [leaf for part in parts for leaf in conjuncts(part)]
    return [value]


def subtype_of(value: object) -> str:
    """The subtype filter of one branch, "a Zombie": a creature with that subtype."""
    node = Node(value, "static_affected:And.Or")
    node.expect("type", "Typed", required=True)
    types = items(node.take("type_filters"))
    node.expect("controller", None)
    node.expect("properties", [])
    node.finish()
    if len(types) != 2 or types[0] != "Creature":
        raise Unsupported(
            "static affected: not a creature of a subtype", "static_affected:And.Or"
        )
    return subtype_filter(types[1], "static_affected:And")


def unsupported_and() -> Unsupported:
    return Unsupported(
        "static affected: unsupported 'And'", node_kind("static_affected", "And")
    )


def lords(value: object, build: Build) -> str:
    """The `Objects` of "[each other] creature [you control] that's a [A] or [B]"."""
    parts = conjuncts(value)
    another = typed([], [{"type": "Another"}])
    other = another in parts
    parts = [part for part in parts if part != another]
    if len(parts) != 2:
        raise unsupported_and()
    typed_part, or_part = parts
    if (
        not isinstance(typed_part, dict)
        or not isinstance(or_part, dict)
        or cast(Json, typed_part).get("type") != "Typed"
        or cast(Json, or_part).get("type") != "Or"
        or cast(Json, typed_part).get("type_filters") != ["Creature"]
        or cast(Json, typed_part).get("properties") != []
    ):
        raise unsupported_and()
    head = permanent_filter(
        Node(dict(cast(Json, typed_part)), "static_affected:And"),
        build,
        "static_affected",
    )
    either = Node(or_part, "static_affected:And.Or")
    either.take("type")
    branches = [subtype_of(branch) for branch in items(either.take("filters"))]
    either.finish()
    objects = (
        f"permanents(Filter::All(&[{head}, Filter::AnyOf(&[{', '.join(branches)}])]))"
    )
    return f"Objects::Other(&{objects})" if other else objects
