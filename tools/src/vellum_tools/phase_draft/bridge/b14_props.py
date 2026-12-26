"""The small filter properties: negation, attachments, combat status, keywords, color
pairs, ownership, spell targets and "with the same name as".

- `Not` negates another property. "Other than enchanted creature" is not the Aura's host.
- `EnchantedBy` and `EquippedBy` are `Filter::Enchanted` and `Filter::Equipped` only where
  the text speaks of any enchanted or equipped permanent. The singular "enchanted creature"
  is the source's host (`targets.generic_attachment`), which is an `Objects`, not a filter.
- `AnyOf` of two colors is one `Filter::Colors` of both.
- `SameNameAsParentTarget` is `Filter::SameNameAs` of the ability's one target. A removal of
  the target "and all other ... with the same name" is one effect, so that all of them leave
  at once (`same_name_removal`).
- `PutAtLibraryPosition` of cards in your hand is `put_back`.

A shape with no vocabulary stays refused: "dealt damage this turn" and the shared color or
creature type of another object. `BlockingSource` and `CombatRelation` are read by
`b15_combat_relation`, and `ZoneChangedThisTurn` by `b15_zone_tallies`.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build
from ..node import COLORS, Json, Node, Unsupported, fixed, items, node_kind
from ..registry import EFFECTS, FOLDS, PROPERTIES, Reader
from ..targets import any_of, filter_of, generic_attachment

# Imported so that the readers this module wraps are registered first.
from . import b2_targets_filter, b6_decayed_enlist, b7_filters_mana  # noqa: F401
from .b13_controllers import CONTROLLERS

HOST = "Filter::OneOf(&Objects::AttachedTo)"
ATTACHMENT_FILTERS: dict[str, tuple[str, str]] = {
    "EnchantedBy": ("enchanted", "Filter::Enchanted { ours: false }"),
    "EquippedBy": ("equipped", "Filter::Equipped"),
}
BLOCK_STATUS: dict[object, str] = {
    "Blocked": "Filter::Blocked",
    "Unblocked": "Filter::Unblocked",
}
KEYWORD_KINDS: dict[object, str] = {
    "Flashback": "Filter::HasFlashback",
    "Kicker": "Filter::HasKicker",
    "Warp": "Filter::HasWarp",
}
OTHER_THAN_HOST: re.Pattern[str] = re.compile(
    r"\bother than (?:enchanted|equipped) (?:creature|permanent)\b", re.I
)


def attachment(kind: str) -> Reader:
    def read(node: Node, build: Build) -> str:
        word, expression = ATTACHMENT_FILTERS[kind]
        if not generic_attachment(word, build.description):
            raise Unsupported(
                f"target property: {kind} of the source's host",
                f"target_property:{kind}@host",
            )
        return expression

    return read


def negated(node: Node, build: Build) -> str:
    inner = Node(node.take("prop"), "target property")
    key = inner.take("type")
    if key == "EnchantedBy" and OTHER_THAN_HOST.search(build.description):
        inner.finish()
        return f"Filter::Not(&{HOST})"
    if key not in PROPERTIES:
        raise Unsupported(
            f"target property.prop: unsupported value {key!r}",
            node_kind("target_property:Not", key),
        )
    expression = PROPERTIES.reader(key)(inner, build)
    inner.finish()
    if not expression or expression.startswith("Filter::Not("):
        raise Unsupported("target property: Not of no filter", "target_property:Not")
    return f"Filter::Not(&{expression})"


def block_status(node: Node, build: Build) -> str:
    status = node.take("status")
    if status not in BLOCK_STATUS:
        raise Unsupported(
            f"target property.status: unsupported value {status!r}",
            "target_property:BlockStatus",
        )
    return BLOCK_STATUS[status]


def toughness_over_power(node: Node, build: Build) -> str:
    return (
        "Filter::Stat { stat: Stat::Toughness, cmp: Comparison::MoreThan, "
        "value: StatValue::OwnPower }"
    )


def keyword_kind(node: Node, build: Build) -> str:
    value = node.take("value")
    if value in KEYWORD_KINDS:
        return KEYWORD_KINDS[value]
    flag = b6_decayed_enlist.keyword_flag(value, "HasKeywordKind")
    return f"Filter::Keywords({flag})"


def color_pair(fallback: Reader) -> Reader:
    """`AnyOf` of `HasColor` properties: "red or green". Anything else is `fallback`'s."""

    def read(node: Node, build: Build) -> str:
        props = items(node.fields.get("props"))
        if not all(isinstance(p, dict) and p.get("type") == "HasColor" for p in props):
            return fallback(node, build)
        node.take("props")
        chosen: list[str] = []
        for prop in props:
            inner = Node(prop, "target property")
            inner.take("type")
            color = inner.take("color")
            inner.finish()
            if not isinstance(color, str) or color not in COLORS or color in chosen:
                raise Unsupported(f"AnyOf.props: {color!r}", "properties:AnyOf.props")
            chosen.append(color)
        if len(chosen) != 2 or "Colorless" in chosen:
            raise Unsupported("AnyOf.props: not two colors", "properties:AnyOf.props")
        first, second = (f"Colors::{color.upper()}" for color in chosen)
        return f"Filter::Colors({first}.union({second}))"

    return read


def owner(fallback: Reader) -> Reader:
    """`Owned` by a player that a controller reader names: "cards that player owns"."""

    def read(node: Node, build: Build) -> str:
        who = node.fields.get("controller")
        if who in ("You", "Opponent") or who not in CONTROLLERS:
            return fallback(node, build)
        node.take("controller")
        found = CONTROLLERS.reader(who)(build, False)
        prefix = "Filter::Whose("
        if not found.startswith(prefix):
            raise Unsupported(
                f"target property.controller: {who}", "target_property:Owned"
            )
        return "Filter::Owned(" + found.removeprefix(prefix)

    return read


def target_players(value: object) -> str | None:
    players = {"Controller": "Players::You", "Opponent": "Players::EachOpponent"}
    if isinstance(value, dict) and set(value) == {"type"}:
        return players.get(str(value["type"]))
    return None


def permanent_member(value: object, build: Build) -> list[str]:
    """The filters of one permanent that a spell may target."""
    types = items(value.get("type_filters")) if isinstance(value, dict) else []
    if (
        not isinstance(value, dict)
        or value.get("type") != "Typed"
        or not types
        or any(t in ("Instant", "Sorcery", "Card") for t in types)
    ):
        raise Unsupported(
            "target property.filter: not a permanent", "properties:Targets"
        )
    return [filter_of(Node(dict(value), "target property filter"), build)]


def targets_players(fallback: Reader) -> Reader:
    """`Targets` whose inner filter names players, alone or beside permanents: "a spell
    that targets you or a permanent you control"."""

    def read(node: Node, build: Build) -> str:
        inner = node.fields.get("filter")
        alone = target_players(inner)
        if alone is not None:
            node.take("filter")
            what = f"Recipients::Players({alone})"
        elif isinstance(inner, dict) and inner.get("type") == "Or":
            members = items(cast(Json, inner).get("filters"))
            players = [p for p in map(target_players, members) if p is not None]
            rest = [m for m in members if target_players(m) is None]
            if len(players) > 1 or not rest or set(inner) != {"type", "filters"}:
                raise Unsupported("target property.filter: Or", "properties:Targets")
            node.take("filter")
            options = [permanent_member(m, build) for m in rest]
            joined = options[0][0] if len(options) == 1 else any_of(options)
            objects = f"Objects::All {{ zone: Zone::Battlefield, filter: {joined} }}"
            what = (
                f"Recipients::Both({players[0]}, {objects})"
                if players
                else f"Recipients::Permanents({objects})"
            )
        else:
            return fallback(node, build)
        return f"Filter::Targets {{ what: &{what}, only: false }}"

    return read


def same_name(node: Node, build: Build) -> str:
    if (
        len(build.targets) != 1
        or build.targets[0].startswith(("TargetSpec::player", "TargetSpec::opponent"))
        or "same name as" not in build.description
    ):
        raise Unsupported(
            "target property: SameNameAsParentTarget without one target",
            "target_property:SameNameAsParentTarget",
        )
    return "Filter::SameNameAs(&target())"


# Each removal of one target with the removal of the others that follows it.
REMOVALS: dict[object, str] = {
    "Destroy": "DestroyAll",
    "Bounce": "BounceAll",
    "ChangeZone": "ChangeZoneAll",
}
SAME_NAME: dict[str, str] = {"type": "SameNameAsParentTarget"}
# What Phase writes for "other": not the target.
DISTINCT: tuple[dict[str, object], ...] = (
    {"type": "DistinctFrom", "reference": {"type": "ParentTarget"}},
    {"type": "Another"},
)
# The fields of the second removal that say nothing about which objects leave or how.
PLAIN_LINK: dict[str, object] = {
    "cost": None,
    "sub_ability": None,
    "duration": None,
    "condition": None,
    "optional_targeting": False,
    "optional": False,
    "forward_result": False,
}


def same_name_removal(chain: list[Node], build: Build) -> str | None:
    """ "Destroy target enchantment and all other enchantments with the same name as that
    enchantment": one effect over the target and the others, as Maelstrom Pulse."""
    if len(chain) != 2:
        return None
    head = chain[0].fields.get("effect")
    link = chain[1].fields.get("effect")
    if not isinstance(head, dict) or not isinstance(link, dict):
        return None
    head, link = cast(Json, head), cast(Json, link)
    others = link.get("target")
    if not isinstance(others, dict) or SAME_NAME not in items(
        others.get("properties", [])
    ):
        return None
    kind = head.get("type")
    if (
        REMOVALS.get(kind) != link.get("type")
        or "all other" not in build.description
        or "same name as that" not in build.description
        or chain[0].fields.get("duration") is not None
        or any(
            chain[1].fields.get(key, plain) != plain
            for key, plain in PLAIN_LINK.items()
        )
        or (kind == "ChangeZone" and head.get("destination") != "Exile")
        or head.get("destination") != link.get("destination")
        or head.get("cant_regenerate", False)
        or link.get("cant_regenerate", False)
    ):
        raise Unsupported(
            "SameNameAsParentTarget: an unsupported removal",
            "target_property:SameNameAsParentTarget",
        )
    effect = EFFECTS.reader(kind)
    first = Node({k: v for k, v in head.items() if k != "type"}, "effect")
    removal = effect(first, build)
    first.finish()
    if removal.count("target()") != 1 or len(build.targets) != 1:
        raise Unsupported(
            "SameNameAsParentTarget: no one target",
            "target_property:SameNameAsParentTarget",
        )
    typed = dict(cast(Json, others))
    typed["properties"] = [
        p
        for p in items(typed.get("properties"))
        if p != SAME_NAME and p not in DISTINCT
    ]
    if typed.pop("type", None) != "Typed" or not typed.get("type_filters"):
        raise Unsupported(
            "SameNameAsParentTarget: others of no type",
            "target_property:SameNameAsParentTarget",
        )
    node = Node(typed, "target")
    matching = filter_of(node, build)
    node.finish()
    named = "Filter::SameNameAs(&target())"
    both = (
        named if matching == "Filter::Any" else f"Filter::All(&[{matching}, {named}])"
    )
    return removal.replace(
        "target()",
        f"Objects::And(&target(), &Objects::Other(&permanents({both})))",
    )


HAND: dict[str, str] = {"type": "InZone", "zone": "Hand"}


def put_from_hand(fallback: Reader) -> Reader:
    """ "Put two cards from your hand on top of your library in any order"."""

    def read(node: Node, build: Build) -> str:
        chosen = node.fields.get("target")
        if chosen != {
            "type": "Typed",
            "type_filters": ["Card"],
            "controller": "You",
            "properties": [HAND],
        }:
            return fallback(node, build)
        node.take("target")
        # `shapes` drops a count of one.
        raw = node.take("count")
        count = 1 if raw is None else fixed(raw, 1)
        node.expect("position", {"type": "Top"}, required=True)
        cards = r"a card" if count == 1 else r"\w+ cards"
        order = "" if count == 1 else " in any order"
        words = rf"\bput {cards} from your hand on top of your library{order}"
        if not re.search(words, build.description, re.I):
            raise Unsupported(
                "PutAtLibraryPosition: unexpected wording",
                "PutAtLibraryPosition@hand",
            )
        return f"put_back(you(), {count})"

    return read


for _key, _reader in (
    ("Not", negated),
    ("EnchantedBy", attachment("EnchantedBy")),
    ("EquippedBy", attachment("EquippedBy")),
    ("BlockStatus", block_status),
    ("ToughnessGTPower", toughness_over_power),
    ("HasKeywordKind", keyword_kind),
    ("SameNameAsParentTarget", same_name),
):
    PROPERTIES.register(_key, _reader)
PROPERTIES.readers["AnyOf"] = color_pair(PROPERTIES.reader("AnyOf"))
PROPERTIES.readers["Owned"] = owner(PROPERTIES.reader("Owned"))
PROPERTIES.readers["Targets"] = targets_players(PROPERTIES.reader("Targets"))
EFFECTS.readers["PutAtLibraryPosition"] = put_from_hand(
    EFFECTS.reader("PutAtLibraryPosition")
)
FOLDS.add(same_name_removal)
