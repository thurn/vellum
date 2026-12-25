"""`ability.multi_target`: an instance of "target" that takes any number of targets but one.

Phase writes the least and most targets in `multi_target`, on a spell's ability, an
activated or triggered one, or a later link of a chain. A `max` of null is "any number of",
and a bound that is the variable X is "X target" (both bounds) or "up to X target" (a
minimum of 0).

The effect's reader reads its target as though there were one, and `counted` then rewrites
the `TargetSpec` it added. Only the effects in `SET_EFFECTS` are read this way, because
their Vellum instruction acts on whatever the whole instance of "target" chose.
A counted `ChangeZone` of targeted cards in a graveyard is also read here.

Rejected:

- "one or more" (a minimum of 1 or more with no maximum) as
  `ability.multi_target@range-open`: `TargetSpec` has no constructor that renders it.
- A bound that is any quantity but X as `ability.multi_target@range`.
- X in a triggered ability, or X that neither the spell's mana cost nor the activation cost
  has, or that the text defines ("where X is"), as `ability.multi_target@x-source`.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported, tag
from ..registry import EFFECTS, TARGET_COUNTS, TARGET_SETS, Reader
from ..target_counts import TargetCounts
from ..targets import target

X = {"type": "Ref", "qty": {"type": "Variable", "name": "X"}}
# Effects whose Vellum instruction takes the objects or players of a whole instance of
# "target".
SET_EFFECTS = (
    "Bounce",
    "ChangeZone",
    "DealDamage",
    "Destroy",
    "Detain",
    "Discard",
    "Draw",
    "GainControl",
    "GainLife",
    "GenericEffect",
    "Goad",
    "LoseLife",
    "Mill",
    "PhaseOut",
    "Pump",
    "PutAtLibraryPosition",
    "PutCounter",
    "Suspect",
    "Tap",
    "Untap",
)
# The named constructors the target readers write, as a kind and a filter.
CONSTRUCTORS = {
    "TargetSpec::creature()": ("Permanent", "Filter::Types(Types::CREATURE)"),
    "TargetSpec::player()": ("Player", "Filter::Any"),
    "TargetSpec::opponent()": ("Player", "Filter::Whose(&Players::EachOpponent)"),
    "TargetSpec::spell()": ("Spell", "Filter::Any"),
}
ONE: re.Pattern[str] = re.compile(
    r"TargetSpec::one\(TargetKind::(\w+), (.*)\)", re.DOTALL
)


def read_counts(multi_target: object, optional: bool) -> TargetCounts:
    """The counts of a `multi_target` field, beside the ability's `optional_targeting`."""
    if not isinstance(multi_target, dict) or set(multi_target) - {"min", "max"}:
        raise Unsupported(
            "ability.multi_target: expected a range", "ability.multi_target@range"
        )
    least: object = multi_target.get("min")
    most: object = multi_target.get("max")
    if most == X and (least == X or (type(least) is int and least == 0)):
        counts = TargetCounts(0, None, x="exactly_x" if least == X else "up_to_x")
    elif (
        type(least) is int
        and least >= 0
        and (most is None or (type(most) is int and 1 <= most < 255 and most >= least))
    ):
        if most is None and least:
            raise Unsupported(
                'ability.multi_target: "one or more" targets',
                "ability.multi_target@range-open",
            )
        counts = TargetCounts(least, most)
    else:
        raise Unsupported(
            "ability.multi_target: unsupported bounds", "ability.multi_target@range"
        )
    # Phase writes "up to one target" as both flags, a range of zero to one.
    if optional and (counts.least, counts.most) != (0, 1):
        raise Unsupported(
            "ability.optional_targeting beside a wider range",
            "ability.optional_targeting@range",
        )
    return counts


def x_is_announced(build: Build) -> bool:
    """Whether the X of the ability being read is one its controller announces for a cost."""
    paid = build.cost_has_x or (build.has_x and build.of_spell)
    return paid and not build.trigger_mode and "where x is" not in low(build)


def low(build: Build) -> str:
    return build.description.lower()


def counted_spec(spec: str, counts: TargetCounts) -> str:
    """The `TargetSpec` of one target, `spec`, taken `counts` times."""
    suffix = ""
    if spec.endswith(".other()"):
        spec, suffix = spec.removesuffix(".other()"), ".other()"
    one = ONE.fullmatch(spec)
    parts = (one[1], one[2]) if one else CONSTRUCTORS.get(spec)
    least, most = counts.least, counts.most
    if counts.x:
        if parts is None:
            raise refused_spec()
        return f"TargetSpec::{counts.x}(TargetKind::{parts[0]}, {parts[1]}){suffix}"
    if parts is None and spec != "TargetSpec::any_target()":
        raise refused_spec()
    if (least, most) == (1, 1):
        return spec + suffix
    maximum = "u8::MAX" if most is None else str(most)
    if parts is None or 0 < least < (most or 0):
        return f"{spec}{suffix}.range({least}, {maximum})"
    kind, filters = parts
    if least:
        return f"TargetSpec::exactly({least}, TargetKind::{kind}, {filters}){suffix}"
    if most == 1:
        return f"TargetSpec::up_to_one(TargetKind::{kind}, {filters}){suffix}"
    return f"TargetSpec::up_to({maximum}, TargetKind::{kind}, {filters}){suffix}"


def refused_spec() -> Unsupported:
    return Unsupported(
        "ability.multi_target: unsupported target", "ability.multi_target@target"
    )


def counted(build: Build, before: int, counts: TargetCounts) -> None:
    """Gives the target that an effect's reader added, after the `before` earlier ones, its
    counts."""
    if len(build.targets) != before + 1:
        raise Unsupported(
            "ability.multi_target: the effect added no target of its own",
            "ability.multi_target@target",
        )
    if counts.x and not x_is_announced(build):
        raise Unsupported(
            "ability.multi_target: X is not announced for a cost",
            "ability.multi_target@x-source",
        )
    build.targets[-1] = counted_spec(build.targets[-1], counts)


def from_graveyards(code: Node, build: Build) -> str:
    """ "Exile up to two target cards from a single graveyard", "return any number of target
    creature cards from your graveyard to the battlefield": targeted cards leaving a
    graveyard."""
    if build.scope.duration is not None or build.scope.all_players:
        raise refused_move("a duration or each player")
    code.expect("origin", "Graveyard", required=True)
    destination = code.take("destination")
    for flag in ("owner_library", "enter_transformed", "enters_attacking"):
        code.expect(flag, False)
    tapped = code.take("enter_tapped", False)
    under = code.take("under_your_control", False)
    if type(tapped) is not bool or type(under) is not bool:
        raise refused_move("expected booleans")
    if destination != "Battlefield" and (tapped or under):
        raise refused_move("a battlefield flag on another move")
    if under != bool(re.search(r"\bunder your control\b", low(build))):
        raise refused_move("the controller differs from the text")
    subject = target(code.take("target"), build)
    if subject.kind != "GraveyardCard" or not subject.spec:
        raise refused_move("not a targeted card in a graveyard")
    build.subject = subject
    build.add_target(subject.spec)
    build.moved = "exiled" if destination == "Exile" else "left"
    if destination == "Exile":
        return f"exile({subject.objects})"
    if destination == "Hand":
        return f"return_to_hand({subject.objects})"
    if not tapped and not under:
        return f"return_to_battlefield({subject.objects})"
    build.uses.add("use vellum_card::PutOnto;")
    player = "Some(you())" if under else "None"
    return (
        f"put_onto_battlefield(&PutOnto {{ objects: {subject.objects}, under: {player}, "
        f"tapped: {str(tapped).lower()}, linked: false, attacking: None, "
        "counters: &[], changed: &[], attacking_if: None, counters_if: None })"
    )


def refused_move(message: str) -> Unsupported:
    label = "effect:ChangeZone.from_graveyard"
    return Unsupported(f"{label}: {message}", label)


def counted_moves(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if (
            build.scope.counted
            and code.fields.get("origin") == "Graveyard"
            and code.fields.get("destination") in ("Exile", "Hand", "Battlefield")
            and tag(code.fields.get("target")) in ("Typed", "Or")
        ):
            return from_graveyards(code, build)
        return previous(code, build)

    return read


EFFECTS.readers["ChangeZone"] = counted_moves(EFFECTS.reader("ChangeZone"))
TARGET_COUNTS.register("multi_target", read_counts)
for _kind in SET_EFFECTS:
    TARGET_SETS.register(_kind, counted)
