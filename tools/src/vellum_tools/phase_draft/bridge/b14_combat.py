"""Doubled triggers, goad, "block any number", "fights up to one", and rules that Phase
writes with a card's short name.

- `DoubleTriggers` is `Governed::TriggersAgain`, for the permanents its controller
  controls and the causes `TriggerCause` has.
- `Goad` and `GoadAll` are `goad(..)` of the creatures they name.
- `ExtraBlockers` without a count is `Governed::BlockAnyNumber` of the creature itself.
  A count has no vocabulary.
- "It fights up to one target creature" is the `Fight` reader's answer with the other
  creature's target made optional.
- "This creature can't be blocked" and "doesn't untap" are also read when the text names
  the card ("Trelane can't be blocked.") or starts with an ability word, and "can't be
  blocked" of an enchanted or equipped creature too.

A static ability about a group ("Creatures don't untap", "Creatures you control can't
be blocked") stays refused: the engine asks those rules only of one permanent
(`vellum_kernel`'s `rule_changes`).
"""

from __future__ import annotations

import re
from dataclasses import replace

from ..build import Ability, Build
from ..node import TYPES, Node, Unsupported, items, tag
from ..registry import EFFECTS, STATIC_MODES, AbilityReader, Reader
from ..statics import permanent_filter
from ..statics_rules import creature_rule, quiet, rule
from ..target_counts import TargetCounts
from ..targets import target

# "Intangibility — ~ can't be blocked."
ABILITY_WORD: re.Pattern[str] = re.compile(r"^[A-Z][\w' ]*? ?— ?")
# The causes of a doubled trigger that are one `TriggerCause` variant.
CAUSES: dict[str, str] = {
    "Any": "TriggerCause::Any",
    "CreatureDying": "TriggerCause::CreatureDying",
    "CreatureAttacking": "TriggerCause::CreatureAttacking",
}
CREATURE_SPECS = (
    "TargetSpec::creature",
    "TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)",
    "TargetSpec::one(TargetKind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE)",
)
ONE_FIGHTER: re.Pattern[str] = re.compile(
    r"\b(?:[Ii]t|[Tt]hat creature) fights up to one target\b"
)
AGAIN: re.Pattern[str] = re.compile(r"\btriggers? an additional time\b")


def refused(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def entering(value: object) -> str:
    """The `TriggerCause` of a doubled trigger's `cause`."""
    if isinstance(value, str) and value in CAUSES:
        return CAUSES[value]
    name = next(iter(value)) if isinstance(value, dict) and len(value) == 1 else ""
    if name != "EntersBattlefield" or not isinstance(value, dict):
        raise refused(f"DoubleTriggers.cause:{name or value}", "unsupported cause")
    fields = Node(value["EntersBattlefield"], "DoubleTriggers.cause")
    types = items(fields.take("core_types", []))
    fields.finish()
    if any(not isinstance(t, str) or t not in TYPES for t in types):
        raise refused("DoubleTriggers.cause.core_types", f"unsupported {types!r}")
    if not types:
        return "TriggerCause::PermanentEntering(&Filter::Any)"
    flags = [TYPES[str(t)] for t in types]
    union = flags[0] + "".join(f".union({flag})" for flag in flags[1:])
    return f"TriggerCause::PermanentEntering(&Filter::Types({union}))"


def another(value: dict[str, object]) -> tuple[dict[str, object], bool]:
    """A `Typed` filter without its `Another`, and whether it had one."""
    properties = items(value.get("properties", []))
    kept = [p for p in properties if p != {"type": "Another"}]
    return {**value, "properties": kept}, len(kept) != len(properties)


def sources(value: object, build: Build) -> tuple[str, bool]:
    """The filter of the permanents whose abilities trigger again, which their
    controller controls, and whether the permanent that says it is left out."""
    node = Node(value, "DoubleTriggers.affected")
    if node.fields.get("type") == "Or":
        node.take("type")
        branches = items(node.take("filters"))
        node.finish()
    else:
        branches = [value]
    filters: list[str] = []
    others: set[bool] = set()
    for branch in branches:
        if not isinstance(branch, dict) or branch.get("controller") != "You":
            raise refused("DoubleTriggers.affected", "not permanents you control")
        typed, other = another(branch)
        others.add(other)
        part = Node(typed, "DoubleTriggers.affected")
        part.expect("type", "Typed", required=True)
        filters.append(permanent_filter(part, build, "DoubleTriggers.affected"))
        part.finish()
    if len(others) != 1:
        raise refused("DoubleTriggers.affected.Another", "only some are another")
    if len(filters) == 1:
        return filters[0], others.pop()
    return f"Filter::AnyOf(&[{', '.join(filters)}])", others.pop()


def double_triggers(node: Node, build: Build) -> Ability:
    from . import b13_blocks

    kind = "DoubleTriggers"
    mode = b13_blocks.mode_fields(node, kind)
    quiet(node, kind)
    if AGAIN.search(build.description) is None:
        raise refused(f"{kind}.wording", "unsupported wording")
    cause = entering(mode.take("cause"))
    mode.finish()
    affected = node.take("affected")
    if affected is None:
        raise refused(f"{kind}.affected", "no sources")
    which, other = sources(affected, build)
    what = (
        "Governed::TriggersAgain { "
        f"sources: TriggerSources::Permanents({which}), cause: {cause}, "
        f"spells: false, another: {str(other).lower()} }}"
    )
    return Ability(f"Ability::rule_change(&{rule(what, 'AsUsual')})")


def goad_scope(build: Build) -> None:
    if build.scope.duration is not None or build.scope.all_players:
        raise refused("effect:Goad.scope", "a duration or each player")


def goad(code: Node, build: Build) -> str:
    goad_scope(build)
    result = target(code.take("target"), build, build.scope.up_to)
    if not result.objects:
        raise refused("effect:Goad.target", "expected creatures")
    if result.spec:
        build.add_target(result.spec)
    return f"goad({result.objects})"


def goad_all(code: Node, build: Build) -> str:
    goad_scope(build)
    node = Node(code.take("target"), "effect:GoadAll.target")
    node.expect("type", "Typed", required=True)
    which = permanent_filter(node, build, "effect:GoadAll.target")
    node.finish()
    return f"goad(permanents({which}))"


def block_any_number(node: Node, build: Build) -> Ability:
    from . import b13_blocks

    kind = "ExtraBlockers"
    mode = b13_blocks.mode_fields(node, kind)
    if mode.take("count") is not None:
        raise refused("static:ExtraBlockers.count", "a number of extra blockers")
    mode.finish()
    if node.take("affected") != {"type": "SelfRef"}:
        raise refused("static:ExtraBlockers.affected", "another creature")
    granted = [{"type": "AddStaticMode", "mode": {kind: {}}}]
    if node.take("modifications") not in ([], granted):
        raise refused("static:ExtraBlockers.modifications", "another modification")
    for key in ("affected_zone", "effect_zone"):
        node.expect(key, None)
    node.expect("active_zones", [])
    node.expect("characteristic_defining", False)
    if "can block any number of creatures" not in build.description:
        raise refused(f"{kind}.wording", "unsupported wording")
    what = "Governed::BlockAnyNumber(Objects::This)"
    return Ability(f"Ability::rule_change(&{rule(what, 'AsUsual')})")


def up_to_one_fight(previous: Reader) -> Reader:
    """ "Fights up to one target creature": the other creature's target is optional."""

    def read(code: Node, build: Build) -> str:
        from . import b8_fight_transform
        from .b13_multi import counted_spec

        scope = build.scope
        counts = scope.up_to
        if (
            counts is None
            or (counts.least, counts.most) != (0, 1)
            or counts.distribute is not None
            or counts.x
            or tag(code.fields.get("target")) != "Typed"
            or "up to one" not in build.description
        ):
            return previous(code, build)
        before = len(build.targets)
        # "Target creature you control gets +2/+2. It fights up to one target creature
        # you don't control." has one earlier target, which "it" is.
        first_is_it = (
            code.fields.get("subject") == {"type": "ParentTarget"}
            and before == 1
            and build.targets[0].startswith(CREATURE_SPECS)
            and ONE_FIGHTER.search(build.description) is not None
        )
        build.scope = replace(scope, up_to=None)
        try:
            if first_is_it:
                code.take("subject")
                other = b8_fight_transform.side(
                    code.take("target"),
                    "target",
                    build,
                    b8_fight_transform.CONTROLLER_AFTER,
                    distinct=False,
                )
                expression = f"fight(target(), {other})"
            else:
                expression = previous(code, build)
        finally:
            build.scope = scope
        if len(build.targets) == before:
            raise refused("effect:Fight.scope", "no target to leave out")
        spec, distinct, _ = build.targets[-1].partition(".distinct()")
        build.targets[-1] = counted_spec(spec, TargetCounts(0, 1)) + distinct
        return expression

    return read


def named(build: Build) -> str:
    """The description with this card's short name, or an ability word before "~",
    replaced by "~"."""
    text = ABILITY_WORD.sub("", build.description)
    short = build.card_name.split(",")[0]
    if short and text.startswith(f"{short} "):
        text = "~" + text[len(short) :]
    return text


def names_this(previous: AbilityReader) -> AbilityReader:
    def read(node: Node, build: Build) -> Ability:
        description = build.description
        if node.fields.get("affected") == {"type": "SelfRef"}:
            build.description = named(build)
        try:
            return previous(node, build)
        finally:
            build.description = description

    return read


def attached_unblockable(previous: AbilityReader) -> AbilityReader:
    """ "Enchanted creature can't be blocked."."""
    attached: AbilityReader = creature_rule(
        "Governed::BeBlocked({objects})",
        "AsUsual",
        "CantBeBlocked",
        frozenset({"AttachedTo"}),
    )

    def read(node: Node, build: Build) -> Ability:
        affected = node.fields.get("affected")
        properties = (
            items(affected.get("properties", [])) if isinstance(affected, dict) else []
        )
        if any(tag(p) in ("EnchantedBy", "EquippedBy") for p in properties):
            return attached(node, build)
        return previous(node, build)

    return read


EFFECTS.register("Goad", goad)
EFFECTS.register("GoadAll", goad_all)
STATIC_MODES.register("DoubleTriggers", double_triggers)
STATIC_MODES.register("ExtraBlockers", block_any_number)
