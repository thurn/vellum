"""The damage triggers that `b1_damage_trigger` and `b8_damage_received` refuse, and the
damage changes whose source `b3_damage_replacement` refuses.

Source-side triggers (`DamageDone`), read only when the trigger's opening says exactly the
recipient that the node names:

- "deals damage to you" is `Trigger::deals_damage_to(source, Players::You, combat)`, once
  for each source. The trigger's object is the source, so "it", "that creature" and "its
  controller" name the source and its controller, never the player who was dealt damage.
- "a creature you control deals combat damage", with no recipient, is
  `Trigger::deals_in_all(source, dealing)`: once for all the damage one source deals at one
  time.
- "deals damage to a Dinosaur", "to a planeswalker" and "to a creature" from a filtered
  source are `DealtTo::Permanent(filter)`. The damaged permanent is "that creature".
- A source that is one of several kinds ("an instant or sorcery spell you control", "this
  creature or another Tyranid you control") is one `Subject`.

`DamageReceived` with a `valid_target` of any player beside its `valid_card` carries the
target of its effect there, which the effect reads for itself, so the trigger drops it.

Damage changes (`change`): "If a Giant source you control would deal damage to a permanent
or player, it deals double that damage to that permanent or player instead." The source and
the recipient are each written in the words the node says, and the whole sentence is
compared with the Oracle text.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import dataclass
from typing import TypeAlias, TypeVar, cast

from ..build import Ability, Build, Target
from ..node import Json, Node, Unsupported, node_kind, tag
from ..registry import (
    CONTROLLERS,
    REPLACEMENTS,
    TARGETS,
    TRIGGERS,
    ControllerReader,
    TargetReader,
    TriggerReader,
)
from ..target_counts import TargetCounts
from ..targets import filter_of
from ..trigger_events import finish, subject

# Imported for their registrations, which the readers here wrap.
from . import b3_damage_replacement as _, b8_damage_received as _  # noqa: F401
from .b13_controllers import THEY_CONTROL, carried
from .b1_damage_trigger import CONSTANTS, CREATURE, DEALING

OPENING: re.Pattern[str] = re.compile(
    r"^(?:When|Whenever) (?P<subject>(?:(?! deals? ).)+?) deals? (?P<kind>combat |noncombat )?"
    r"damage(?P<rest>(?: to [^,]+?)??)(?P<limit> for the first time each turn)?, "
)
OPPONENT_WORDS = (" to an opponent", " to one of your opponents")
SELF: Json = {"type": "SelfRef"}


def spell_of(kind: str) -> Json:
    """Phase's filter of "an instant spell you control", or of another card type."""
    found: Json = {"type": "Typed", "controller": "You"}
    found["type_filters"] = [kind]
    found["properties"] = []
    return found


T = TypeVar("T")
TriggerMaybe: TypeAlias = Callable[[Node, Build], "list[Ability] | None"]


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"trigger.DamageDone: {why}", kind)


@dataclass(frozen=True)
class Opening:
    """The words of a source-side damage trigger's opening."""

    subject: str
    kind: str
    rest: str
    limit: bool


def opening(description: str) -> Opening | None:
    found = OPENING.match(description)
    if found is None:
        return None
    return Opening(
        found["subject"],
        found["kind"] or "",
        found["rest"] or "",
        found["limit"] is not None,
    )


def permanent_words(value: object) -> str | None:
    """ "a creature", "a planeswalker", "a Goblin or Orc": the words of a recipient filter
    that names permanents by one type, one subtype or either of two subtypes."""
    node = cast(Json, value)
    if (
        tag(value) != "Typed"
        or node.get("controller") is not None
        or node.get("properties")
    ):
        return None
    filters = node.get("type_filters")
    if not isinstance(filters, list) or len(filters) != 1:
        return None
    only = cast(object, filters[0])
    if only in ("Creature", "Planeswalker"):
        return f"a {str(only).lower()}"
    if not isinstance(only, dict):
        return None
    entry = cast(Json, only)
    listed = entry.get("AnyOf", [entry])
    if not isinstance(listed, list):
        return None
    names = [cast(Json, one).get("Subtype") for one in cast(list[object], listed)]
    if not all(isinstance(name, str) for name in names) or len(names) > 2:
        return None
    article = "an" if str(names[0])[0] in "AEIOU" else "a"
    return f"{article} {' or '.join(str(name) for name in names)}"


def source(value: object, build: Build) -> str:
    """The `Subject` of the source that deals the damage."""
    if tag(value) == "Or":
        branches = cast(Json, value).get("filters")
        spells = [spell_of("Instant"), spell_of("Sorcery")]
        if branches == [SELF, *spells]:
            either = [filter_of(Node(b, "valid_source"), build) for b in spells]
            return f"Subject::ThisOr(Filter::AnyOf(&[{', '.join(either)}]))"
    types = value.get("type_filters") if isinstance(value, dict) else None
    if isinstance(types, list) and "Permanent" in types:
        # The filter would accept a spell too, which is no permanent.
        raise reject("DamageDone.valid_source:Permanent", "a permanent as the source")
    if tag(value) not in ("SelfRef", "AttachedTo", "Typed", "Or"):
        raise reject(
            f"DamageDone.valid_source:{tag(value) or 'null'}",
            "a source the reader cannot say",
        )
    return subject(value, build).removeprefix("vellum_card::")


def filtered(who: str) -> bool:
    return who.startswith(("Subject::A(", "Subject::Another(", "Subject::ThisOr("))


def read_trigger(node: Node, build: Build) -> list[Ability] | None:
    """The trigger, or None for a shape that the other reader's refusal describes."""
    said = opening(build.description)
    if said is None:
        return None
    target = node.fields.get("valid_target")
    words = permanent_words(target)
    effects_own = target == {"type": "Player"} and said.rest == ""
    if effects_own and re.search(r", .*\btarget player\b", build.description):
        to = "DealtTo::Anything"
    elif target is None and said.rest == "":
        to = "DealtTo::Anything"
    elif target == {"type": "Controller"} and said.rest == " to you":
        to = "you"
    elif target == {"type": "Player"} and said.rest == " to a player":
        to = "DealtTo::Player"
    elif (
        target
        == {
            "type": "Typed",
            "type_filters": [],
            "controller": "Opponent",
            "properties": [],
        }
        and said.rest in OPPONENT_WORDS
    ):
        to = "opponent"
    elif words is not None and said.rest == f" to {words}":
        to = "permanent"
    else:
        return None
    if said.limit and not build.trigger_once:
        return None
    node.expect("valid_card", None)
    node.expect("trigger_zones", ["Battlefield"])
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("secondary", False)
    node.expect("batched", False)
    who = source(node.take("valid_source"), build)
    damage_kind = node.take("damage_kind")
    if damage_kind not in DEALING:
        raise reject("DamageDone.damage_kind", "unsupported damage kind")
    dealing, expected = DEALING[str(damage_kind)]
    if expected != said.kind:
        raise reject("DamageDone.wording", "wording that differs from the damage kind")
    node.take("valid_target")
    if to == "you":
        if dealing == "Noncombat":
            raise reject("DamageDone.damage_kind", "noncombat damage to you")
        combat = "true" if dealing == "Combat" else "false"
        trigger = f"Trigger::deals_damage_to({who}, Players::You, {combat})"
    elif to == "DealtTo::Anything":
        if not filtered(who) and not effects_own:
            return None
        trigger = f"Trigger::deals_in_all({who}, Dealing::{dealing})"
    else:
        whose = "Players::EachOpponent" if to == "opponent" else ""
        if to == "opponent":
            to = "DealtTo::Player"
        elif to == "permanent":
            if target_is_creature(said.rest):
                to = CREATURE
            else:
                chosen = filter_of(Node(target, "valid_target"), build)
                to = f"DealtTo::Permanent(&const {{ {chosen} }})"
        trigger = f"Trigger::deals_damage({who}, Dealing::{dealing}, {to})"
        constant = CONSTANTS.get((dealing, to, whose))
        if constant is not None and who == "Subject::This":
            trigger = f"Trigger::{constant}"
        elif whose:
            trigger = f"{trigger}.whose({whose})"
    for name in ("Dealing", "DealtTo", "Subject"):
        if f"{name}::" in trigger:
            build.uses.add(f"use vellum_card::{name};")
    head = trigger if trigger.startswith("Trigger::") else f"const {{ {trigger} }}"
    return finish(node, build, f"Ability::triggered(&{head})")


def target_is_creature(rest: str) -> bool:
    return rest == " to a creature"


def retry(
    node: Node, build: Build, previous: Callable[[], T], mine: Callable[[], T | None]
) -> T:
    """`previous()`, and for a shape that it refuses `mine()` on the same node and the
    build as it was. When `mine` takes the shape for none of its own, the first refusal
    stands."""
    fields, mark, uses = dict(node.fields), build.mark(), set(build.uses)
    targets, subject_read = list(build.targets), build.subject
    carried = build.carried_targets
    try:
        return previous()
    except Unsupported as error:
        # `triggers.abilities` reads an optional trigger again without the mark, and the
        # earlier reader may take it then.
        if error.node_kind.endswith(".optional"):
            raise
        build.rollback(mark, uses)
        build.targets[:] = targets
        build.subject = subject_read
        build.carried_targets = carried
        node.fields = dict(fields)
        found = mine()
        if found is None:
            raise error
        return found


def either(previous: TriggerReader, mine: TriggerMaybe) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        return retry(
            node, build, lambda: previous(node, build), lambda: mine(node, build)
        )

    return read


def received(previous: TriggerReader) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        if (
            node.fields.get("valid_card") is not None
            and node.fields.get("valid_target") == {"type": "Player"}
            and re.search(r", .*\btarget\b", build.description)
        ):
            node.take("valid_target")
        return previous(node, build)

    return read


def named_object(build: Build) -> str | None:
    """What the pronoun of a trigger read here names: "source" for the source that dealt the
    damage, "damaged" for the permanent it damaged, or None."""
    said = opening(build.description)
    if (
        said is None
        or build.trigger_mode != "DamageDone"
        or build.links
        or build.targets
    ):
        return None
    if said.rest == " to you":
        return "source"
    own = said.subject in ("~", "this creature", "equipped creature")
    if said.rest == "" and not own:
        return "source"
    if said.rest.startswith((" to a ", " to an ")):
        if said.rest not in (" to a player", " to an opponent"):
            return "damaged"
    return None


def pronoun(previous: TargetReader, *kinds: str) -> TargetReader:
    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        if not up_to and named_object(build) in kinds:
            return Target(objects="that_card()", kind="Parent")
        return previous(node, build, up_to)

    return read


def controller(previous: TargetReader) -> TargetReader:
    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        if not up_to and named_object(build) == "source":
            return Target(players="controller_of(that_card())", kind="Parent")
        return previous(node, build, up_to)

    return read


# Words before "that player" that bring in a player it could mean instead.
OTHER_PLAYER: re.Pattern[str] = re.compile(
    r"\btarget (?:player|opponent)\b|\bany target\b|\beach (?:other )?player\b"
    r"|\beach opponent\b|\bcontroller\b|\bowner\b"
)
TO_A_PLAYER: tuple[str, ...] = (" to a player", *OPPONENT_WORDS)


def damaged_player(build: Build) -> bool:
    """Whether "that player" of the effect is the player the trigger's source damaged."""
    said = opening(build.description)
    if (
        said is None
        or build.trigger_mode != "DamageDone"
        or said.rest not in TO_A_PLAYER
    ):
        return False
    effect = build.description.partition(said.rest + ", ")[2]
    return not OTHER_PLAYER.search(effect) and not build.targets


def that_player(previous: TargetReader) -> TargetReader:
    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        if not up_to and damaged_player(build):
            return Target(players="that_player()", kind="Parent")
        return previous(node, build, up_to)

    return read


def they_control(previous: ControllerReader) -> ControllerReader:
    """ "Target creature that player controls", of the player the source damaged."""

    def read(build: Build, targeted: bool) -> str:
        if damaged_player(build) and THEY_CONTROL.search(build.description):
            return carried(build, targeted, "TriggeringPlayer", "Players::ThatPlayer")
        return previous(build, targeted)

    return read


def damaged_controller(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    """`EventTargetController`: the controller of the permanent that was dealt damage."""
    if up_to or named_object(build) != "damaged":
        raise Unsupported(
            "target.type: unsupported value 'EventTargetController'",
            "target:EventTargetController",
        )
    return Target(players="controller_of(that_card())", kind="Parent")


# The colors Oracle text names a source by.
COLOR_WORDS = ("White", "Blue", "Black", "Red", "Green")


def source_words(value: object) -> list[str]:
    """How Oracle text names the source a `damage_source_filter` accepts, singular and then
    plural, or nothing for a filter this does not say."""
    if value is None:
        return ["a source", "sources"]
    if value == SELF:
        return ["~", "this creature"]
    if tag(value) == "Or":
        branches = cast(Json, value).get("filters")
        match branches:
            case [
                {
                    "type_filters": ["Any"],
                    "controller": "You",
                    "properties": [{"type": "HasColor", "color": str(color)}],
                },
                {
                    "type_filters": ["Artifact"],
                    "controller": "You",
                    "properties": [],
                },
            ] if (
                color in COLOR_WORDS
            ):
                return [f"a {color.lower()} or artifact source you control"]
            case _:
                return []
    node = cast(Json, value)
    if tag(value) != "Typed":
        return []
    types = node.get("type_filters")
    who = node.get("controller")
    properties = node.get("properties")
    if who == "Opponent" and types == [] and properties == []:
        return ["a source an opponent controls"]
    if who is None and types == ["Artifact"] and properties == []:
        return ["an artifact source"]
    if who is None and types == []:
        match properties:
            case [{"type": "HasColor", "color": str(color)}] if color in COLOR_WORDS:
                return [f"a {color.lower()} source"]
            case _:
                return []
    if who != "You":
        return []
    match types, properties:
        case [], []:
            return ["a source you control", "sources you control"]
        case [], [{"type": "HasColor", "color": str(color)}] if color in COLOR_WORDS:
            return [f"a {color.lower()} source you control"]
        case [], [{"type": "IsChosenCreatureType"}]:
            return ["sources you control of the chosen type"]
        case ["Creature"], []:
            return ["a creature you control", "creature sources you control"]
        case (
            ["Creature"],
            [{"type": "Counters", "comparator": "GE"} as counters],
        ) if counters.get("counters") == {"type": "Any"} and counters.get("count") == {
            "type": "Fixed",
            "value": 1,
        }:
            return ["creatures you control with counters on them"]
        case ["Artifact"], []:
            return ["an artifact source you control"]
        case [{"Subtype": str(name)}], []:
            return [f"a {name} source you control"]
        case _:
            return []


def source_filter(value: object, build: Build) -> str:
    if value is None:
        return "Filter::Any"
    if value == SELF:
        return "Filter::OneOf(&Objects::This)"
    if tag(value) == "Or":
        branches = cast(list[Json], cast(Json, value)["filters"])
        parts = [
            (
                source_filter({**b, "type_filters": []}, build)
                if b.get("type_filters") == ["Any"]
                else source_filter(b, build)
            )
            for b in branches
        ]
        return f"Filter::AnyOf(&[{', '.join(parts)}])"
    return filter_of(Node(value, "damage_source_filter"), build)


@dataclass(frozen=True)
class Recipient:
    """The `to` of a `DamageMatch`, how Oracle text names it, and the words that may name it
    again after what is dealt instead."""

    expression: str = "None"
    words: str = "a permanent or player"
    again: tuple[str, ...] = ("", " to that permanent or player")


SCOPES: dict[object, tuple[str, str]] = {
    None: ("None", "damage"),
    "CombatOnly": ("Some(true)", "combat damage"),
    "NoncombatOnly": ("Some(false)", "noncombat damage"),
}


def refused(kind: str) -> Unsupported:
    return Unsupported(f"replacement.DamageDone: {kind} is not read", kind)


def change(node: Node, build: Build, recipient: Recipient) -> Ability:
    """The damage change of `node`, whose `damage_target_filter` the caller has read."""
    node.expect("mode", {"type": "Mandatory"})
    for key in ("execute", "valid_card", "condition", "redirect_target", "shield_kind"):
        node.expect(key, None)
    modification = node.take("damage_modification")
    scope = node.take("combat_scope")
    if scope not in SCOPES:
        raise refused(node_kind("combat_scope", scope))
    raw = node.take("damage_source_filter")
    named = source_words(raw)
    if not named:
        raise refused("DamageDone:source")
    match modification:
        case {"type": "Double" | "Triple" as times} if (
            len(cast(Json, modification)) == 1
        ):
            n = 2 if times == "Double" else 3
            dealt = f"{str(times).lower()} that damage"
            phrase = "damage_times"
        case {"type": "Plus", "value": {"type": "Fixed", "value": int(n)}} if (
            0 < n < 256
        ):
            dealt = f"that much damage plus {n}"
            phrase = "damage_plus"
        case _:
            found = cast(Json, modification or {}).get("type")
            raise refused(node_kind("damage_modification", found))
    combat, damage = SCOPES[scope]
    sentences = {
        f"If {who} would deal {damage} to {recipient.words}, {subject_words} deals "
        f"{dealt}{again} instead."
        for who in named
        for subject_words in ("it", "that source")
        for again in recipient.again
    }
    if phrase == "damage_times" and n == 2 and recipient.expression == "None":
        sentences |= {f"Double all {damage} that {who} would deal." for who in named}
    if node.take("description") not in sentences:
        raise refused("DamageDone:description")
    matching = (
        f"DamageMatch {{ source: {source_filter(raw, build)}, "
        f"to: {recipient.expression}, combat: {combat} }}"
    )
    return Ability(f"Ability::replacing(&{phrase}(&const {{ {matching} }}, {n}))")


def read_by_b3(value: object) -> bool:
    """Whether `b3_damage_replacement` reads this source, so that its stricter wording
    holds: any source, or a source you control, of one color or of none."""
    if value is None:
        return True
    node = cast(Json, value)
    listed = cast(list[Json], node.get("properties") or [])
    return (
        node.get("type_filters") == []
        and node.get("controller") == "You"
        and all(item.get("type") == "HasColor" for item in listed)
    )


def any_source(node: Node, build: Build) -> Ability:
    node.expect("damage_target_filter", None)
    if read_by_b3(node.fields.get("damage_source_filter")):
        raise refused("DamageDone:source")
    return change(node, build, Recipient())


def own_refusal(read: Callable[[], Ability]) -> Ability | None:
    """`read()`, or None for a refusal that the earlier reader's says better. A change
    that only its modification keeps out names that."""
    try:
        return read()
    except Unsupported as error:
        if error.node_kind.startswith("damage_modification:"):
            raise
        return None


TRIGGERS.readers["DamageDone"] = either(TRIGGERS.reader("DamageDone"), read_trigger)
TRIGGERS.readers["DamageReceived"] = received(TRIGGERS.reader("DamageReceived"))
TARGETS.readers["ParentTarget"] = pronoun(
    TARGETS.reader("ParentTarget"), "source", "damaged"
)
TARGETS.readers["EventTarget"] = pronoun(TARGETS.reader("EventTarget"), "damaged")
TARGETS.readers["ParentTargetController"] = controller(
    TARGETS.reader("ParentTargetController")
)
TARGETS.register("EventTargetController", damaged_controller)
TARGETS.readers["TriggeringPlayer"] = that_player(TARGETS.reader("TriggeringPlayer"))
CONTROLLERS.readers["TargetPlayer"] = they_control(CONTROLLERS.reader("TargetPlayer"))

_damage_change: Callable[[Node, Build], Ability] = REPLACEMENTS.reader("DamageDone")


def changed(node: Node, build: Build) -> Ability:
    return retry(
        node,
        build,
        lambda: _damage_change(node, build),
        lambda: own_refusal(lambda: any_source(node, build)),
    )


REPLACEMENTS.readers["DamageDone"] = changed
