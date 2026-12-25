"""`ChangeZone` of a card out of a graveyard, and an ability's `forward_result`.

The move is read for three targets:

- a targeted card ("target creature card from your graveyard"), exiled, returned to hand,
  or put onto the battlefield;
- the permanent with the ability as it died ("When this creature dies, return it to the
  battlefield"), the card `Objects::TriggeredOnIn(Zone::Graveyard)` names;
- the card with the ability while it is in the graveyard ("Return this card from your
  graveyard to the battlefield"), whose ability then works there.

A move onto the battlefield is under its owner's control unless the text says otherwise
(CR 110.2a puts it under the control of the player told to put it there, so a card of any
graveyard is read only when the text names the owner or "you").

`forward_result` says that the links after this one act on the object it moved. Their
`ParentTarget` is then `those()`, not `target()`: the card is a new object (CR 400.7).
"""

from __future__ import annotations

import re

from ..build import Ability, Build, Link, Target
from ..delayed import PLACEHOLDER, hoist, worded_timing
from ..effects_players import counter_name
from ..node import Node, Unsupported, fixed, items, tag
from ..registry import ABILITY_FIELDS, EFFECTS, TARGETS, Reader, TargetReader
from ..target_counts import TargetCounts
from ..targets import target
from . import b1_damage_trigger as _  # noqa: F401  (registers `ParentTarget` first)
from . import b3_defender_waiver as _waiver  # noqa: F401  (registers `GenericEffect`)

DESTINATIONS = ("Battlefield", "Hand", "Exile")
DIES: re.Pattern[str] = re.compile(
    r"^(?:[A-Z][^.—]*? — )?When(?:ever)? (?:~|this \w+) (?:dies|is put into a graveyard "
    r"from the battlefield), ",
    re.IGNORECASE,
)
FROM_YOURS: re.Pattern[str] = re.compile(
    r"\b(?:return|put) (?:~|this card) from your graveyard\b", re.IGNORECASE
)
OWNERS: re.Pattern[str] = re.compile(
    r"\bunder (?:its|their) owners?'s? control\b|\bunder (?:its|their) owners' control\b"
)


# The words of the move itself, to the end of its sentence. Another clause's "tapped" or
# "under your control" says nothing about how this card enters.
MOVE: re.Pattern[str] = re.compile(
    r"\b(?:return|put)s?\b[^.]*?\b(?:to|onto) the battlefield\b[^.]*", re.IGNORECASE
)


def reject(detail: str, message: str) -> Unsupported:
    label = f"effect:ChangeZone.{detail}"
    return Unsupported(f"{label}: {message}", label)


def in_graveyard(value: object) -> bool:
    """Whether a `Typed` target, or every member of an `Or`, is a card in a graveyard."""
    if not isinstance(value, dict):
        return False
    if tag(value) == "Or":
        members = items(value.get("filters"))
        return bool(members) and all(in_graveyard(m) for m in members)
    return tag(value) == "Typed" and {"type": "InZone", "zone": "Graveyard"} in items(
        value.get("properties", [])
    )


def self_card(code: Node, build: Build) -> str:
    """The `Objects` of the card with the ability, which its `SelfRef` names."""
    chosen = Node(code.take("target"), "target")
    chosen.expect("type", "SelfRef", required=True)
    chosen.finish()
    if DIES.match(build.description):
        return "Objects::TriggeredOnIn(Zone::Graveyard)"
    if FROM_YOURS.search(build.description):
        build.in_graveyard = True
        return "this()"
    raise reject("target@SelfRef", "the text does not say where the card is")


def targeted_card(code: Node, build: Build) -> str:
    """The `Objects` of the targeted card in a graveyard, adding its target."""
    value = code.take("target")
    subject = target(value, build, build.scope.up_to)
    if subject.kind != "GraveyardCard" or not subject.spec:
        raise reject("target", "not a targeted card in a graveyard")
    build.subject = subject
    build.add_target(subject.spec)
    return subject.objects


def counters_of(code: Node, build: Build) -> str:
    """The `counters:` of a `PutOnto`, from "with a finality counter on it"."""
    pairs: list[str] = []
    for entry in items(code.take("enter_with_counters", [])):
        pair = items(entry)
        if len(pair) != 2 or "counter" not in build.description.lower():
            raise reject("enter_with_counters", "unsupported counters")
        pairs.append(f"({counter_name(pair[0])}, Amount::Fixed({fixed(pair[1])}))")
    return f"&[{', '.join(pairs)}]"


def onto_battlefield(code: Node, build: Build, objects: str, owned: bool) -> str:
    found = MOVE.search(build.description)
    if found is None:
        raise reject("destination", "the text does not say the move")
    text = found[0]
    tapped = code.take("enter_tapped", False)
    said_tapped = re.search(r"\btapped\b(?! and attacking)", text) is not None
    if type(tapped) is not bool or tapped != said_tapped:
        raise reject("enter_tapped", "the text and the flag disagree")
    under = code.take("enters_under")
    yours = re.search(r"\bunder your control\b", text) is not None
    if under not in (None, "You") or (under == "You") != yours:
        raise reject("enters_under", "differs from the text")
    if under is None and not owned and OWNERS.search(text) is None:
        raise reject("enters_under", "the text names no controller")
    counters = counters_of(code, build)
    if not tapped and under is None and counters == "&[]":
        return f"return_to_battlefield({objects})"
    build.uses.add("use vellum_card::PutOnto;")
    player = "Some(you())" if under else "None"
    return (
        f"put_onto_battlefield(&PutOnto {{ objects: {objects}, under: {player}, "
        f"tapped: {str(tapped).lower()}, linked: false, attacking: None, "
        f"counters: {counters}, changed: &[], attacking_if: None, counters_if: None }})"
    )


def out_of_graveyard(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.duration is not None or scope.all_players:
        raise reject("player_scope", "a duration or each player")
    origin = code.take("origin")
    if origin not in (None, "Graveyard"):
        raise reject("origin", f"unsupported value {origin!r}")
    for flag in (
        "owner_library",
        "enter_transformed",
        "enters_attacking",
        "under_your_control",
    ):
        code.expect(flag, False)
    destination = code.take("destination")
    value = code.fields.get("target")
    if tag(value) == "SelfRef":
        if scope.up_to:
            raise reject("target@SelfRef", "up to")
        objects, owned = self_card(code, build), True
    else:
        # "From your graveyard": every card there is yours.
        owned = re.search(r"\byour graveyard\b", build.description) is not None
        objects = targeted_card(code, build)
    build.moved = "exiled" if destination == "Exile" else "left"
    if destination == "Battlefield":
        return onto_battlefield(code, build, objects, owned)
    code.expect("enter_tapped", False)
    code.expect("enters_under", None)
    code.expect("enter_with_counters", [])
    if destination == "Hand":
        return f"return_to_hand({objects})"
    return f"exile({objects})"


def graveyard_move(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        origin = code.fields.get("origin")
        value = code.fields.get("target")
        if code.fields.get("destination") in DESTINATIONS and (
            (origin == "Graveyard" and (tag(value) == "SelfRef" or in_graveyard(value)))
            or (origin is None and in_graveyard(value))
        ):
            return out_of_graveyard(code, build)
        return previous(code, build)

    return read


def forward_result(value: object, build: Build, link: Link) -> None:
    """Notes that the links after this one name what it moves."""
    if value is False:
        return None
    if value is not True or link.effect != "ChangeZone":
        raise Unsupported(
            "ability.forward_result: only of a move",
            "ability.forward_result@effect",
        )
    build.forwarded = len(build.links) + 1
    return None


# The effects after a move that leave the moved object as what `those()` names.
KEEP: tuple[str, ...] = ("GenericEffect", "Pump", "PutCounter")
# What a delayed ability does to the object it carries, by Phase's effect and destination.
CARRIED_EFFECTS: dict[tuple[str, object], str] = {
    ("Sacrifice", None): "sacrifice(carried_objects_you_control())",
    ("Bounce", None): "return_to_hand(Objects::Carried)",
    ("ChangeZone", "Exile"): "exile(Objects::Carried)",
}


def after_move(build: Build) -> bool:
    """Whether the link being read still names what a `forward_result` move moved."""
    return (
        bool(build.forwarded)
        and len(build.links) >= build.forwarded
        and all(
            kind in KEEP and tag_ == "ParentTarget"
            for kind, tag_, _ in build.links[build.forwarded :]
        )
    )


def carried(value: object, build: Build) -> str | None:
    """The delayed ability's effect when all it does is act on the moved object ("Sacrifice
    it at the beginning of the next end step"), or None."""
    ability = Node(value, "CreateDelayedTrigger.effect")
    body = Node(ability.take("effect"), "CreateDelayedTrigger.effect.effect")
    kind = body.take("type")
    destination = body.take("destination")
    expression = CARRIED_EFFECTS.get((str(kind), destination))
    if expression is None or body.take("target") != {"type": "ParentTarget"}:
        return None
    if kind == "Sacrifice" and body.take("count") != {"type": "Fixed", "value": 1}:
        return None
    if kind == "ChangeZone":
        for flag in (
            "owner_library",
            "enter_transformed",
            "enter_tapped",
            "enters_attacking",
        ):
            body.expect(flag, False)
        body.expect("origin", None)
    if ability.take("kind") not in ("Spell", "Activated"):
        return None
    for key in ("cost", "sub_ability", "duration", "condition", "target_prompt"):
        ability.expect(key, None)
    for key in ("sorcery_speed", "optional_targeting", "optional", "forward_result"):
        ability.expect(key, False)
    ability.take("description")
    body.finish()
    ability.finish()
    return expression


def delayed_on_moved(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        # `uses_tracked_set` says the same as the `ParentTarget` that `carried` reads.
        if (
            not after_move(build)
            or type(code.fields.get("uses_tracked_set")) is not bool
        ):
            return previous(code, build)
        nested = code.fields.get("effect")
        expression = carried(nested, build)
        if expression is None:
            return previous(code, build)
        code.fields["uses_tracked_set"] = False
        timing = worded_timing(code, build)
        code.take("effect")
        if "Objects::" in expression:
            build.uses.add("use vellum_card::Objects;")
        delayed = hoist(timing, Ability("", (expression,), ()), build)
        index = delayed.removeprefix("delay(").removesuffix(")")
        assert index.startswith(PLACEHOLDER)
        return f"delay_with({index}, those())"

    return read


def lasting_grant(previous: Reader) -> Reader:
    """ "It gains haste" of a moved card: a sentence that states no duration lasts for good
    (CR 611.2a), which Phase writes as no duration at all."""

    def read(code: Node, build: Build) -> str:
        if (
            after_move(build)
            and code.fields.get("duration") is None
            and build.scope.duration is None
        ):
            code.fields["duration"] = "Permanent"
        return previous(code, build)

    return read


def forwarded_parent(previous: TargetReader) -> TargetReader:
    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        if after_move(build):
            return Target(objects="those()", kind="Permanent")
        return previous(node, build, up_to)

    return read


EFFECTS.readers["ChangeZone"] = graveyard_move(EFFECTS.reader("ChangeZone"))
ABILITY_FIELDS.register("forward_result", forward_result)
TARGETS.readers["ParentTarget"] = forwarded_parent(TARGETS.reader("ParentTarget"))
EFFECTS.readers["GenericEffect"] = lasting_grant(EFFECTS.reader("GenericEffect"))
EFFECTS.readers["CreateDelayedTrigger"] = delayed_on_moved(
    EFFECTS.reader("CreateDelayedTrigger")
)
