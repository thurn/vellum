"""Amounts taken from an object or from an earlier instruction.

- `DivideRounded`: "half ..., rounded up" is `Amount::Half`, and "for every five ..." is
  `Amount::DividedBy`.
- `CostXPaid`: the X paid for the spell, or for the permanent when it entered.
- `FilteredTrackedSetSize`: "[card]s milled this way". All that the instruction before did
  is `Amount::ThatMany`; a narrower kind of card is counted among `those()`.
- The stat of an object an earlier instruction named: "that spell's mana value", "that
  card's", "the sacrificed creature's", and "It deals damage equal to its power to
  another target creature" after an instruction on the first target.
- A computed count on a sacrifice, on bolster and on colorless mana, and a mana value
  limit that is itself an amount.

Each is read only where one object fits the words.
"""

from __future__ import annotations

import re
from typing import cast

from ... import render_diff
from .. import effects_players
from ..amounts import amount, object_targets
from ..build import Build
from ..node import Json, Node, Unsupported, items, tag
from ..registry import EFFECTS, PROPERTIES, QUANTITIES, Reader
from ..targets import filter_of
from . import b1_stat_filter as _stat_filter
from . import (
    b1_signed_pt,
    b8_triggering_source,
    b9_leading_target,
    b10_bolster,
    b11_scoped_stat,
    b13_amounts,
    b13_later,
    b13_multi,
    b13_zone,
)

# The imports above register the readers that this module wraps.
_REGISTERED: tuple[object, ...] = (
    effects_players,
    b1_signed_pt,
    _stat_filter,
    b8_triggering_source,
    b10_bolster,
    b11_scoped_stat,
    b13_amounts,
    b13_zone,
)

ROUNDING: re.Pattern[str] = re.compile(r"\bround(?:ed)? (up|down)\b", re.I)
HALF: re.Pattern[str] = re.compile(r"\bhalf\b", re.I)
EVERY: dict[int, str] = {3: "three", 4: "four", 5: "five", 7: "seven", 10: "ten"}
# Each cause of "this way", with the instructions that do it and the words for it.
CAUSES: dict[str, tuple[frozenset[str], str]] = {
    "Destroyed": (frozenset({"Destroy", "DestroyAll"}), "destroyed"),
    "Milled": (frozenset({"Mill"}), "milled"),
    "Discarded": (frozenset({"Discard", "DiscardCard"}), "discarded"),
    "Exiled": (frozenset({"ChangeZone", "ChangeZoneAll"}), "exiled"),
}
# "That spell's mana value": what an earlier instruction named.
THAT: re.Pattern[str] = re.compile(
    r"\b(?:its|that (?:spell|creature|artifact|enchantment|permanent|card)'s) "
    r"(?:mana value|power|toughness)\b|\bthe card's mana value\b|\b(?:power|mana value) of that "
    r"(?:spell|creature|card)\b|\bequal to that (?:spell|creature|card)'s\b",
    re.I,
)
ON_A_TARGET: frozenset[str] = frozenset({"Counter", "Destroy", "Bounce", "Exile"})
REVEALS: frozenset[str] = frozenset({"RevealTop", "Discard"})
ITS_POWER: re.Pattern[str] = re.compile(
    r"(?:\bit|\bthat creature) deals damage equal to its power to "
    r"(?:up to one )?(?P<another>another |other )?(?:other )?target (?P<rest>[^.]*)",
    re.I,
)
OF_TARGET: re.Pattern[str] = re.compile(
    r"\bequal to (?:the power of target creature(?P<yours> you control)?|"
    r"target creature's power)(?=\.|$)",
    re.I,
)


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def words(build: Build) -> str:
    """The ability's Oracle text without its reminder text."""
    text = str(build.noted.get(b13_later.TEXT, "")) or build.description
    return render_diff.strip_reminder_text(text, render_diff.Context(()))


def divide(node: Node, build: Build) -> str:
    kind = "qty:DivideRounded"
    divisor = node.take("divisor")
    rounding = node.take("rounding")
    text = words(build)
    directions = {found.lower() for found in ROUNDING.findall(text)}
    inner = amount(node.take("inner"), build)
    if divisor == 2:
        if rounding not in ("Up", "Down") or directions != {str(rounding).lower()}:
            raise reject(f"{kind}.rounding", "Oracle rounding differs or is ambiguous")
        if not HALF.search(text):
            raise reject(f"{kind}.divisor", "the text does not say half")
        up = "true" if rounding == "Up" else "false"
        return f"Amount::Half {{ of: &{inner}, round_up: {up} }}"
    if type(divisor) is not int or divisor not in EVERY or rounding != "Down":
        raise reject(f"{kind}.divisor", f"unsupported divisor {divisor!r}")
    if not re.search(rf"\bfor every (?:{divisor}|{EVERY[divisor]})\b", text, re.I):
        raise reject(f"{kind}.divisor", "the text does not say for every")
    return f"Amount::DividedBy {{ of: &{inner}, by: {divisor} }}"


def paid_x(node: Node, build: Build) -> str:
    """The X of the spell, or of the permanent's spell as it entered."""
    mode = build.trigger_mode
    entering = mode in ("ChangesZone", "SpellCast") and tag(build.trigger_card) == (
        "SelfRef"
    )
    spell = build.is_spell and not mode and not build.cost_types
    if not (build.has_x and (entering or spell)):
        raise reject("qty:CostXPaid", "not the X of this spell")
    return "Amount::X"


def previous_link(build: Build) -> tuple[str, Json] | None:
    """The type and effect of the instruction before the one being read."""
    chain = build.noted.get(b13_later.CHAIN)
    index = len(build.links)
    if not isinstance(chain, list) or not 0 < index < len(cast(list[object], chain)):
        return None
    kind, effect, _ = b13_later.parts(cast(list[object], chain)[index - 1])
    return (kind, effect) if kind == build.links[-1][0] else None


def covers(counted: Json, moved: Json) -> bool:
    """Whether the counted filter accepts everything the `moved` filter does."""
    wanted = counted.get("type_filters")
    properties = items(counted.get("properties") or [])
    if tag(counted) != "Typed" or any(
        prop not in items(moved.get("properties") or []) for prop in properties
    ):
        return False
    return wanted == ["Permanent"] or wanted == moved.get("type_filters")


def how_many(cause: object) -> str:
    """The count of everything the instruction before took. A destroy's own count is of
    cards, which is two for a mutated or melded creature, so it is not read."""
    if cause == "Destroyed":
        return "Amount::DestroyedThisWay"
    return "Amount::ThatMany"


def this_way(node: Node, build: Build) -> str:
    kind = "qty:FilteredTrackedSetSize"
    cause = node.take("caused_by")
    if cause is None and node.take("destination") == "Graveyard":
        # "[cards] put into their graveyard this way" of a mill.
        cause = "Milled"
    raw = node.take("filter")
    if cause not in CAUSES:
        raise reject(f"{kind}.caused_by", f"unsupported cause {cause!r}")
    instructions, verb = CAUSES[cause]
    previous = build.links[-1][0] if build.links else ""
    if previous not in instructions:
        raise reject(f"{kind}.caused_by", "the instruction before did not do it")
    said = (f"{verb} this way", f"were {verb}", "into their graveyard this way")
    if not any(each in words(build) for each in said):
        raise reject(f"{kind}.wording", "the text does not say this way")
    counted = dict(cast(Json, raw))
    controller = counted.pop("controller", None)
    link = previous_link(build)
    moved = link[1].get("target") if link else None
    if tag(moved) in ("Typed", "Or"):
        entry = dict(cast(Json, moved))
        if entry.get("controller") is not None and controller is not None:
            raise reject(f"{kind}.filter", "both name a controller")
        if covers(counted, entry):
            if controller is None:
                return how_many(cause)
            if controller == "You":
                return "Amount::ThoseOf(Players::You)"
        raise reject(f"{kind}.filter", "narrower than what was destroyed or exiled")
    if controller is not None or cause not in ("Milled", "Discarded"):
        raise reject(f"{kind}.filter", "the cards cannot be told apart")
    typed = Node(counted, kind)
    typed.expect("type", "Typed", required=True)
    filtered = filter_of(typed, build)
    typed.finish()
    return f"Amount::Count(&Objects::Matching(&Objects::Those, {filtered}))"


def that_object(build: Build) -> str | None:
    """The one object an earlier instruction of this ability named, for "that spell's
    mana value" and the like."""
    text = words(build)
    if not THAT.search(text):
        return None
    # A cost that takes another object gives the words a second meaning.
    costs = build.cost_types
    if any(cost in ("Exile", "Discard") for cost in costs) or (
        "Sacrifice" in costs and "SelfRef" not in costs
    ):
        return None
    card = build.trigger_card
    if build.trigger_mode and tag(card) not in (None, "SelfRef"):
        return None
    if not build.links:
        # "Target creature gets +0/+X, where X is its mana value": the target being read.
        pending = object_targets(build)
        leading = re.match(r"(?:[^:]*: )?(?:put [^.]* on )?target ", text, re.I)
        return "target()" if len(pending) == 1 and leading else None
    targets = object_targets(build, pending_counts=False)
    steps = [link[0] for link in build.links]
    if targets:
        same = all(step in ON_A_TARGET for step in steps)
        one = len(build.targets) == 1 and object_targets(build) == targets
        return "target()" if same and one else None
    if steps[-1] == "Sacrifice":
        return "Objects::Sacrificed"
    revealed = steps[-1] in REVEALS or steps[-2:] == ["RevealTop", "ChangeZone"]
    return "those()" if revealed else None


def referred_stat(name: str, older: Reader) -> Reader:
    def read(node: Node, build: Build) -> str:
        scope = node.fields.get("scope")
        fields = dict(node.fields)
        try:
            return older(node, build)
        except Unsupported:
            if tag(scope) not in (
                "EventSource",
                "Demonstrative",
                "Anaphoric",
                "Target",
                "Recipient",
            ):
                raise
            targeted = of_target(name, build) if tag(scope) == "Target" else None
            found = targeted or that_object(build)
            if found is None:
                raise
            fields.pop("scope")
            node.fields.clear()
            node.fields.update(fields)
            return f"Amount::{name}({found})"

    return read


def of_target(name: str, build: Build) -> str | None:
    """ "Draw cards equal to the power of target creature you control": the target that
    only the amount names."""
    found = OF_TARGET.search(words(build))
    if name != "Power" or build.targets or found is None:
        return None
    spec = "TargetSpec::creature()"
    if found["yours"]:
        spec = (
            "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
            "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))"
        )
    build.add_target(spec)
    return "target()"


def bite(older: Reader) -> Reader:
    """ "It deals damage equal to its power to target creature you don't control", after
    an instruction on the ability's first target."""

    def read(code: Node, build: Build) -> str:
        source = code.fields.get("damage_source")
        value = code.fields.get("amount")
        text = words(build)
        found = ITS_POWER.search(text)
        quantity = cast(Json, value).get("qty") if tag(value) == "Ref" else None
        if (
            source != "Target"
            or found is None
            or len(build.targets) != 1
            or build.trigger_mode
            or not build.links
            or build.links[-1][1] not in ("Typed", "ParentTarget", "")
            or tag(quantity) != "Power"
            or tag(cast(Json, quantity).get("scope"))
            not in ("Anaphoric", "Demonstrative", "Target")
            or len(re.findall(r"\btarget\b", text, re.I)) != 2
            or not build.targets[0].startswith(
                ("TargetSpec::creature", "TargetSpec::one")
            )
        ):
            return older(code, build)
        code.take("damage_source")
        code.take("amount")
        recipient, distinct = b9_leading_target.take_distinct(code.take("target"))
        # A later link's "another" is usually already off the recipient: the ability
        # reader writes it as `.distinct()` itself.
        if distinct and not found["another"]:
            raise reject("effect:DealDamage.target", '"another" differs from the text')
        read_ = b9_leading_target.target(recipient, build)
        if not read_.spec or read_.kind != "Permanent":
            raise reject(
                "effect:DealDamage.damage_source@player",
                "a recipient that is not a permanent",
            )
        b9_leading_target.controlled(found["rest"], read_.spec)
        build.add_target(read_.spec + (".distinct()" if distinct else ""))
        # `nth_target(0)`, since `compose` renames `target()` in a later instruction to
        # the target that instruction adds.
        return (
            "damage_from(nth_target(0), &Recipients::Permanents(target()), "
            "Amount::Power(nth_target(0)))"
        )

    return read


def first_argument(call: str) -> tuple[str, str]:
    """The first argument of a call's argument list, and the rest."""
    depth = 0
    for at, letter in enumerate(call):
        depth += letter in "([{"
        depth -= letter in ")]}"
        if letter == "," and depth == 0:
            return call[:at], call[at + 1 :].strip()
    raise reject("effect:Sacrifice.count", "no players and filter")


def computed(value: object) -> bool:
    return tag(value) in ("Ref", "DivideRounded")


def sacrifice_count(older: Reader) -> Reader:
    """ "Sacrifice that many permanents": `Effect::SacrificeChosen` of the amount."""

    def read(code: Node, build: Build) -> str:
        value = code.fields.get("count")
        if not computed(value) or tag(code.fields.get("target")) != "Typed":
            return older(code, build)
        count = amount(code.take("count"), build)
        chosen = cast(Json, code.fields["target"])
        if chosen.get("controller") == "You" and not build.scope.all_players:
            # "Sacrifice all creatures you control": you sacrifice, so only your own.
            code.fields["target"] = {**chosen, "controller": None}
        code.fields["count"] = {"type": "Fixed", "value": 1}
        result = older(code, build)
        found = re.fullmatch(r"sacrifice_chosen\((.*), 1\)", result)
        if found is None:
            raise reject("effect:Sacrifice.count", "a computed count of this shape")
        player, filtered = first_argument(found[1])
        return (
            f"Effect::SacrificeChosen {{ player: {player}, filter: {filtered}, "
            f"count: {count}, distinct_types: Types::NONE, other: false }}"
        )

    return read


def bolster_count(older: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if not computed(code.fields.get("count")):
            return older(code, build)
        scope = build.scope
        if scope.duration is not None or scope.all_players:
            raise reject("effect:Bolster.scope", "unsupported scope")
        if not re.search(r"\bbolster X\b", words(build), re.I):
            raise reject("effect:Bolster.wording", "the text does not say you bolster")
        count = amount(code.take("count"), build)
        return (
            "Effect::Keyword(&KeywordEffect::Bolster "
            f"{{ player: you(), count: {count} }})"
        )

    return read


def colorless_mana(older: Reader) -> Reader:
    """ "Add {C} for each artifact ...", as an effect: `add_mana_of_kind` of the amount."""

    def read(code: Node, build: Build) -> str:
        produced = code.fields.get("produced")
        if (
            tag(produced) != "Colorless"
            or not computed(cast(Json, produced).get("count"))
            or build.scope.duration is not None
            or build.scope.all_players
        ):
            return older(code, build)
        node = Node(code.take("produced"), "Mana.produced")
        node.take("type")
        count = amount(node.take("count"), build)
        node.finish()
        return f"add_mana_of_kind(you(), ManaColor::Colorless, {count})"

    return read


def mana_value_limit(older: Reader) -> Reader:
    """ "With mana value less than or equal to the number of Vampires you control"."""

    def read(node: Node, build: Build) -> str:
        value = node.fields.get("value")
        quantity = cast(Json, value).get("qty") if tag(value) == "Ref" else None
        if quantity is None or tag(quantity) == "Variable":
            return older(node, build)
        said = r"\bless than or equal to\b|\bmana value X or less\b[^.]*\bwhere X is\b"
        if not re.search(said, words(build), re.I):
            raise reject("properties:CmcLE@wording", "another comparison")
        # Phase writes "that damage" (Broodcaller Scourge) as the source's mana value.
        if tag(quantity) == "EventContextSourceManaValue" and not re.search(
            r"\b(?:less than or equal to|where X is)\b[^.,]*\bmana value\b",
            words(build),
            re.I,
        ):
            raise reject("properties:CmcLE@target-amount", "not a mana value")
        before = list(build.targets)
        limit = amount(node.take("value"), build)
        if build.targets != before:
            raise reject("properties:CmcLE@target-amount", "the limit adds a target")
        return (
            "Filter::stat(Stat::ManaValue, Comparison::AtMost, "
            f"StatValue::Amount(&{limit}))"
        )

    return read


def their_life(older: Reader) -> Reader:
    """ "That player loses half their life": the life of the player who loses it."""

    def read(node: Node, build: Build) -> str:
        subject = build.subject
        if node.fields.get("player") == {"type": "Controller"} and re.search(
            r"\blose half your life\b", words(build), re.I
        ):
            node.take("player")
            return "Amount::Life(Players::You)"
        if (
            node.fields.get("player") != {"type": "ScopedPlayer"}
            or subject is None
            or not subject.players
            or not re.search(r"\bloses half their life\b", words(build), re.I)
        ):
            return older(node, build)
        node.take("player")
        return f"Amount::Life({subject.players})"

    return read


def one_graveyard_card(older: Reader) -> Reader:
    """A targeted card returned from a graveyard under a mana value limit that is an
    amount, which only the reader of several targeted cards otherwise takes."""

    def read(code: Node, build: Build) -> str:
        chosen = code.fields.get("target")
        limited = tag(chosen) == "Typed" and any(
            tag(prop) in ("Cmc", "CmcLE")
            and tag(cast(Json, prop).get("value")) == "Ref"
            for prop in items(cast(Json, chosen).get("properties") or [])
        )
        if code.fields.get("origin") == "Graveyard" and limited:
            return b13_multi.from_graveyards(code, build)
        return older(code, build)

    return read


QUANTITIES.register("DivideRounded", divide)
QUANTITIES.register("CostXPaid", paid_x)
QUANTITIES.register("FilteredTrackedSetSize", this_way)
for _name, _stat in (
    ("Power", "Power"),
    ("Toughness", "Toughness"),
    ("ObjectManaValue", "ManaValue"),
):
    QUANTITIES.readers[_name] = referred_stat(_stat, QUANTITIES.reader(_name))
QUANTITIES.readers["LifeTotal"] = their_life(QUANTITIES.reader("LifeTotal"))
for _kind, _wrap in (
    ("DealDamage", bite),
    ("Sacrifice", sacrifice_count),
    ("Bolster", bolster_count),
    ("Mana", colorless_mana),
    ("ChangeZone", one_graveyard_card),
):
    EFFECTS.readers[_kind] = _wrap(EFFECTS.reader(_kind))
PROPERTIES.readers["CmcLE"] = mana_value_limit(PROPERTIES.reader("CmcLE"))
