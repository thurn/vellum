"""Combat and untap rules of every permanent a filter accepts.

"Creatures without flying can't block this turn.", "Creatures your opponents control attack
each combat if able.", "Blue creatures you control can't be blocked." and "Islands don't
untap during their controllers' untap steps." are `Governed::Block`, `MustAttack`,
`BeBlocked` and `UntapInUntapStep` of `permanents(..)`, from a static ability or, as
`change_rule(..)`, from a resolving effect. Such an effect also covers a permanent that
arrives later (CR 611.2c), which is how the engine reads `permanents(..)` in these rules.

"That creature can't attack or block for as long as you control this" is the same two
rules of the object the instruction before acted on.

The engine reads the filter while the rule is in force, with no target, no X and no value
from the resolution, so a filter that needs one of these is refused. An untap rule's filter
may read the creature type the permanent chose.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Node, Unsupported, items, tag
from ..registry import (
    GENERIC_EFFECT_MODES,
    STATIC_MODES,
    AbilityReader,
    Reader,
)
from ..statics import ATTACHED, effect_objects, effect_until, static_objects
from ..statics_rules import quiet, rule
from . import b13_attached, b14_generic

# The imports above register the readers that this module wraps.
_REGISTERED: tuple[object, ...] = (b13_attached, b14_generic)

GROUP: re.Pattern[str] = re.compile(r"(?:Objects::Other\(&)?permanents\(.*\)", re.S)
PARENT: dict[str, object] = {"type": "ParentTarget"}
CHOSEN_TYPE = "Filter::Chosen(ChosenKind::CreatureType)"
# What a filter can say that is known only to the resolution or the permanent that made
# the rule.
BY_MAKER: re.Pattern[str] = re.compile(
    r"\bChosen\b|\bTarget\b|\btarget_|\bthat_player\b|\bSharesC|\bSameNameAs\b"
    r"|StatValue::(?!(?:Number|OwnPower)\b)|\bAttachedTo\b|\bOneOf\b"
    r"|\bX\b|\w_x\("
)
# The rule of each mode: what it governs and when.
RULES: dict[str, tuple[str, str]] = {
    "CantBlock": ("Governed::Block({objects})", "Never"),
    "CantAttack": (
        "Governed::Attack { attackers: {objects}, unless_defender_controls: None }",
        "Never",
    ),
    "CantBeBlocked": ("Governed::BeBlocked({objects})", "AsUsual"),
    "MustAttack": ("Governed::MustAttack({objects})", "AsUsual"),
    "CantUntap": ("Governed::UntapInUntapStep({objects})", "Never"),
}


def named(affected: object) -> bool:
    """Whether `affected` is a filter of permanents and not of an enchanted or equipped
    one."""
    if not isinstance(affected, dict) or tag(affected) != "Typed":
        return False
    properties = items(affected.get("properties", []))
    return not any(tag(p) in ATTACHED for p in properties)


def checked(objects: str, kind: str, field: str) -> str:
    """`objects`, if the engine can read its filter for as long as the rule lasts."""
    filters = objects.replace(CHOSEN_TYPE, "") if kind == "CantUntap" else objects
    if GROUP.fullmatch(objects) is None or BY_MAKER.search(filters):
        raise Unsupported(
            f"{kind}: a filter the rule can't keep: {objects}", f"{kind}.{field}"
        )
    return objects


def changed(kind: str, objects: str) -> str:
    what, when = RULES[kind]
    return rule(what.replace("{objects}", objects), when)


def group_static(kind: str, previous: AbilityReader) -> AbilityReader:
    """A static ability that changes a rule of a set of permanents."""

    def read(node: Node, build: Build) -> Ability:
        if not named(node.fields.get("affected")):
            return previous(node, build)
        quiet(node, kind)
        objects = checked(
            static_objects(node.take("affected"), build), kind, "affected:filter"
        )
        return Ability(f"Ability::rule_change(&{changed(kind, objects)})")

    return read


def finish_grant(grant: Node, kind: str) -> None:
    for key in ("condition", "affected_zone", "effect_zone"):
        grant.expect(key, None)
    grant.expect("active_zones", [])
    grant.expect("characteristic_defining", False)
    grant.expect("modifications", [{"type": "AddStaticMode", "mode": kind}])
    grant.take("description")
    grant.finish()


def group_grant(kind: str, previous: Reader) -> Reader:
    """An effect that changes a rule for a while, of a set of permanents or of the object
    the instruction before acted on."""

    def read(code: Node, build: Build) -> str:
        statics = items(code.fields.get("static_abilities", []))
        only = statics[0] if len(statics) == 1 else None
        if not isinstance(only, dict) or build.scope.all_players:
            return previous(code, build)
        affected, aimed = only.get("affected"), code.fields.get("target")
        group = named(affected) and aimed is None
        if not group and (affected != PARENT or aimed not in (None, PARENT)):
            return previous(code, build)
        code.take("static_abilities")
        grant = Node(only, "generic static")
        grant.expect("mode", kind, required=True)
        objects = effect_objects(code, grant, build)
        if group:
            objects = checked(objects, kind, "effect:filter")
            # An effect on "other creatures" would be started on those there now.
            if objects.startswith("Objects::Other("):
                raise Unsupported(f"{kind}: other permanents", f"{kind}.effect:Other")
        elif objects not in ("target()", "those()", "Objects::Those"):
            raise Unsupported(
                f"{kind}: unsupported subject {objects}", f"GenericEffect:{kind}.Other"
            )
        finish_grant(grant, kind)
        return f"change_rule(&{changed(kind, objects)}, {effect_until(code, build)})"

    return read


for _kind in ("CantBlock", "CantBeBlocked", "MustAttack", "CantUntap"):
    STATIC_MODES.readers[_kind] = group_static(_kind, STATIC_MODES.reader(_kind))
for _kind in ("CantBlock", "CantBeBlocked", "MustAttack", "CantAttack"):
    GENERIC_EFFECT_MODES.readers[_kind] = group_grant(
        _kind, GENERIC_EFFECT_MODES.reader(_kind)
    )
