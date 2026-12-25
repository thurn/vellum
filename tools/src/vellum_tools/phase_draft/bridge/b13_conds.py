"""Phase's conditions on the turn, on attacking and on several things at once.

`DuringYourTurn`, `SourceIsAttacking` and `And` are read as conditions. "This creature can't
attack unless defending player controls an Island." is no condition of the game: the limit
is tested for each player the creature could attack, so Phase's `CantAttack` static with a
negated `DefendingPlayerControls` is read whole, as a ban `only_if` the defending player
controls none. "You control a white or black permanent" is
`IsPresent` with an `Or` filter, which `b3_defender_waiver.is_present` hands to
`present_either`.
"""

from __future__ import annotations

import re

from ..amounts import condition as read_condition
from ..build import Ability, Build
from ..node import Node, Unsupported, items, tag
from ..registry import CONDITIONS, STATIC_LISTS
from ..statics import permanent_filter
from ..statics_rules import quiet, rule
from ..targets import filter_of

# "As long as it's attacking", never "it's attacking the player with the most life".
ATTACKING: re.Pattern[str] = re.compile(
    r"(?:~ is|it is|it's|it isn't) attacking(?=[,.]| or )"
)
UNLESS_DEFENDER = "can't attack unless defending player controls "
ANOTHER = {"type": "Another"}
ON_BATTLEFIELD = {"type": "InZone", "zone": "Battlefield"}


def during_your_turn(node: Node, build: Build) -> str:
    return "Condition::TurnOf(Players::You)"


def source_is_attacking(node: Node, build: Build) -> str:
    if not ATTACKING.search(build.description):
        raise Unsupported(
            "SourceIsAttacking: the text says more than that it is attacking",
            "condition:SourceIsAttacking@text",
        )
    return "Condition::Is(this(), Filter::Attacking)"


def joined(node: Node, build: Build) -> str:
    """`condition:And`. An "if you do" among them is about the instruction before, which
    `Condition::All` does not say."""
    branches = items(node.take("conditions"))
    if len(branches) < 2:
        raise Unsupported("And: of one condition", "condition:And.conditions")
    for branch in branches:
        if tag(branch) in ("IfYouDo", "WhenYouDo"):
            raise Unsupported(
                "And: joined to what an instruction did",
                f"condition:And.conditions:{tag(branch)}",
            )
    parts = [read_condition(branch, build) for branch in branches]
    return f"Condition::All(&[{', '.join(parts)}])"


def present_either(filter_node: Node, build: Build) -> str:
    """ "You control a [first] or [second]", an `Or` of `Typed` permanent filters with one
    controller, "you" or your opponents."""
    kind = "condition:IsPresent.filter:Or"
    filter_node.expect("type", "Or", required=True)
    branches = items(filter_node.take("filters"))
    filter_node.finish()
    if len(branches) < 2:
        raise Unsupported("IsPresent: Or of one filter", kind)
    parts: list[str] = []
    controllers: list[object] = []
    others: list[bool] = []
    for branch in branches:
        member = Node(branch, f"{kind}.filters")
        member.expect("type", "Typed", required=True)
        controllers.append(member.take("controller"))
        properties = items(member.take("properties", []))
        if properties.count(ON_BATTLEFIELD) != 1:
            raise Unsupported("IsPresent: Or off the battlefield", f"{kind}.InZone")
        others.append(ANOTHER in properties)
        member.fields["properties"] = [
            p for p in properties if p not in (ANOTHER, ON_BATTLEFIELD)
        ]
        member.fields["controller"] = None
        parts.append(permanent_filter(member, build, f"{kind}.filters"))
        member.finish()
    controller = controllers[0]
    if controller not in ("You", "Opponent") or controllers.count(controller) != len(
        controllers
    ):
        raise Unsupported("IsPresent: Or of several controllers", f"{kind}.controller")
    # "Another Merfolk or an Island" leaves the source out of one branch only.
    if len(set(others)) != 1:
        raise Unsupported("IsPresent: Or with one 'another'", f"{kind}.Another")
    whose = filter_of(
        Node(
            {"type": "Typed", "type_filters": [], "controller": controller},
            kind,
        ),
        build,
    )
    either = f"Filter::AnyOf(&[{', '.join(parts)}])"
    objects = (
        "Objects::All { zone: Zone::Battlefield, "
        f"filter: Filter::All(&[{either}, {whose}]) }}"
    )
    if others[0]:
        objects = f"Objects::Other(&{objects})"
    return (
        f"Condition::Compare(Amount::Count(&{objects}), "
        "Comparison::AtLeast, Amount::Fixed(1))"
    )


def defender_filter(value: object) -> object:
    """The `filter` of `Not(DefendingPlayerControls)`, or None for any other condition."""
    if tag(value) != "Not":
        return None
    wrapper = Node(value, "condition")
    inner = wrapper.fields.get("condition")
    if tag(inner) != "DefendingPlayerControls":
        return None
    found = Node(inner, "condition:DefendingPlayerControls")
    found.take("type")
    result = found.take("filter")
    found.finish()
    wrapper.take("type")
    wrapper.take("condition")
    wrapper.finish()
    return result


def unless_defender_controls(
    nodes: list[Node], build: Build
) -> tuple[set[int], list[Ability]] | None:
    consumed: set[int] = set()
    drafted: list[Ability] = []
    for index, original in enumerate(nodes):
        if original.fields.get("mode") != "CantAttack":
            continue
        raw = defender_filter(original.fields.get("condition"))
        if raw is None:
            continue
        node = Node(dict(original.fields), "static")
        node.take("mode")
        node.take("condition")
        build.description = str(node.take("description") or "")
        if UNLESS_DEFENDER not in build.description:
            raise Unsupported(
                "CantAttack: wording the rule does not say",
                "condition:DefendingPlayerControls@text",
            )
        node.expect("affected", {"type": "SelfRef"}, required=True)
        quiet(node, "CantAttack")
        node.finish()
        kind = "condition:DefendingPlayerControls.filter"
        defended = Node(raw, kind)
        defended.expect("type", "Typed", required=True)
        defended.expect("controller", None)
        expression = permanent_filter(defended, build, kind)
        defended.finish()
        governed = rule("Governed::Attack(Objects::This)", "Never")
        controls = (
            "Condition::Compare(Amount::Count(&permanents_controlled_by("
            f"&Players::DefendingPlayer, {expression})), Comparison::AtLeast, "
            "Amount::Fixed(1))"
        )
        drafted.append(
            Ability(
                f"Ability::rule_change(&{governed}).only_if(&Condition::Not("
                f"&{controls}))"
            ),
        )
        consumed.add(index)
    return (consumed, drafted) if consumed else None


CONDITIONS.register("DuringYourTurn", during_your_turn)
CONDITIONS.register("SourceIsAttacking", source_is_attacking)
CONDITIONS.register("And", joined)
STATIC_LISTS.add(unless_defender_controls)
