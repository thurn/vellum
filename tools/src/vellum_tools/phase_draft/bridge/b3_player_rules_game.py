"""Player restrictions, maximum hand size and shroud on players and permanents."""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Node, Unsupported, items, node_kind, number, tag
from ..registry import STATIC_MODES
from ..targets import typed_filters


def affected(node: Node) -> object:
    node.expect("modifications", [])
    node.expect("affected_zone", None)
    node.expect("effect_zone", None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)
    return node.take("affected")


def player(value: object) -> str:
    # Phase represents players as a controller with no permanent filters.
    for who, rust in (("You", "You"), ("Opponent", "EachOpponent")):
        if value in (
            {"type": who},
            {"type": "Typed", "type_filters": [], "controller": who, "properties": []},
        ):
            return f"Players::{rust}"
    raise Unsupported(f"expected a player, got {value!r}", f"affected:{tag(value)}")


def rule(who: str, what: str) -> Ability:
    return Ability(
        f"Ability::rule_change(&RuleChange {{ players: {who}, "
        f"what: Governed::{what}, when: When::AsUsual }})"
    )


def game_lock(node: Node, build: Build, bit: str) -> Ability:
    who = player(affected(node))
    result = rule(who, f"Player(PlayerRules::{bit})")
    # Phase splits the second half of the sentence into a lowercase clause.
    if who == "Players::EachOpponent" and build.description in (
        "your opponents can't win the game.",
        "your opponents can't lose the game.",
    ):
        return Ability(result.builder + ".in_paragraph_before()")
    return result


def hand_size(node: Node, _build: Build) -> Ability:
    mode = Node(node.take("mode"), "mode")
    size = Node(mode.take("MaximumHandSize"), "MaximumHandSize")
    mode.finish()
    value = size.take("modification")
    size.finish()
    change = Node(value, "modification")
    if "AdjustedBy" in change.fields:
        expression = f"Plus({number(change.take('AdjustedBy'), -128, 127)})"
    elif "SetTo" in change.fields:
        expression = f"Set({number(change.take('SetTo'))})"
    else:
        raise Unsupported(
            f"unsupported hand size {value!r}", node_kind("modification", value)
        )
    change.finish()
    return rule(player(affected(node)), f"MaximumHandSize(HandSize::{expression})")


def permanent_filter(value: object, build: Build) -> str:
    node = Node(value, "affected")
    node.expect("type", "Typed", required=True)
    types = items(node.fields.get("type_filters"))
    if not types:
        raise Unsupported("shroud needs a permanent type", "affected.type_filters")
    extra: list[str] = []
    remaining: list[object] = []
    for item in types:
        if isinstance(item, dict) and "Subtype" in item:
            subtype = Node(item, "type_filter")
            name = subtype.take("Subtype")
            subtype.finish()
            if not isinstance(name, str) or not name.isalpha() or not name.istitle():
                raise Unsupported("unsupported subtype", "type_filter.Subtype")
            extra.append(f"Filter::Subtype(Subtype::{name})")
        elif item == {"Non": "Creature"}:
            extra.append("Filter::Not(&Filter::Types(Types::CREATURE))")
        else:
            remaining.append(item)
    node.fields["type_filters"] = remaining
    kind, filters = typed_filters(node, build)
    node.finish()
    if kind != "Permanent":
        raise Unsupported("shroud needs permanents", f"affected:{kind}")
    filters.extend(extra)
    if len(filters) == 1:
        return filters[0]
    return f"Filter::All(&[{', '.join(filters)}])" if filters else "Filter::Any"


def shroud(node: Node, build: Build) -> Ability:
    value = affected(node)
    if tag(value) == "Or":
        either = Node(value, "affected")
        either.expect("type", "Or")
        filters = [permanent_filter(v, build) for v in items(either.take("filters"))]
        either.finish()
        if not filters:
            raise Unsupported("empty shroud filter", "affected.filters")
        objects = f"permanents(Filter::AnyOf(&[{', '.join(filters)}]))"
    elif tag(value) == "Typed" and Node(value, "affected").fields.get("type_filters"):
        typed = Node(value, "affected")
        props = items(typed.take("properties", [])).copy()
        if props == [{"type": "EnchantedBy"}]:
            typed.expect("type", "Typed")
            typed.expect("controller", None)
            typed.expect("type_filters", ["Artifact"], required=True)
            typed.finish()
            objects = "Objects::AttachedTo"
        else:
            other = {"type": "Another"} in props
            if other:
                props.remove({"type": "Another"})
            typed.fields["properties"] = props
            objects = f"permanents({permanent_filter(typed.fields, build)})"
            if other:
                objects = f"Objects::Other(&{objects})"
    else:
        who = player(value)
        if who != "Players::You":
            raise Unsupported(f"shroud on player {who}", f"affected:{tag(value)}")
        return rule(who, "Player(PlayerRules::SHROUD)")
    return Ability(
        "Ability::static_ability(&LayerSpec { "
        f"affected: {objects}, condition: None, "
        "modifications: &[Modification::AddKeywords(Keywords::SHROUD)] })"
    )


STATIC_MODES.register("CantLoseTheGame", lambda n, b: game_lock(n, b, "CANT_LOSE_GAME"))
STATIC_MODES.register("CantWinTheGame", lambda n, b: game_lock(n, b, "CANT_WIN_GAME"))
STATIC_MODES.register("Shroud", shroud)
STATIC_MODES.register("MaximumHandSize", hand_size)
