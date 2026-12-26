"""Quantities and conditions.

A Phase quantity is a `qty` node under `amount`, `count`, `value`, `inner`, `lhs` or `rhs`.
The readers here cover the quantities whose meaning depends on the ability around them
(the count of objects, X, "that many", the stat of the event's source). A reader that can
mean two different things rejects the node when the surrounding ability does not decide
between them, because the renderer prints "its" and "that many" the same either way and so
cannot catch a wrong choice.
"""

from __future__ import annotations

import re
from typing import cast

from .build import Build, Target
from .node import Json, Node, Unsupported, items, number, tag
from .registry import CONDITIONS, QUANTITIES, TARGETS, Reader
from .target_counts import TargetCounts
from .targets import all_of, filter_of, take_another

# Effects whose result a later "that many" reads: the cards drawn, discarded or milled, the
# life gained or lost, and the counters put or removed (the `Amount::ThatMany` rule).
COUNTING: frozenset[str] = frozenset(
    {
        "Draw",
        "Discard",
        "Mill",
        "GainLife",
        "LoseLife",
        "PutCounter",
        "RemoveCounter",
        "ChangeZone",
        "ChangeZoneAll",
    }
)
# Damage also reports a number, the damage dealt ("you gain life equal to the damage dealt
# this way").
DAMAGING: frozenset[str] = frozenset({"DealDamage", "DamageAll", "DamageEachPlayer"})
# Effects that reveal or move cards, so a later "that card's" or "those cards'" names them.
MOVING: frozenset[str] = frozenset(
    {
        "ChangeZone",
        "RevealTop",
        "RevealUntil",
        "RevealHand",
        "Dig",
        "Bounce",
    }
)
# Trigger modes whose event carries an amount: damage, life, or counters.
AMOUNT_EVENTS: frozenset[str] = frozenset(
    {"DamageDone", "DamageReceived", "CounterAdded", "LifeGained", "LifeLost"}
)
# Trigger modes whose event has an object ("that creature", "that spell").
OBJECT_EVENTS: frozenset[str] = frozenset(
    {
        "ChangesZone",
        "LeavesBattlefield",
        "Attacks",
        "BecomesBlocked",
        "SpellCast",
        "DamageDone",
        "DamageReceived",
        "CounterAdded",
        "Crews",
        "TurnFaceUp",
        "Taps",
        "Untaps",
        "EntersOrAttacks",
        "DamageDoneOnceByController",
    }
)
# Trigger modes whose event has no object, so "its power" is the source's own.
NO_OBJECT_EVENTS: frozenset[str] = frozenset({"Phase", "ChaosEnsues", "SetInMotion"})
PLAYER_SPECS: frozenset[str] = frozenset(
    {"TargetSpec::player()", "TargetSpec::opponent()"}
)
YOUR_GRAVEYARD: re.Pattern[str] = re.compile(
    r"\bcards? in your graveyard\b", re.IGNORECASE
)
YOUR_HAND: re.Pattern[str] = re.compile(
    r"\byour hand\b|\bcards? in hand\b", re.IGNORECASE
)
STATS = {
    "EventContextSourcePower": "Power",
    "EventContextSourceToughness": "Toughness",
    "EventContextSourceManaValue": "ManaValue",
}
PAID = {"Sacrifice": "Sacrifice", "Exile": "Exile"}


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def amount(value: object, build: Build) -> str:
    """The `Amount` expression of an amount field (`amount`, `count`, `value`, `inner`,
    `lhs`, `rhs`). A `Ref` node is unwrapped to its `qty`; any other node, such as
    `Fixed` or the wrappers `Offset`, `Multiply` and `HalfRounded`, is looked up by its
    own `type`."""
    node = Node(value, "amount")
    kind = node.take("type")
    if kind == "Ref":
        quantity = Node(node.take("qty"), "qty")
        node.finish()
        node = quantity
        kind = node.take("type")
    result = QUANTITIES.reader(kind)(node, build)
    node.finish()
    return result


def condition(value: object, build: Build) -> str:
    """The `Condition` expression of a `condition` node."""
    node = Node(value, "condition")
    result = CONDITIONS.reader(node.take("type"))(node, build)
    node.finish()
    return result


def fixed_amount(node: Node, build: Build) -> str:
    return f"Amount::Fixed({number(node.take('value'))})"


def cost_facts(value: object) -> tuple[list[str], bool]:
    """The `type` of every cost inside an activation cost, and whether any mana in it is {X}."""
    types: list[str] = []
    has_x = False

    def walk(node: object) -> None:
        nonlocal has_x
        if isinstance(node, dict):
            fields = cast(Json, node)
            kind = fields.get("type")
            if isinstance(kind, str):
                types.append(kind)
            # "Tap X untapped artifacts" and "Exile X cards" announce X too.
            announced = fields.get("requirement") == {"requirement": "announced_x"}
            if announced or (kind == "Exile" and fields.get("count") == "X"):
                has_x = True
            if "X" in items(fields.get("shards", [])):
                has_x = True
            for child in fields.values():
                walk(child)
        elif isinstance(node, list):
            for child in node:
                walk(child)

    walk(value)
    return types, has_x


def object_filter(value: object, build: Build, others: list[bool]) -> str:
    """The `Filter` of a counted object: a `Typed` filter, or an `Or` of them. `others`
    collects, for each `Typed` filter read, whether it said `Another`."""
    node = Node(value, "qty:ObjectCount.filter")
    kind = node.take("type")
    if kind == "Or":
        branches = items(node.take("filters"))
        node.finish()
        if len(branches) < 2:
            raise reject(node.field_kind("filters"), "expected alternatives")
        parts = ", ".join(object_filter(b, build, others) for b in branches)
        return f"Filter::AnyOf(&[{parts}])"
    if kind != "Typed":
        raise reject(f"qty:ObjectCount.filter:{kind}", "expected a typed filter")
    others.append(take_another(node))
    result = filter_of(node, build)
    node.finish()
    return result


IN_GRAVEYARD = "Filter::InZone(Zone::Graveyard)"


def filter_parts(filter_: str) -> list[str]:
    """The conditions of a `Filter::All`, or the filter itself."""
    opening = "Filter::All(&["
    if not (filter_.startswith(opening) and filter_.endswith("])")):
        return [filter_]
    parts: list[str] = []
    depth, start = 0, len(opening)
    inner = filter_[: -len("])")]
    for at in range(start, len(inner)):
        depth += (inner[at] in "([{") - (inner[at] in ")]}")
        if inner[at] == "," and depth == 0:
            parts.append(inner[start:at].strip())
            start = at + 1
    parts.append(inner[start:].strip())
    return [part for part in parts if part]


def objects_of(filter_: str) -> str:
    """The `Objects` that an amount counts: permanents, or the cards of graveyards where the
    filter says they are in one. `permanents` reads only the battlefield."""
    parts = filter_parts(filter_)
    if IN_GRAVEYARD not in parts:
        return f"permanents({filter_})"
    owners: list[str] = []
    rest: list[str] = []
    for part in parts:
        owner = re.fullmatch(r"Filter::(?:Whose|Owned)\(&(.+)\)", part)
        if owner:
            owners.append(owner[1])
        elif part != IN_GRAVEYARD:
            rest.append(part)
    kept = all_of(rest)
    if not owners:
        return f"Objects::All {{ zone: Zone::Graveyard, filter: {kept} }}"
    if len(set(owners)) != 1:
        raise reject("qty.filter", "cards of two owners")
    return f"cards_in(Zone::Graveyard, &{owners[0]}, {kept})"


def object_count(node: Node, build: Build) -> str:
    """`qty:ObjectCount`: "the number of [permanents]" or "for each [permanent]". "Each other
    creature" is `Objects::Other`. When only some alternatives of an `Or` say `Another`, the
    words are not certain, so it is rejected."""
    others: list[bool] = []
    objects = objects_of(object_filter(node.take("filter"), build, others))
    if any(others):
        if not all(others):
            raise reject("qty:ObjectCount.filter:Or", "Another on some alternatives")
        objects = f"Objects::Other(&{objects})"
    return f"Amount::Count(&{objects})"


def variable(node: Node, build: Build) -> str:
    """`qty:Variable` is X only when the spell's or ability's cost has {X}. Phase also
    uses `Variable` for any phrase it could not read ("twice the number of creatures you
    control", "where X is ..."), which is rejected."""
    name = node.take("name")
    if name != "X":
        raise reject("qty:Variable", f"unsupported variable {name!r}")
    text = build.description.lower()
    if "where x is" in text:
        raise reject("qty:Variable", "X is defined by the text")
    spell = build.is_spell and not build.trigger_mode and not build.cost_types
    # A permanent's own "when you cast this spell" and "when this enters" read the X it
    # was cast for.
    own_trigger = (
        build.has_x
        and tag(build.trigger_card) == "SelfRef"
        and (
            (build.trigger_mode == "SpellCast" and "cast this spell" in text)
            or (build.trigger_mode == "ChangesZone" and "enters" in text)
        )
    )
    if not (build.cost_has_x or own_trigger or (build.has_x and spell)):
        raise reject("qty:Variable", "the cost has no {X}")
    return "Amount::X"


def hand_size(node: Node, build: Build) -> str:
    """`qty:HandSize` with no player field is "your hand". One with a player field is
    another player's."""
    if "player" in node.fields:
        from .bridge.b14_aggregate import cards_of_player

        return cards_of_player(node, build, "Hand", "qty:HandSize")
    if not YOUR_HAND.search(build.description):
        raise reject("qty:HandSize", "the wording does not name your hand")
    return "Amount::Count(&hand_of(&Players::You))"


def graveyard_size(node: Node, build: Build) -> str:
    """`qty:GraveyardSize` with no player field is "cards in your graveyard". One with a
    player field is another player's."""
    if "player" in node.fields:
        # Bridge modules import this one, so it imports them as a translation runs.
        from .bridge.b14_aggregate import cards_of_player

        return cards_of_player(node, build, "Graveyard", "qty:GraveyardSize")
    if not YOUR_GRAVEYARD.search(build.description):
        raise reject("qty:GraveyardSize", "the wording does not name your graveyard")
    return "Amount::Count(&graveyard_of(&Players::You))"


def previous_amount(node: Node, build: Build) -> str:
    """`qty:PreviousEffectAmount`: "that many", what an instruction before reported.
    Phase also gives it for the damage or life of a trigger's own event, so with no
    instruction before it the amount is the event's. `build.chain` holds only the
    instructions before this one: `effects.effect` appends one after reading it."""
    if any(step in COUNTING | DAMAGING for step in build.chain):
        return "Amount::ThatMany"
    if not build.chain and build.trigger_mode in AMOUNT_EVENTS:
        return "Amount::Carried"
    raise reject("qty:PreviousEffectAmount", "the amount's source is not certain")


def event_amount(node: Node, build: Build) -> str:
    """`qty:EventContextAmount`. In a trigger whose event carries an amount (damage, life
    or counters) with no instruction before it, the amount is the event's. After an
    instruction that reports a count it is that count."""
    counted = [kind for kind in build.chain if kind in COUNTING]
    if build.chain and counted:
        return "Amount::ThatMany"
    if not build.chain and build.trigger_mode in AMOUNT_EVENTS:
        return "Amount::Carried"
    raise reject("qty:EventContextAmount", "the amount's source is not certain")


def object_targets(build: Build, *, pending_counts: bool = True) -> list[int]:
    """The `SpecIx` of each target that is an object, counting the target of the effect
    being read, which `effects.targeted` has not added yet, unless `pending_counts` is
    false."""
    specs = list(build.targets)
    pending = build.subject
    if (
        pending_counts
        and pending is not None
        and pending.spec
        and pending.spec not in specs
    ):
        specs.append(pending.spec)
    if "TargetSpec::any_target()" in specs:
        raise reject("qty:EventContextSource", "a target may be a player or an object")
    return [ix for ix, spec in enumerate(specs) if spec not in PLAYER_SPECS]


def source_object(name: str, build: Build) -> str:
    """The `Objects` that `qty:EventContextSource*` names, from the first rule that
    applies. More than one applying is rejected, since Phase gives no way to tell them
    apart."""
    kind = f"qty:{name}"
    candidates: list[str] = []
    paid = [PAID[t] for t in build.cost_types if t in PAID]
    if paid:
        if len(set(paid)) != 1 or len(paid) != 1:
            raise reject(kind, "the cost takes several objects")
        candidates.append(f"Objects::Paid(CostAction::{paid[0]})")
    if any(step in MOVING for step in build.chain):
        candidates.append("Objects::Those")
    mode = build.trigger_mode
    if mode and mode not in OBJECT_EVENTS and mode not in NO_OBJECT_EVENTS:
        raise reject(kind, f"unknown trigger event {mode!r}")
    # With a paid cost ("Sacrifice this creature: It deals damage equal to its power to
    # target creature"), the effect's own target is the recipient, not the stat's source.
    targets = object_targets(build, pending_counts=not paid)
    if mode in OBJECT_EVENTS:
        candidates.append("Objects::TriggeredOn")
        if targets:
            raise reject(kind, "a target and a trigger object both apply")
    elif len(targets) == 1:
        build.uses.add("use vellum_card::SpecIx;")
        candidates.append(f"Objects::Target(SpecIx::new({targets[0]}))")
    elif len(targets) > 1:
        raise reject(kind, "several targets apply")
    if len(candidates) > 1:
        raise reject(kind, "several sources apply")
    if candidates:
        return candidates[0]
    if build.is_spell and not mode and not build.cost_types:
        # A spell has no "its" of its own: Phase dropped the object the Oracle text names.
        raise reject(kind, "a spell names no object for its stat")
    return "Objects::This"


def source_stat(name: str, stat: str) -> Reader:
    def read(node: Node, build: Build) -> str:
        return f"Amount::{stat}({source_object(name, build)})"

    return read


def scoped_stat(name: str, stat: str) -> Reader:
    """Phase now says which object supplied the stat. Check that the
    instruction actually has that object before borrowing the old reader."""

    def read(node: Node, build: Build) -> str:
        scope = node.take("scope")
        subject = source_object(name, build)
        if (
            (
                scope == {"type": "CostPaidObject"}
                and subject.startswith("Objects::Paid(")
            )
            or (scope == {"type": "Target"} and subject.startswith("Objects::Target("))
            or (scope == {"type": "Source"} and subject == "Objects::This")
            or (scope == {"type": "EventSource"} and subject == "Objects::TriggeredOn")
        ):
            return f"Amount::{stat}({subject})"
        raise reject(
            f"qty:{name}.scope", "the instruction does not identify that object"
        )

    return read


def tracked_size(node: Node, build: Build) -> str:
    """`qty:TrackedSetSize`: how many objects the instruction before took or revealed."""
    if not any(step in MOVING for step in build.chain):
        raise reject("qty:TrackedSetSize", "no earlier instruction made a set")
    return "Amount::Count(&those())"


def tracked_set(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    """`target:TrackedSet`: "those cards", the objects an earlier instruction took."""
    if not any(step in MOVING for step in build.chain):
        raise reject("target:TrackedSet", "no earlier instruction made a set")
    node.take("id")
    return Target(objects="those()")


def did(node: Node, build: Build) -> str:
    """`condition:IfYouDo`: the instruction before did what it says."""
    return "Condition::Did"


QUANTITIES.register("Fixed", fixed_amount)
QUANTITIES.register("ObjectCount", object_count)
QUANTITIES.register("Variable", variable)
QUANTITIES.register("HandSize", hand_size)
QUANTITIES.register("GraveyardSize", graveyard_size)
QUANTITIES.register("PreviousEffectAmount", previous_amount)
QUANTITIES.register("TrackedSetSize", tracked_size)
for _key, _stat in STATS.items():
    QUANTITIES.register(_key, source_stat(_key, _stat))
for _name, _stat in (
    ("Power", "Power"),
    ("Toughness", "Toughness"),
    ("ObjectManaValue", "ManaValue"),
):
    QUANTITIES.register(_name, scoped_stat(_name, _stat))
TARGETS.register("TrackedSet", tracked_set)
CONDITIONS.register("IfYouDo", did)
__all__ = ["amount", "condition", "cost_facts", "event_amount"]
