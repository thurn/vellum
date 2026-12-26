"""Player, damage, counter, mana and control effects, registered into `effects.EFFECTS`.

This is the second half of the effect readers. `effects.py` reads the effects of one
object or one player with a fixed amount; this module widens those readers and adds the
effects that act on every permanent or every player:

- `Draw`, `GainLife` and `LoseLife` take any amount `amounts.amount` can read.
- `DealDamage` takes any amount, and a target that is a player, a permanent or either.
- `PutCounter` takes every kind of counter that `CounterKind` names.
- `DamageAll`, `DamageEachPlayer`, `PumpAll`, `DestroyAll`, `PutCounterAll`,
  `ChangeZoneAll` and `GainControl`.
- `Mana`, an effect that adds mana outside a mana ability ("Add {R}{R}." on a spell).

Each reader consumes every field it is given. A shape it does not read raises
`Unsupported` with a node kind, and nothing here guesses. `Token`, `Monstrosity`, and the
tapped, attacking and attached forms of `Token` are read elsewhere (the bridge modules).
This module must be imported before `bridge`, whose modules wrap the readers it
registers.
"""

from __future__ import annotations

import re

from .amounts import amount
from .build import ANY_RECIPIENT, Build, Target
from .effects import PLAYER_COUNTS, affected, targeted, unsupported
from .node import COLORS, Node, Unsupported, color_list, fixed, items, tag
from .registry import DURATIONS, EFFECTS, Reader, duration_key
from .targets import filter_of, take_another, target

# Wording that says a control change ends, which Phase may leave out of `duration`.
ENDS: re.Pattern[str] = re.compile(
    r"\buntil\b|\bfor as long as\b|\bthis turn\b|\bend of (?:the )?turn\b", re.I
)
# "[Player] gains control of ...": the verb of someone other than the controller, whom
# Phase's `GainControl` node does not name ("the player to your right gains control").
OTHER_PLAYER: re.Pattern[str] = re.compile(r"\bgains control\b", re.I)
FIELDS = {"Draw": "count", "GainLife": "amount", "LoseLife": "amount"}


def reject(kind: str, detail: str, message: str = "unsupported value") -> Unsupported:
    label = f"effect:{kind}.{detail}"
    return Unsupported(f"{label}: {message}", label)


def is_fixed(value: object) -> bool:
    return tag(value) == "Fixed"


def counted(
    code: Node, build: Build, subject: Target, field: str, value: object = None
) -> str:
    """The `Amount` of `field` (or of `value`, already taken), which must not add a target
    that renumbers the subject's."""
    before = len(build.targets)
    result = amount(code.take(field) if value is None else value, build)
    if subject.spec and len(build.targets) != before:
        raise reject(code.path, field, "an amount that adds a target")
    return result


def player_amount(kind: str, fallback: Reader) -> Reader:
    """`Draw`, `GainLife` or `LoseLife` with a variable amount, as `Effect::Kind { .. }`."""
    field: str = FIELDS[kind]
    stat: str = "count" if kind == "Draw" else "amount"

    def read(code: Node, build: Build) -> str:
        if build.scope.distribute is not None or is_fixed(code.fields.get(field)):
            return fallback(code, build)
        subject = affected(code, build, kind)
        if not subject.players:
            raise unsupported(kind)
        # Phase names the player of a life change only when it is not the controller.
        if kind != "Draw" and not (subject.spec or build.scope.all_players):
            code.expect("player", "controller")
        count = counted(code, build, subject, field)
        return targeted(
            build,
            subject,
            f"Effect::{kind} {{ player: {subject.players}, {stat}: {count} }}",
        )

    return read


def recipients(subject: Target, build: Build) -> str:
    """The `Recipients` of damage to what `subject` names, adding its target."""
    # "Target player or planeswalker" is one target that is either, as "any target" is.
    if subject.kind in ANY_RECIPIENT:
        index = build.add_target(subject.spec)
        build.uses.add("use vellum_card::SpecIx;")
        return f"Recipients::target(SpecIx::new({index}))"
    if subject.players:
        recipient = f"Recipients::Players({subject.players})"
    elif subject.kind == "Permanent":
        recipient = f"Recipients::Permanents({subject.objects})"
    else:
        raise Unsupported("effect.target: expected a damage recipient")
    if subject.spec:
        # `target()` and `target_player()` read the ability's first target.
        if build.targets:
            raise reject("DealDamage", "target", "a second target")
        build.add_target(subject.spec)
    return recipient


def deal_damage(fallback: Reader) -> Reader:
    """`DealDamage` with an amount that is not a number."""

    def read(code: Node, build: Build) -> str:
        if build.scope.distribute is not None or is_fixed(code.fields.get("amount")):
            return fallback(code, build)
        subject = affected(code, build, "DealDamage")
        if not subject.spec:
            raise unsupported("DealDamage")
        count = counted(code, build, subject, "amount")
        return f"Effect::DealDamage {{ to: {recipients(subject, build)}, amount: {count} }}"

    return read


# What the description must say about who receives the damage. Phase writes `Any` for
# "target artifact creature" and "target player or planeswalker" too, and `Controller`
# for "you or this creature", so the node's `target` alone proves nothing.
PREVENT_TO: dict[str, re.Pattern[str]] = {
    "Any": re.compile(
        r"\bPrevent the next \d+ damage that would be dealt to any target this turn(?:\.|$)",
        re.I,
    ),
    "Typed": re.compile(
        r"\bPrevent the next \d+ damage that would be dealt to target creature this turn(?:\.|$)",
        re.I,
    ),
    "Controller": re.compile(
        r"\bPrevent the next \d+ damage that would be dealt to you this turn(?:\.|$)",
        re.I,
    ),
}


def prevent_damage(code: Node, build: Build) -> str:
    """ "Prevent the next [n] damage that would be dealt to [any target, target creature or
    you] this turn" as `prevent_next_damage`. Phase drops the damage side and the source
    filters, so every shape the description does not spell out is rejected."""
    scope = build.scope
    # The prevention lasts this turn whether or not Phase writes the duration.
    if (
        scope.all_players
        or scope.distribute is not None
        or scope.duration not in (None, "UntilEndOfTurn")
    ):
        raise reject("PreventDamage", "scope", "an ability scope")
    amount_node = code.take("amount")
    if not (
        isinstance(amount_node, dict)
        and set(amount_node) == {"Next"}
        and isinstance(amount_node["Next"], int)
        and 1 <= amount_node["Next"] <= 255
    ):
        raise Unsupported("effect:PreventDamage@amount", "effect:PreventDamage@amount")
    if code.take("scope") != "AllDamage":
        raise Unsupported("effect:PreventDamage@scope", "effect:PreventDamage@scope")
    raw = code.fields.get("target")
    name = tag(raw)
    if name is None or name not in PREVENT_TO:
        label = "effect:PreventDamage@target"
        raise Unsupported(f"{label}: unsupported", label)
    shape = ""
    if name == "Typed":
        node = Node(raw, "PreventDamage.target")
        filters = node.fields
        shape = (
            ""
            if filters.get("type_filters") == ["Creature"]
            and filters.get("controller") is None
            and not filters.get("properties")
            else "target"
        )
    if shape or not PREVENT_TO[name].search(build.description):
        label = f"effect:PreventDamage@{shape or 'target'}"
        raise Unsupported(f"{label}: unsupported", label)
    # `affected` rejects a duration on most effects, and this one has just checked it.
    subject = (
        affected(code, build, "PreventDamage")
        if scope.duration is None
        else (target(code.take("target"), build, scope.up_to))
    )
    if subject.players:
        to = f"Recipients::Players({subject.players})"
    elif subject.spec:
        to = recipients(subject, build)
    else:
        raise unsupported("PreventDamage")
    return f"prevent_next_damage({to}, {amount_node['Next']})"


def counter_name(value: object) -> str:
    """The `CounterKind` variant of Phase's `counter_type`."""
    # The bridge module is imported when a translation runs, as it imports this package.
    from .bridge.b7_amounts_refs import counter_variants

    if (
        isinstance(value, str)
        and value.isupper()
        and value.lower() in counter_variants()
    ):
        value = value.lower()
    if not isinstance(value, str) or value not in counter_variants():
        raise reject("PutCounter", "counter_type", f"unsupported value {value!r}")
    return f"CounterKind::{counter_variants()[value]}"


def put_counter(code: Node, build: Build) -> str:
    subject = affected(code, build, "PutCounter")
    if not subject.objects:
        raise unsupported("PutCounter")
    kind = counter_name(code.take("counter_type"))
    count = code.take("count")
    if is_fixed(count):
        expression = f"add_counters({subject.objects}, {kind}, {fixed(count)})"
    else:
        expression = (
            f"Effect::AddCounters {{ objects: {subject.objects}, "
            f"kind: {kind}, count: {counted(code, build, subject, 'count', count)} }}"
        )
    return targeted(build, subject, expression)


def permanents_of(code: Node, build: Build, kind: str) -> tuple[str, str]:
    """The TargetSpec (empty unless targeted) and `Objects` of the `target` of an effect
    on every permanent that matches, or on the one object a pronoun names."""
    if build.scope.all_players:
        raise reject(kind, "player_scope")
    raw = code.take("target")
    if tag(raw) == "Typed":
        node = Node(raw, f"{kind}.target")
        node.take("type")
        # A `Typed` filter with no type is "each player's" or "each permanent they
        # control" in Phase's own words, which no reader here tells apart.
        if not items(node.fields.get("type_filters")):
            raise reject(kind, "target.type_filters", "no type")
        other = take_another(node)
        # Phase drops an exception after "other" ("all other permanents except for lands
        # and tokens"), so the Oracle text is checked for the words it dropped.
        if other and re.search(r"\bexcept\b", build.description):
            raise reject(kind, "target.properties", "Another with an exception")
        filters = filter_of(node, build)
        node.finish()
        objects = f"permanents({filters})"
        return "", f"Objects::Other(&{objects})" if other else objects
    subject = target(raw, build)
    if not subject.objects:
        raise reject(kind, "target", "expected objects")
    return subject.spec, subject.objects


def damage_all(code: Node, build: Build) -> str:
    if build.scope.duration is not None:
        raise unsupported("DamageAll")
    spec, objects = permanents_of(code, build, "DamageAll")
    if spec:
        raise reject("DamageAll", "target", "a targeted object")
    count = amount(code.take("amount"), build)
    players = player_filter(code.take("player_filter"), "DamageAll")
    to = (
        f"Recipients::Both({players}, {objects})"
        if players
        else (f"Recipients::Permanents({objects})")
    )
    return f"Effect::DealDamage {{ to: {to}, amount: {count} }}"


def player_filter(value: object, kind: str) -> str:
    """The `Players` a `player_filter` names, or "" when the effect has none."""
    if value is None:
        return ""
    node = Node(value, f"{kind}.player_filter")
    name = node.take("type")
    node.finish()
    if name == "Opponent":
        return "each_opponent()"
    if name == "All":
        return "each_player()"
    raise reject(kind, "player_filter", f"unsupported value {name!r}")


def damage_each_player(code: Node, build: Build) -> str:
    if build.scope.duration is not None or build.scope.all_players:
        raise unsupported("DamageEachPlayer")
    count = amount(code.take("amount"), build)
    players = player_filter(code.take("player_filter"), "DamageEachPlayer")
    if not players:
        raise reject("DamageEachPlayer", "player_filter", "missing")
    return (
        f"Effect::DealDamage {{ to: Recipients::Players({players}), amount: {count} }}"
    )


def pump_all(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.keyword or scope.up_to:
        raise reject("PumpAll", "keyword")
    key = duration_key(scope.duration)
    if key not in DURATIONS:
        raise unsupported("PumpAll")
    spec, objects = permanents_of(code, build, "PumpAll")
    stats = []
    for field in ("power", "toughness"):
        try:
            stats.append(fixed(code.take(field), -128, 127))
        except Unsupported as error:
            raise reject("PumpAll", field, str(error)) from error
    until = DURATIONS.reader(key)(scope.duration, build)
    effect = (
        f"modify({objects}, &[Modification::ModifyPt({stats[0]}, {stats[1]})], {until})"
    )
    if spec:
        build.add_target(spec)
    return effect


def destroy_all(code: Node, build: Build) -> str:
    if build.scope.duration is not None:
        raise unsupported("DestroyAll")
    spec, objects = permanents_of(code, build, "DestroyAll")
    no_regeneration = code.take("cant_regenerate", False)
    if type(no_regeneration) is not bool:
        raise reject("DestroyAll", "cant_regenerate", "expected a boolean")
    if spec:
        build.add_target(spec)
    builder = "destroy_without_regeneration" if no_regeneration else "destroy"
    return f"{builder}({objects})"


def untap_all(code: Node, build: Build) -> str:
    """ "Untap all creatures you control": `Effect::Untap` of every permanent the filter
    matches. Phase's `UntapAll` has no target to choose."""
    if build.scope.duration is not None:
        raise unsupported("UntapAll")
    spec, objects = permanents_of(code, build, "UntapAll")
    if spec:
        raise reject("UntapAll", "target", "a targeted object")
    return f"Effect::Untap({objects})"


def put_counter_all(code: Node, build: Build) -> str:
    """ "Put a +1/+1 counter on each creature you control": `add_counters` over every
    permanent the filter matches. Phase's `PutCounterAll` has no target to choose."""
    if build.scope.duration is not None:
        raise unsupported("PutCounterAll")
    spec, objects = permanents_of(code, build, "PutCounterAll")
    if spec:
        raise reject("PutCounterAll", "target", "a targeted object")
    kind = counter_name(code.take("counter_type"))
    count = code.take("count")
    if is_fixed(count):
        return f"add_counters({objects}, {kind}, {fixed(count)})"
    return (
        f"Effect::AddCounters {{ objects: {objects}, kind: {kind}, "
        f"count: {amount(count, build)} }}"
    )


# The only `target` of an "exile all graveyards" move: every card in every graveyard.
EVERY_GRAVEYARD_CARD: dict[str, object] = {
    "type": "Typed",
    "type_filters": ["Card"],
    "controller": None,
    "properties": [{"type": "InZone", "zone": "Graveyard"}],
}
# Battlefield destinations of "[verb] all [permanents]", as their builders.
BATTLEFIELD_MOVES: dict[str, str] = {
    "Hand": "return_to_hand",
    "Graveyard": "put_into_graveyard",
}


def change_zone_all(code: Node, build: Build) -> str:
    """`ChangeZoneAll` from the battlefield to exile, hand or graveyard ("Exile all
    creatures"), until the source leaves ("until it leaves the battlefield"), and "Exile
    all graveyards". Moves out of other zones, and of a tracked set or what the source
    exiled, are left to the readers that know those sets."""
    origin = code.take("origin")
    destination = code.take("destination")
    duration = build.scope.duration
    if origin == "Graveyard":
        if destination != "Exile" or duration is not None or build.scope.all_players:
            raise reject("ChangeZoneAll", "destination", f"{origin}->{destination}")
        if code.take("target") != EVERY_GRAVEYARD_CARD:
            raise reject("ChangeZoneAll", "target", "not every graveyard")
        return "exile(Objects::All { zone: Zone::Graveyard, filter: Filter::Any })"
    if origin not in (None, "Battlefield"):
        raise reject("ChangeZoneAll", "origin", f"unsupported value {origin!r}")
    spec, objects = permanents_of(code, build, "ChangeZoneAll")
    if spec:
        raise reject("ChangeZoneAll", "target", "a targeted object")
    if destination == "Exile" and duration is None:
        return f"exile({objects})"
    if destination == "Exile" and duration == "UntilHostLeavesPlay":
        return f"exile_until_this_leaves({objects})"
    if duration is None and destination in BATTLEFIELD_MOVES:
        return f"{BATTLEFIELD_MOVES[destination]}({objects})"
    raise reject(
        "ChangeZoneAll", "destination", f"{destination!r} with duration {duration!r}"
    )


def gain_control(code: Node, build: Build) -> str:
    """`Modification::Control` makes the ability's controller control the objects, so
    this is the only player that can gain control."""
    scope = build.scope
    if scope.all_players:
        raise reject("GainControl", "player_scope")
    if OTHER_PLAYER.search(build.description):
        raise reject("GainControl", "player", "someone other than the controller")
    subject = target(code.take("target"), build, scope.up_to)
    if not subject.objects:
        raise unsupported("GainControl")
    if scope.duration is None:
        # Phase may leave a duration out of the node and keep it in the text.
        if ENDS.search(build.description):
            raise reject("GainControl", "duration", "the text names one")
        until = "Duration::Indefinite"
    else:
        key = duration_key(scope.duration)
        if key not in DURATIONS:
            raise unsupported("GainControl")
        until = DURATIONS.reader(key)(scope.duration, build)
    return targeted(
        build,
        subject,
        f"modify({subject.objects}, &[Modification::Control], {until})",
    )


def mana(code: Node, build: Build) -> str:
    """ "Add [mana]." as an effect, for the controller: one color, colorless or one
    mana of any one color. `add_mana` is for mana abilities only: outside one the check
    refuses it (`Malformed::AddMana`), so a fixed kind is `add_mana_of_kind`."""
    if build.scope.duration is not None or build.scope.all_players:
        raise unsupported("Mana")
    produced = Node(code.take("produced"), "Mana.produced")
    kind = produced.take("type")
    raw = produced.take("count") if kind != "Fixed" else None
    # `add_mana_of_one_color` takes an `Amount`; colorless mana is counted by a `Term`, which
    # an effect cannot hold, so a colorless `Ref` is rejected.
    count = fixed(raw, 1, 255) if kind == "Colorless" else 0
    if kind == "Fixed":
        colors = color_list(produced.take("colors"))
        names = {color for color in colors if isinstance(color, str)}
        if len(names) != 1:
            raise reject("Mana", "produced.colors", "expected one color")
        color = next(iter(names))
        if color not in COLORS or any(not isinstance(c, str) for c in colors):
            raise reject("Mana", "produced.colors", f"unsupported {color!r}")
        result = (
            f"add_mana_of_kind(you(), ManaColor::{color}, Amount::Fixed({len(colors)}))"
        )
    elif kind == "Colorless":
        result = (
            f"add_mana_of_kind(you(), ManaColor::Colorless, Amount::Fixed({count}))"
        )
    elif kind == "AnyOneColor":
        options = color_list(produced.take("color_options"))
        if sorted(map(str, options)) != sorted(c for c in COLORS if c != "Colorless"):
            raise reject("Mana", "produced.color_options", "not all five colors")
        result = f"add_mana_of_one_color(you(), {amount(raw, build)})"
    else:
        label = f"effect:Mana.produced:{kind}"
        raise Unsupported(f"{label}: unsupported", label)
    produced.finish()
    return result


for _kind in FIELDS:
    EFFECTS.readers[_kind] = player_amount(_kind, EFFECTS.reader(_kind))
EFFECTS.readers["DealDamage"] = deal_damage(EFFECTS.reader("DealDamage"))
EFFECTS.readers["PutCounter"] = put_counter
for _kind, _reader in (
    ("DamageAll", damage_all),
    ("DamageEachPlayer", damage_each_player),
    ("PumpAll", pump_all),
    ("DestroyAll", destroy_all),
    ("UntapAll", untap_all),
    ("PutCounterAll", put_counter_all),
    ("ChangeZoneAll", change_zone_all),
    ("GainControl", gain_control),
    ("Mana", mana),
    ("PreventDamage", prevent_damage),
):
    EFFECTS.register(_kind, _reader)
assert set(FIELDS) <= set(PLAYER_COUNTS)
