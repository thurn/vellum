"""Limits on which creatures can block, and on how many.

"[Creatures] can block only [quality]." and "[Creatures] can't block [quality]." are both
Phase's `BlockRestriction`, whose `filter` is the attackers that may be blocked, negated for
"can't": `Governed::BlocksOnly`. "Can't be blocked by more than one creature." is
`CantBeBlockedByMoreThan`, and the newer `CantBeBlockedExceptBy.kind` names the blockers as
a `Quality` filter or a `MinBlockers` count: both are `Governed::BlockedBy`.

A quality that names a controller is refused: the engine reads the attackers of
`BlocksOnly` for the blocker's controller, not the controller of the ability that says
"you". So is one that compares with the source's power, which the engine does not read as
blockers are declared.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Node, Unsupported, items, number, tag
from ..registry import STATIC_MODES
from ..statics import static_objects, subtype_filter
from ..statics_rules import SELF, quiet, rule
from ..targets import filter_of

# A description that names the card by its own name, which the drafter writes for "~".
NAMED: re.Pattern[str] = re.compile(
    r"(?!(?:Creatures|All|Each|Other)\b)[A-Z][\w'-]*(?:,? (?:of |the )?[A-Z][\w'-]*)* can"
)


def quality(value: object, build: Build, kind: str) -> str:
    """The `Filter` of the creatures a restriction names. Each is a creature, so a bare
    creature type adds nothing and a creature type alone ("Walls") is its subtype."""
    node = Node(value, kind)
    shape = node.fields.get("type")
    if shape == "Or":
        node.take("type")
        members = [quality(m, build, kind) for m in items(node.take("filters"))]
        node.finish()
        if len(members) < 2:
            raise Unsupported(f"{kind}: an Or of one", f"{kind}.filters")
        return f"Filter::AnyOf(&[{', '.join(members)}])"
    if shape != "Typed":
        raise Unsupported(f"{kind}: unsupported {shape!r}", f"{kind}:{shape}")
    if node.fields.get("controller") is not None:
        raise Unsupported(f"{kind}: a controller", f"{kind}.controller")
    types = items(node.fields.get("type_filters", []))
    if (
        len(types) == 1
        and tag_of(types[0]) == "Subtype"
        and not node.fields.get("properties")
    ):
        for key in ("type", "type_filters", "properties", "controller"):
            node.take(key)
        node.finish()
        return subtype_filter(types[0], kind)
    node.fields["type_filters"] = [t for t in types if t != "Creature"]
    node.take("type")
    expression = filter_of(node, build)
    node.finish()
    if "Creature" not in types or expression == "Filter::Any":
        raise Unsupported(f"{kind}: every creature", f"{kind}.type_filters")
    if "SourcePower" in expression:
        raise Unsupported(f"{kind}: the source's power", f"{kind}.SourcePower")
    return expression


def tag_of(value: object) -> str | None:
    if isinstance(value, dict) and len(value) == 1:
        return str(next(iter(value)))
    return None


def except_by(value: object, build: Build) -> str:
    """The `BlockedBy` of a `CantBeBlockedExceptBy` mode's `kind`."""
    kind = "CantBeBlockedExceptBy"
    if tag_of(value) == "Quality":
        assert isinstance(value, dict)
        filter_code = quality(value["Quality"], build, kind)
        return f"BlockedBy::OnlyMatching(&{filter_code})"
    if tag_of(value) == "MinBlockers":
        assert isinstance(value, dict)
        counted = Node(value["MinBlockers"], f"{kind}.MinBlockers")
        least = number(counted.take("min"), 2, 20)
        counted.finish()
        return f"BlockedBy::AtLeast({least})"
    raise Unsupported(f"{kind}: unsupported kind {value!r}", f"{kind}.kind")


def mode_fields(node: Node, name: str) -> Node:
    """The fields of the one-key `mode` object `{name: {...}}`."""
    mode = node.take("mode")
    if not isinstance(mode, dict) or set(mode) != {name}:
        raise Unsupported(f"{name}: mode {mode!r}", f"{name}.mode")
    return Node(mode[name], name)


def subjects(node: Node, build: Build, name: str) -> str:
    """The creatures a restriction is about: this one, the one this is attached to, or
    those a filter accepts."""
    affected = node.take("affected")
    if tag(affected) == "Typed" and isinstance(affected, dict):
        if "Creature" not in items(affected.get("type_filters", [])) and not any(
            tag_of(t) == "Subtype" for t in items(affected.get("type_filters", []))
        ):
            raise Unsupported(f"{name}: not creatures", f"{name}.affected")
    objects = static_objects(affected, build)
    if objects == "Objects::This" and not (
        SELF.search(build.description) or NAMED.match(build.description)
    ):
        raise Unsupported(
            f"{name}: the text names another subject", f"{name}.affected@text"
        )
    return objects


def block_restriction(node: Node, build: Build) -> Ability:
    kind = "BlockRestriction"
    mode = mode_fields(node, kind)
    blockers = subjects(node, build, kind)
    quiet(node, kind)
    value = mode.take("filter")
    mode.finish()
    if tag(value) == "Not":
        negated = Node(value, kind)
        negated.take("type")
        attackers = f"Filter::Not(&{quality(negated.take('filter'), build, kind)})"
        negated.finish()
        wording = "can't block "
    else:
        attackers = quality(value, build, kind)
        wording = "can block only "
    if wording not in build.description:
        raise Unsupported(f"{kind}: unsupported wording", f"{kind}.wording")
    what = f"Governed::BlocksOnly {{ blockers: {blockers}, attackers: &{attackers} }}"
    return Ability(f"Ability::rule_change(&{rule(what, 'AsUsual')})")


def cant_be_blocked_by_more_than(node: Node, build: Build) -> Ability:
    kind = "CantBeBlockedByMoreThan"
    mode = mode_fields(node, kind)
    attackers = subjects(node, build, kind)
    quiet(node, kind)
    most = number(mode.take("max"), 1, 20)
    mode.finish()
    return Ability(
        f"Ability::rule_change(&blocked_by({attackers}, BlockedBy::AtMost({most})))"
    )


STATIC_MODES.register("BlockRestriction", block_restriction)
STATIC_MODES.register("CantBeBlockedByMoreThan", cant_be_blocked_by_more_than)
