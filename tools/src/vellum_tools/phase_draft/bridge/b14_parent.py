"""More referents of Phase's `ParentTarget` and `ParentTargetController`.

Each shape is accepted only where the Oracle sentence leaves one referent:

- "those creatures don't untap during their controller's next untap step": the targets,
  not their controller;
- "Otherwise, put that card into your hand" after a reveal: `those()`;
- "If that player does, they lose 2 life" after a targeted player's sacrifice:
  `target_player()`;
- "If evidence was collected, put a stun counter on it": `target()`;
- "its controller" of an up-to-one target, of the object a trigger is about, or of the one
  target, for tokens and sacrifices;
- conditions on the equipped creature, and on a target that may be either of two kinds.
"""

from __future__ import annotations

import re

from ..build import Build, Target
from ..node import Node, Unsupported, items
from ..registry import CONDITIONS, SACRIFICERS, TARGETS, Reader, TargetReader
from ..target_counts import TargetCounts
from ..targets import any_of
from . import b5_arrival, b7_conditions_objects
from .b13_players import OBJECT_MODES, said

STAY_TAPPED: re.Pattern[str] = re.compile(
    r"\b(?:Those creatures don't|That creature doesn't) untap during"
    r" (?:its|their) controller's next untap step\b"
)
THAT_PLAYER_DOES: re.Pattern[str] = re.compile(
    r"^Target (?:player|opponent) sacrifices [^.]+\."
    r" If that player does, they lose \d+ life\.$"
)
EVIDENCE: re.Pattern[str] = re.compile(
    r"\bIf evidence was collected, put a stun counter on it\b"
)
PLAYER_SPECS = ("TargetSpec::player()", "TargetSpec::opponent()")
UP_TO_ONE = "TargetSpec::up_to_one(TargetKind::Permanent"


def parent(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    found = None if up_to else referent(build)
    if found is None:
        return _parent(node, build, up_to)
    return found


def referent(build: Build) -> Target | None:
    text = said(build)
    consumer = build.consumer
    targets = build.targets
    if (
        consumer == "GenericEffect"
        and len(targets) == 1
        and not build.moved
        and STAY_TAPPED.search(text)
    ):
        return Target(objects="target()", kind="Parent")
    if (
        consumer == "ChangeZone"
        and not targets
        and build.links[:1]
        and build.links[0][0] == "RevealTop"
        and all(link[:2] == ("ChangeZone", "ParentTarget") for link in build.links[1:])
        and "Otherwise" in text
    ):
        return Target(objects="those()", kind="Parent")
    if (
        consumer == "LoseLife"
        and len(targets) == 1
        and targets[0] in PLAYER_SPECS
        and THAT_PLAYER_DOES.match(text)
    ):
        return Target(players="target_player()", kind="Parent")
    if (
        consumer == "PutCounter"
        and len(targets) == 1
        and not build.moved
        and EVIDENCE.search(text)
    ):
        return Target(objects="target()", kind="Parent")
    return None


def parent_controller(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    text = said(build)
    if not up_to and "controller" in text:
        if len(build.targets) == 1 and build.targets[0].startswith(UP_TO_ONE):
            return Target(players="controller_of(target())", kind="Parent")
    return _parent_controller(node, build, up_to)


def this(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    """Phase writes some "it gets +1/+1" of an instant as the spell itself, which has no
    power to change."""
    if build.is_spell and build.of_spell and not build.trigger_mode:
        if build.consumer == "Pump":
            raise Unsupported(
                "target: SelfRef, a spell given power or toughness",
                "target:SelfRef@PumpedSpell",
            )
    return _this(node, build, up_to)


def controller_players(build: Build) -> str:
    return TARGETS.reader("ParentTargetController")(
        Node({}, "target"), build, None
    ).players


def owner(value: object, build: Build) -> str:
    """A token's owner: "that creature's controller creates", of a trigger's object."""
    if (
        value == {"type": "ParentTargetController"}
        and not build.targets
        and build.trigger_mode in OBJECT_MODES
    ):
        return controller_players(build)
    return _owner(value, build)


def sacrificer(build: Build, count: int) -> str:
    if not re.search(r"\bcontroller (?:may )?sacrifices\b", build.description):
        raise Unsupported(
            "target.controller: ParentTargetController where no controller sacrifices",
            "effect:Sacrifice.controller:ParentTargetController",
        )
    return controller_players(build)


ATTACHED_IF: re.Pattern[str] = re.compile(
    r"\b(?:on|untap) (?:equipped|enchanted) creature if it's\b"
)


def tested_object(use_lki: bool, build: Build) -> str:
    """The object a condition asks about: "the equipped creature, if it's white"."""
    if build.trigger_mode and not build.targets and ATTACHED_IF.search(said(build)):
        return "Objects::AttachedTo"
    return _tested_object(use_lki, build)


def target_matches(node: Node, build: Build) -> str:
    """`TargetMatchesFilter` of "red or green": either filter of the one target."""
    value = node.fields.get("filter")
    if not (
        isinstance(value, dict)
        and value.get("type") == "Or"
        and len(build.targets) == 1
    ):
        return _target_matches(node, build)
    kind = "condition:TargetMatchesFilter.filter"
    branches = Node(node.take("filter"), kind)
    branches.expect("type", "Or")
    options = [
        [b7_conditions_objects.tested_filter(branch, build, "TargetMatchesFilter")]
        for branch in items(branches.take("filters"))
    ]
    branches.finish()
    if len(options) < 2 or ["Filter::Any"] in options:
        raise Unsupported("condition filter: Or without two restrictions", f"{kind}:Or")
    use_lki = b7_conditions_objects.flag(node, "use_lki")
    negated = b7_conditions_objects.flag(node, "negated")
    subject = b7_conditions_objects.tested_object(use_lki, build)
    condition = f"Condition::Is({subject}, {any_of(options)})"
    return f"Condition::Not(&{condition})" if negated else condition


_parent: TargetReader = TARGETS.reader("ParentTarget")
_parent_controller: TargetReader = TARGETS.reader("ParentTargetController")
_this: TargetReader = TARGETS.reader("SelfRef")
_owner = b5_arrival.owner
_tested_object = b7_conditions_objects.tested_object
_target_matches: Reader = CONDITIONS.reader("TargetMatchesFilter")

TARGETS.readers["ParentTarget"] = parent
TARGETS.readers["SelfRef"] = this
TARGETS.readers["ParentTargetController"] = parent_controller
setattr(b5_arrival, "owner", owner)
setattr(b7_conditions_objects, "tested_object", tested_object)
CONDITIONS.readers["TargetMatchesFilter"] = target_matches
SACRIFICERS.register("ParentTargetController", sacrificer)
