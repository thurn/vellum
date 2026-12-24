"""Effects, keyed by Phase's effect `type`."""

from __future__ import annotations

import re

from .amounts import amount
from .build import Build, Scope, Target, put_onto
from .costs import mana_cost
from .node import Node, Unsupported, fixed, node_kind, tag
from .registry import (
    DURATIONS,
    EFFECT_CHOICES,
    EFFECTS,
    PLAYER_SCOPES,
    TARGET_SETS,
    Reader,
    Registry,
    duration_key,
)
from .target_counts import TargetCounts
from .targets import target

__all__ = ["EFFECTS", "Reader", "Registry", "effect"]

PLAYER_COUNTS = {
    "Draw": ("draw", "count"),
    "GainLife": ("gain_life", "amount"),
    "LoseLife": ("lose_life", "amount"),
}
# The field of `Effect::<kind>` that holds the player.
EFFECT_FIELDS: dict[str, str] = {kind: "player" for kind in PLAYER_COUNTS}
OBJECT_EFFECTS = {
    "Bounce": "return_to_hand",
    "Destroy": "destroy",
    "Counter": "counter",
    "Regenerate": "regenerate",
    "PhaseOut": "phase_out",
}


def effect(
    code: Node,
    build: Build,
    duration: object,
    up_to: TargetCounts | None = None,
    keyword: str = "",
    *,
    all_players: str | None = None,
) -> str:
    """The `Effect` expression of an effect node. A reader of a targeted effect adds the
    target's TargetSpec to `build`."""
    kind = code.take("type")
    if not isinstance(kind, str):
        raise Unsupported(f"effect.type: unsupported value {kind!r}")
    distribute = up_to.distribute if up_to is not None else None
    if distribute is not None and kind not in ("DealDamage", "PutCounter"):
        raise Unsupported(
            f"ability.distribute: unsupported on {kind}", f"distribute:{kind}"
        )
    # Counts the reader never sees: its target is read as one, then counted.
    several = None
    if up_to is not None and distribute is None and up_to.stated:
        if kind in TARGET_SETS:
            several, up_to = up_to, None
        elif up_to.most != 1 or up_to.least:
            TARGET_SETS.reader(kind)
    before = len(build.targets)
    build.scope = Scope(duration, up_to, keyword, all_players, several is not None)
    build.consumer = kind
    chosen: Reader | None = None
    for choose in EFFECT_CHOICES:
        chosen = choose(kind, code, build) or chosen
    reader = chosen or EFFECTS.reader(kind)
    target_tag = tag(code.fields.get("target")) or ""
    destination = code.fields.get("destination")
    if all_players:
        result = PLAYER_SCOPES.reader(kind).read(code, build, reader)
    else:
        result = reader(code, build)
    code.finish()
    if several is not None:
        TARGET_SETS.reader(kind)(build, before, several)
    build.chain.append(kind)
    build.links.append(
        (kind, target_tag, destination if isinstance(destination, str) else "")
    )
    build.subject = None
    return result


def affected(code: Node, build: Build, kind: str) -> Target:
    """The players or objects an effect acts on, for the readers of this module."""
    scope = build.scope
    if scope.all_players:
        code.expect("target", None)
        result = Target(players=scope.all_players)
    else:
        result = target(code.take("target"), build, scope.up_to)
    build.subject = result
    if kind not in ("Pump", "ChangeZone") and scope.duration is not None:
        raise Unsupported(f"ability.duration: unsupported on {kind}")
    return result


def unsupported(kind: str) -> Unsupported:
    return Unsupported(f"effect.type: unsupported {kind} with this target or duration")


def targeted(build: Build, subject: Target, expression: str) -> str:
    if subject.spec:
        build.add_target(subject.spec)
    return expression


# "This creature dies" or "Gandalf dies": Phase's `valid_card` says that the subject is the card
# itself, and the text may use the first word of its name.
OWN_DEATH: re.Pattern[str] = re.compile(
    r"(?!.*\bor\b).+ (?:dies|is put into a graveyard from the battlefield)"
)


def moved_objects(subject: Target, build: Build) -> str:
    """The objects a move acts on. In "when this creature dies, return it to its owner's
    hand" they are the card in the graveyard, a new object (CR 400.7) that `this()` no longer
    names."""
    if subject.objects != "this()" or build.trigger_mode != "ChangesZone":
        return subject.objects
    # Imported here: the bridge modules import this one.
    from .bridge.b8_triggering_source import LATER, OPENING

    found = OPENING.match(build.description)
    if (
        build.trigger_card == {"type": "SelfRef"}
        and found is not None
        and OWN_DEATH.fullmatch(found["condition"])
        and not LATER.search(found["effect"])
    ):
        return "Objects::TriggeredOnIn(Zone::Graveyard)"
    return subject.objects


def monstrosity(code: Node, build: Build) -> str:
    # Monstrosity acts on the permanent with the ability, which no target names.
    if build.scope.duration is not None or build.scope.all_players:
        raise Unsupported("effect.type: unsupported Monstrosity with this duration")
    code.expect("target", None)
    return f"monstrosity({fixed(code.take('count'))})"


def proliferate(code: Node, build: Build) -> str:
    # Phase's `Proliferate` has no fields: the controller chooses what to proliferate.
    if build.scope.duration is not None or build.scope.all_players:
        raise Unsupported("effect.type: unsupported Proliferate with this scope")
    return "Effect::Proliferate"


def player_count(kind: str) -> Reader:
    builder: str = PLAYER_COUNTS[kind][0]
    field: str = PLAYER_COUNTS[kind][1]

    def read(code: Node, build: Build) -> str:
        subject = affected(code, build, kind)
        if not subject.players:
            raise unsupported(kind)
        if kind in ("GainLife", "LoseLife") and not (
            subject.spec or build.scope.all_players
        ):
            code.expect("player", "controller")
        count = code.take(field)
        if tag(count) == "Fixed":
            expression = f"{builder}({subject.players}, {fixed(count)})"
        else:
            expression = (
                f"Effect::{kind} {{ {EFFECT_FIELDS[kind]}: {subject.players}, "
                f"{field}: {amount(count, build)} }}"
            )
        return targeted(build, subject, expression)

    return read


def object_effect(kind: str, builder_name: str = "") -> Reader:
    """The reader of a one-target action, built by `builder_name` or `OBJECT_EFFECTS`."""

    def read(code: Node, build: Build) -> str:
        is_self_ref = code.fields.get("target") == {"type": "SelfRef"}
        subject = affected(code, build, kind)
        if not subject.objects:
            raise unsupported(kind)
        builder = builder_name or OBJECT_EFFECTS[kind]
        if kind == "Destroy":
            no_regeneration = code.take("cant_regenerate", False)
            if type(no_regeneration) is not bool:
                raise Unsupported("effect.cant_regenerate: expected a boolean")
            if no_regeneration:
                builder = "destroy_without_regeneration"
        if kind == "Counter":
            if subject.kind != "Spell":
                raise Unsupported("effect.target: expected a spell")
            code.expect("source_static", None)
            unless = code.take("unless_payment")
            if unless is not None:
                return targeted(
                    build, subject, unless_its_controller_pays(unless, subject, build)
                )
        if kind == "Bounce":
            code.expect("destination", None)
            if (
                is_self_ref
                and not build.scope.all_players
                and "return this card from your graveyard to your hand"
                in build.description.lower()
            ):
                build.in_graveyard = True
        if kind in ("Destroy", "Bounce", "Counter") and subject.spec:
            # The object has left the battlefield (or the stack), so a later link that
            # names it reads its last known information (CR 608.2h).
            build.moved = "left"
        objects = moved_objects(subject, build) if kind == "Bounce" else subject.objects
        return targeted(build, subject, f"{builder}({objects})")

    return read


def unless_its_controller_pays(value: object, subject: Target, build: Build) -> str:
    """ "Counter target spell unless its controller pays {N}": a fixed mana cost. A cost that
    depends on a quantity, or a payer other than the spell's controller, is not read."""
    if not re.search(r"\bunless its controller pays \{", build.description):
        raise Unsupported(
            "effect.unless_payment: the text does not name the spell's controller",
            "effect.unless_payment",
        )
    cost = Node(value, "unless_payment")
    cost.expect("type", "Fixed", required=True)
    mana = mana_cost(cost.take("cost"))
    cost.finish()
    return f"unless_its_controller_pays(&counter({subject.objects}), {mana})"


def deal_damage(code: Node, build: Build) -> str:
    subject = affected(code, build, "DealDamage")
    if not (subject.spec or subject.kind == "Parent"):
        raise unsupported("DealDamage")
    # The recipient of damage is never the creature whose power sizes it, so an amount
    # that reads "its power" must not take the recipient as its target.
    build.subject = None
    count = code.take("amount")
    if tag(count) != "Fixed":
        return deal_dynamic(subject, count, build)
    amount = fixed(count)
    if subject.kind in ("Any", "PermanentOrPlayer"):
        result = f"deal_damage_to_any_target({amount})"
    elif subject.players:
        result = f"deal_damage_to({subject.players}, {amount})"
    elif subject.kind in ("Permanent", "Parent"):
        result = (
            f"Effect::DealDamage {{ to: Recipients::Permanents({subject.objects}), "
            f"amount: Amount::Fixed({amount}) }}"
        )
    else:
        raise Unsupported("effect.target: expected a damage recipient")
    return targeted(build, subject, result)


def deal_dynamic(subject: Target, count: object, build: Build) -> str:
    """Damage of a computed amount to a player or a permanent."""
    size = amount(count, build)
    if subject.kind in ("Any", "PermanentOrPlayer"):
        recipients = "Recipients::target(SpecIx::new(0))"
        build.uses.add("use vellum_card::SpecIx;")
    elif subject.players:
        recipients = f"Recipients::Players({subject.players})"
    elif subject.kind in ("Permanent", "Parent"):
        recipients = f"Recipients::Permanents({subject.objects})"
    else:
        raise Unsupported("effect.target: expected a damage recipient")
    return targeted(
        build, subject, f"Effect::DealDamage {{ to: {recipients}, amount: {size} }}"
    )


def pump(code: Node, build: Build) -> str:
    subject = affected(code, build, "Pump")
    duration = build.scope.duration
    if not subject.objects or duration_key(duration) not in DURATIONS:
        raise unsupported("Pump")
    power = fixed(code.take("power"), -128, 127)
    toughness = fixed(code.take("toughness"), -128, 127)
    modifications = f"Modification::ModifyPt({power}, {toughness})"
    if build.scope.keyword:
        modifications += f", Modification::AddKeywords(Keywords::{build.scope.keyword})"
    until = DURATIONS.reader(duration_key(duration))(duration, build)
    return targeted(
        build, subject, f"modify({subject.objects}, &[{modifications}], {until})"
    )


def put_counter(code: Node, build: Build) -> str:
    subject = affected(code, build, "PutCounter")
    if not subject.objects:
        raise unsupported("PutCounter")
    counter_kind = code.take("counter_type")
    if counter_kind not in ("P1P1", "M1M1"):
        raise Unsupported(f"effect.counter_type: unsupported value {counter_kind!r}")
    counter = "PlusOne" if counter_kind == "P1P1" else "MinusOne"
    count = code.take("count")
    if isinstance(count, dict) and count.get("type") == "Fixed":
        expression = (
            f"add_counters({subject.objects}, CounterKind::{counter}, {fixed(count)})"
        )
    else:
        expression = (
            f"Effect::AddCounters {{ objects: {subject.objects}, "
            f"kind: CounterKind::{counter}, count: {amount(count, build)} }}"
        )
    return targeted(build, subject, expression)


def change_zone(code: Node, build: Build) -> str:
    if code.fields.get("origin") == "Hand":
        # Imported here because `effects_zones` imports this module.
        from .effects_zones import from_hand

        return from_hand(code, build)
    subject = affected(code, build, "ChangeZone")
    if not subject.objects:
        raise unsupported("ChangeZone")
    duration = build.scope.duration
    origin = code.take("origin")
    if origin not in (None, "Battlefield"):
        raise Unsupported(
            f"effect.origin: unsupported value {origin!r}", code.field_kind("origin")
        )
    for flag in (
        "owner_library",
        "enter_transformed",
        "enter_tapped",
        "enters_attacking",
    ):
        code.expect(flag, False)
    under_yours = code.take("under_your_control", False)
    destination = code.take("destination")
    if destination == "Battlefield" and subject.objects == "those()":
        return return_exiled(under_yours, build)
    if under_yours is not False:
        raise Unsupported(
            "effect.under_your_control: unsupported here",
            code.field_kind("under_your_control"),
        )
    if subject.spec and destination != "Battlefield":
        # CR 400.7: it is a new object after the move, so a later link names it by
        # `those()` (a flicker) or by last known information.
        build.moved = "exiled" if destination == "Exile" else "left"
    if duration is None and destination == "Hand":
        return targeted(
            build, subject, f"return_to_hand({moved_objects(subject, build)})"
        )
    if destination == "Exile" and duration == "UntilHostLeavesPlay":
        return targeted(build, subject, f"exile_until_this_leaves({subject.objects})")
    if destination == "Exile" and duration is None:
        return targeted(build, subject, f"exile({moved_objects(subject, build)})")
    raise Unsupported(
        f"effect.destination: unsupported {destination!r} with duration {duration!r}"
    )


def return_exiled(under_yours: object, build: Build) -> str:
    """ "Exile target creature, then return that card to the battlefield [under your
    control]": the card the earlier link exiled, which is a new object (CR 400.7) that
    `those()` names."""
    said = bool(re.search(r"\bunder your control\b", build.description))
    if type(under_yours) is not bool or under_yours != said:
        raise Unsupported(
            "effect.under_your_control: differs from the text",
            "effect:ChangeZone.under_your_control",
        )
    # The hand-written flicker uses `put_onto_battlefield`: only that effect renders as
    # one sentence, "Exile target creature, then return it to the battlefield".
    return put_onto(build, "those()", "you()" if under_yours else "")


def end_of_turn(value: object, build: Build) -> str:
    return "Duration::EndOfTurn"


for _kind in PLAYER_COUNTS:
    EFFECTS.register(_kind, player_count(_kind))
for _kind in OBJECT_EFFECTS:
    EFFECTS.register(_kind, object_effect(_kind))
for _kind, _reader in (
    ("DealDamage", deal_damage),
    ("Pump", pump),
    ("PutCounter", put_counter),
    ("ChangeZone", change_zone),
    ("Monstrosity", monstrosity),
    ("Proliferate", proliferate),
):
    EFFECTS.register(_kind, _reader)
DURATIONS.register("UntilEndOfTurn", end_of_turn)
