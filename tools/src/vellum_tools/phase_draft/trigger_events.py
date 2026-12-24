"""Readers of the trigger events on turn steps, zone changes, attacks and blocks.

A trigger's `valid_card` is the object it is about: `SelfRef` is `Subject::This`,
`AttachedTo` is `Subject::AttachedTo`, a `Typed` filter is `Subject::A`, or `Subject::Another`
when its properties hold `Another`, and an `Or` of `Typed` filters is `Subject::A` of
`Filter::AnyOf`. An `Or` of `SelfRef` and one `Another` filter is `Subject::ThisOr`.

Phase does not say which words of the Oracle trigger it read, and it drops some clauses
("attacks alone", "attacks you"), so every reader here also matches the first clause of the
trigger's description exactly and rejects the trigger when it says more than the event.
"""

from __future__ import annotations

import re
from dataclasses import replace

from .build import Ability, Build
from .compose import ability
from .costs import mana_cost
from .node import Json, Node, Unsupported, items, node_kind, tag
from .registry import TRIGGERS, TriggerReader
from .targets import filter_of

SELF: Json = {"type": "SelfRef"}
ATTACHED: Json = {"type": "AttachedTo"}
ANOTHER: Json = {"type": "Another"}
FACE_DOWN: Json = {"type": "FaceDown"}
BATTLEFIELD: list[str] = ["Battlefield"]
GRAVEYARD: list[str] = ["Graveyard"]

# Phase's step for each `TurnStep`.
STEPS: dict[str, str] = {
    "Upkeep": "Upkeep",
    "Draw": "Draw",
    "PreCombatMain": "PrecombatMain",
    "BeginCombat": "BeginningOfCombat",
    "EndCombat": "EndOfCombat",
    "PostCombatMain": "PostcombatMain",
    "End": "End",
}
# The words of each step in "At the beginning of [whose] [words], ...", by whose it is.
STEP_WORDS: dict[str, dict[str, str]] = {
    "Upkeep": {
        "You": "your upkeep",
        "EachPlayer": r"each (?:player's )?upkeep",
        "EachOpponent": "each opponent's upkeep",
    },
    "Draw": {
        "You": "your draw step",
        "EachPlayer": r"each (?:player's )?draw step",
        "EachOpponent": "each opponent's draw step",
    },
    "End": {
        "You": "your end step",
        "EachPlayer": r"(?:each (?:player's )?|the )end step",
        "EachOpponent": "each opponent's end step",
    },
    "BeginCombat": {
        "You": "combat on your turn",
        "EachPlayer": "each combat",
    },
    "PreCombatMain": {
        "You": r"your (?:first|precombat) main phase",
        "EachPlayer": r"each player's (?:first|precombat) main phase",
    },
    "PostCombatMain": {
        "You": r"your (?:second|postcombat) main phase",
        "EachPlayer": r"each player's (?:second|postcombat) main phase",
    },
}
# "At the beginning of each of your main phases" names its player in the words alone.
YOUR_EACH: dict[str, tuple[str, str]] = {
    "PreCombatMain": (
        "You",
        r"At the beginning of each of your (?:first|precombat) main phases(?:, |$)",
    ),
    "PostCombatMain": (
        "You",
        r"At the beginning of each of your (?:second|postcombat) main phases(?:, |$)",
    ),
}
# "At end of combat" has no "beginning".
END_OF_COMBAT: dict[str, str] = {
    "You": r"At (?:the )?end of combat on your turn(?:, |$)",
    "EachPlayer": r"At (?:the )?end of combat(?:, |$)",
}
CONSTRAINT_WHOSE: dict[str | None, str] = {
    None: "EachPlayer",
    "OnlyDuringYourTurn": "You",
    "OnlyDuringOpponentsTurn": "EachOpponent",
}
ENTER_CLAUSE = r"enters?(?: the battlefield)?(?: under (?:your|an opponent's) control)?"
# What Oracle says of a noncreature that dies: "dies" is said of creatures only (CR 700.4).
GRAVEYARD_FORM = "is put into a graveyard from the battlefield"
# The card types that make a subject a noncreature, and the "this <type>" words for itself.
NONCREATURE_TYPES = {"Artifact", "Battle", "Enchantment", "Land", "Planeswalker"}
NONCREATURE_SELF = r"this (?:Aura|Equipment|Saga|Vehicle|artifact|battle|enchantment|land|planeswalker)"
# What Phase drops from an `Attacks` node and keeps only in the description: "attacks and
# isn't blocked", "attacks alone", "attacks while saddled", "attacks the player with the most
# life or tied for most life" and "attacks for the first time each turn" (the last is also
# the node's `OncePerTurn` constraint). Any other qualifier ("attacks you") fails to match.
ATTACK_QUALIFIERS = (
    " and isn't blocked| alone| while saddled"
    "| the player with the most life or tied for most life"
    "| for the first time each turn"
)
# The first clause of each event's description, after the subject: "Whenever [subject] <this>".
EVENT_WORDS: dict[str, str] = {
    "Enters": ENTER_CLAUSE,
    "Dies": rf"(?P<verb>dies|{GRAVEYARD_FORM})",
    "Leaves": "leaves the battlefield",
    "Attacks": f"attacks(?P<qual>{ATTACK_QUALIFIERS})?",
    "Blocks": "blocks",
    "BlocksOrBecomesBlocked": "blocks or becomes blocked",
    "BecomesBlocked": "becomes blocked",
}
# Descriptions of a batched event say "one or more".
ONE_OR_MORE = "one or more "


def alternatives(value: object, path: str) -> list[object]:
    if tag(value) != "Or":
        return [value]
    node = Node(value, path)
    node.expect("type", "Or")
    branches = items(node.take("filters"))
    node.finish()
    if len(branches) < 2:
        raise Unsupported(f"{path}: expected alternatives", f"{path}:Or")
    return branches


def typed_branch(value: object, build: Build, leaving: bool) -> tuple[str, bool]:
    """The filter of one `Typed` subject and whether its properties hold `Another`."""
    if tag(value) != "Typed":
        raise Unsupported(
            f"valid_card: unsupported subject {value!r}",
            node_kind("valid_card", tag(value)),
        )
    node = Node(value, "valid_card")
    node.expect("type", "Typed")
    properties = items(node.take("properties", []))
    other = ANOTHER in properties
    if leaving and FACE_DOWN in properties:
        # `Filter::FaceDown` reads the object on the battlefield now, not as it was when it
        # left, so a trigger that looks back cannot say it.
        raise Unsupported(
            "valid_card: a face-down subject of a leaves-the-battlefield trigger",
            "properties:FaceDown.leaves",
        )
    node.fields["properties"] = [prop for prop in properties if prop != ANOTHER]
    code = filter_of(node, build)
    node.finish()
    return code, other


def subject(value: object, build: Build, leaving: bool = False) -> str:
    """The `Subject` expression of a trigger's `valid_card`."""
    if value == SELF:
        return "vellum_card::Subject::This"
    if value == ATTACHED:
        return "vellum_card::Subject::AttachedTo"
    if value is None:
        raise Unsupported("valid_card: no subject", "trigger.valid_card")
    branches = alternatives(value, "valid_card")
    if SELF in branches:
        rest = [branch for branch in branches if branch != SELF]
        if len(rest) != 1:
            raise Unsupported("valid_card: unsupported alternatives", "valid_card:Or")
        code, other = typed_branch(rest[0], build, leaving)
        if not other:
            raise Unsupported(
                "valid_card: this or a filter without Another", "valid_card:Or"
            )
        return f"vellum_card::Subject::ThisOr({code})"
    filters: list[str] = []
    others: set[bool] = set()
    for branch in branches:
        code, other = typed_branch(branch, build, leaving)
        filters.append(code)
        others.add(other)
    if len(others) > 1:
        raise Unsupported("valid_card: mixed Another alternatives", "valid_card:Or")
    variant = "Another" if True in others else "A"
    code = (
        filters[0] if len(filters) == 1 else f"Filter::AnyOf(&[{', '.join(filters)}])"
    )
    return f"vellum_card::Subject::{variant}({code})"


def wording(node: Node, build: Build, event: str, batched: bool) -> re.Match[str]:
    """The first clause of the description: "Whenever [subject] <event>, ". The subject
    is anything without a comma, "or", "and" or "if", so a qualified event is rejected.
    """
    words = EVENT_WORDS[event]
    # The subject may hold a comma ("Ao, the Dawn Sky") and "or" ("this creature or another
    # creature you control"), but never another event, so a compound trigger is rejected.
    pattern = (
        r"^(?:Whenever|When) (?P<one>one or more )?"
        r"(?P<subject>(?:(?!\b(?:enters?|dies|attacks?|blocks?|becomes|leaves)\b).)+?) "
        rf"(?:{words})(?:, |$)"
    )
    found = re.match(pattern, build.description)
    if found is None or (found["one"] is not None) != batched:
        raise Unsupported(
            f"trigger.{event}: wording the event does not say",
            f"trigger:{event}.wording",
        )
    return found


def noncreature_subject(valid_card: object, said: str, batched: bool) -> None:
    """Rejects "is put into a graveyard from the battlefield" for a subject that may be a
    creature, which Vellum renders as "dies" (CR 700.4)."""
    if batched:
        raise Unsupported(
            "trigger.Dies: batched graveyard wording", "trigger:Dies.wording"
        )
    if valid_card == SELF:
        ok = re.fullmatch(NONCREATURE_SELF, said, re.IGNORECASE) is not None
    else:
        branches = alternatives(valid_card, "valid_card")
        ok = all(
            tag(branch) == "Typed"
            and isinstance(branch, dict)
            and bool(branch.get("type_filters"))
            and all(
                isinstance(kind, str) and kind in NONCREATURE_TYPES
                for kind in items(branch.get("type_filters"))
            )
            for branch in branches
        )
    if not ok:
        raise Unsupported(
            "trigger.Dies: graveyard wording for a subject that may be a creature",
            "trigger:Dies.wording",
        )


def expect_plain(node: Node, *, zones: list[str], origin: object = None) -> None:
    """The fields no event here uses."""
    node.expect("origin", origin)
    node.expect("phase", None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_target", None)
    node.expect("valid_source", None)
    got = node.take("trigger_zones", zones)
    if got != zones:
        raise Unsupported(
            f"{node.path}.trigger_zones: unsupported value {got!r}",
            node.field_kind("trigger_zones"),
        )


def finish(node: Node, build: Build, head: str, *, after: str = "") -> list[Ability]:
    """The ability of `head`. Phase marks an optional effect on both the trigger and its
    `execute`; `compose.ability` reads the `execute`'s mark, and decides how much of a
    chain of instructions the "you may" covers."""
    optional = node.take("optional", False)
    execute = node.take("execute")
    if not isinstance(execute, dict) or not isinstance(optional, bool):
        raise Unsupported("trigger.execute: expected an ability", "trigger.execute")
    if optional and execute.get("optional") is not True:
        raise Unsupported(
            "trigger.optional: differs from its effect", "trigger.optional"
        )
    cost = unless_cost(node, build)
    build.unless_pay = cost
    try:
        drafted = ability(dict(execute), build, head + after)
    finally:
        build.unless_pay = ""
    if not cost:
        return [drafted]
    if drafted.effects != ("sacrifice(this())",):
        raise Unsupported(
            "trigger.unless_pay: only a sacrifice of this permanent",
            "trigger.unless_pay",
        )
    sacrifice = "&sacrifice(this())"
    return [replace(drafted, effects=(f"unless_pays({sacrifice}, you(), {cost})",))]


# "When this land enters, sacrifice it unless you pay {1}." Only a self-entering permanent
# makes "it" the permanent with the ability.
UNLESS_PAY_SELF: re.Pattern[str] = re.compile(
    r"^When this [\w -]+ enters, sacrifice it unless you pay \{"
)


def unless_cost(node: Node, build: Build) -> str:
    """The mana cost of the trigger's `unless_pay`, or "" when it has none. Phase carries the
    field only when the cost is a mana payment by the controller."""
    value = node.take("unless_pay")
    if value is None:
        return ""
    if not UNLESS_PAY_SELF.match(build.description):
        raise Unsupported(
            "trigger.unless_pay: unsupported wording", "trigger.unless_pay"
        )
    paid = Node(value, "unless_pay")
    payer = paid.take("payer")
    if payer != {"type": "Controller"}:
        raise Unsupported("trigger.unless_pay: unsupported payer", "unless_pay.payer")
    cost = Node(paid.take("cost"), "unless_pay.cost")
    if cost.fields.get("type") == "Mana":
        cost.take("type")
    else:
        cost.expect("type", "Fixed", required=True)
    mana = mana_cost(cost.take("cost"))
    cost.finish()
    paid.finish()
    return mana


def constructed(event: str, who: str, batched: bool) -> str:
    code = f"Trigger::of(vellum_card::TriggerEvent::{event}, {who})"
    if batched:
        code += ".batched()"
    return f"Ability::triggered(&const {{ {code} }})"


def event_trigger(event: str, zones_of: dict[str, list[str]]) -> TriggerReader:
    """A reader of an event of an object: `zones_of` is `trigger_zones` for the subject
    `SelfRef` and `Other` for any other."""

    def read(node: Node, build: Build) -> list[Ability]:
        if event == "Enters":
            from .bridge import b13_trigsubj

            b13_trigsubj.any_player(node)
        valid_card = node.take("valid_card")
        batched = node.take("batched", False)
        if not isinstance(batched, bool):
            raise Unsupported("trigger.batched: expected a boolean", "trigger.batched")
        if batched and event not in ("Dies", "Leaves"):
            raise Unsupported(f"trigger.{event}: batched", f"trigger:{event}.batched")
        key = "Self" if valid_card == SELF else "Other"
        mode_zones = zones_of[key]
        if event == "Enters":
            node.expect("destination", "Battlefield", required=True)
            origin = None
        elif event == "Dies":
            node.expect("destination", "Graveyard", required=True)
            origin = "Battlefield"
        else:
            node.expect("destination", None)
            origin = None
        expect_plain(node, zones=mode_zones, origin=origin)
        found = wording(node, build, event, batched)
        if event == "Dies" and found["verb"] == GRAVEYARD_FORM:
            noncreature_subject(valid_card, found["subject"], batched)
        who = subject(valid_card, build, event in ("Dies", "Leaves"))
        if who == "vellum_card::Subject::This" and not batched:
            return finish(
                node, build, f"Ability::triggered(&Trigger::{CONSTANTS[event]})"
            )
        return finish(node, build, constructed(event, who, batched))

    return read


CONSTANTS: dict[str, str] = {
    "Enters": "ENTERS",
    "Dies": "DIES",
    "Leaves": "LEAVES",
    "Attacks": "ATTACKS",
    "Blocks": "BLOCKS",
    "BlocksOrBecomesBlocked": "BLOCKS_OR_BECOMES_BLOCKED",
    "BecomesBlocked": "BECOMES_BLOCKED",
}


def combat_trigger(event: str) -> TriggerReader:
    """`Attacks`, `Blocks` and `BecomesBlocked` of a creature. `Blocks` and
    `BecomesBlocked` are read for the permanent with the ability only: the engine matches
    them about `this`."""

    def read(node: Node, build: Build) -> list[Ability]:
        # Imported here: `b13_trigsubj` imports this module.
        from .bridge import b13_trigsubj

        other = node.fields.get("valid_target")
        if event == "Attacks" and other == b13_trigsubj.CONTROLLER:
            return b13_trigsubj.attacks_you(node, build)
        if event != "Attacks" and other is not None:
            return b13_trigsubj.blocking(node, build)
        if event == "Attacks":
            b13_trigsubj.any_player(node)
            b13_trigsubj.saddled_self(node, build)
        valid_card = node.take("valid_card")
        batched = node.take("batched", False)
        if event == "Blocks" and "blocks or becomes blocked" in build.description:
            return both(node, build, valid_card, batched)
        if batched:
            raise Unsupported(f"trigger.{event}: batched", f"trigger:{event}.batched")
        expect_plain(node, zones=BATTLEFIELD)
        node.expect("destination", None)
        found = wording(node, build, event, False)
        if event != "Attacks" and valid_card != SELF:
            raise Unsupported(
                f"trigger.{event}: a subject other than this permanent",
                f"trigger:{event}.valid_card",
            )
        who = subject(valid_card, build)
        qualifier = found["qual"] if event == "Attacks" else None
        if qualifier is not None or (event == "Attacks" and build.trigger_once):
            return qualified_attack(node, build, who, found)
        if who == "vellum_card::Subject::This":
            return finish(
                node, build, f"Ability::triggered(&Trigger::{CONSTANTS[event]})"
            )
        return finish(node, build, constructed(event, who, False))

    return read


def qualified_attack(
    node: Node, build: Build, who: str, found: re.Match[str]
) -> list[Ability]:
    """An `Attacks` trigger with a qualifier that only the description holds. Each form
    is built for the subjects its constructor takes and rejected for any other."""
    qualifier = found["qual"]
    this = who == "vellum_card::Subject::This"
    if qualifier != " for the first time each turn" and build.trigger_once:
        # Phase's `OncePerTurn` constraint is the first-time rule, whatever else is said.
        raise Unsupported(
            "trigger.Attacks: a once-each-turn constraint the wording does not say",
            "trigger:Attacks.constraint",
        )
    if qualifier == " for the first time each turn":
        # The constraint's own reader adds `.first_time_each_turn()` to this head.
        if not (this and build.trigger_once):
            raise Unsupported(
                "trigger.Attacks: first time without the constraint",
                "trigger:Attacks.constraint",
            )
        return finish(node, build, "Ability::triggered(&Trigger::ATTACKS)")
    if qualifier == " and isn't blocked" and this:
        head = "Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)"
        return finish(node, build, head)
    if qualifier == " while saddled" and this:
        saddled = ".triggers_while(&Condition::Is(Objects::This, Filter::Saddled))"
        return finish(
            node, build, "Ability::triggered(&Trigger::ATTACKS)", after=saddled
        )
    if qualifier and qualifier.startswith(" the player") and this:
        head = "Ability::triggered(&Trigger::ATTACKS.attacking(Players::MostLife))"
        return finish(node, build, head)
    if qualifier == " alone":
        # The attack is the controller's: a subject without "you control" could be an
        # opponent's creature, which `Players::You` would not say.
        mine = this or who == "vellum_card::Subject::AttachedTo"
        if mine or (
            who.startswith("vellum_card::Subject::A(")
            and "you control" in found["subject"]
        ):
            head = f"Ability::triggered(&const {{ Trigger::attacks_alone({who}, Players::You) }})"
            return finish(node, build, head)
    raise Unsupported(
        "trigger.Attacks: qualifier for an unsupported subject",
        "trigger:Attacks.qualifier",
    )


def both(
    node: Node, build: Build, valid_card: object, batched: object
) -> list[Ability]:
    """ "Whenever [this creature] blocks or becomes blocked", with no restriction on the
    other creature: Phase's `Blocks` mode, which a `by` filter would need to say more of.
    """
    event = "BlocksOrBecomesBlocked"
    if batched or valid_card != SELF:
        raise Unsupported(
            f"trigger.{event}: unsupported", f"trigger:{event}.valid_card"
        )
    expect_plain(node, zones=BATTLEFIELD)
    node.expect("destination", None)
    wording(node, build, event, False)
    return finish(node, build, f"Ability::triggered(&Trigger::{CONSTANTS[event]})")


def you_attack(node: Node, build: Build) -> list[Ability]:
    """ "Whenever you attack": a declaration of attackers by the ability's controller."""
    if node.fields.get("valid_card") is not None:
        from .bridge import b13_trigsubj

        return b13_trigsubj.you_attack_with(node, build)
    node.expect("valid_card", None)
    node.expect("batched", False)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    if not re.match(r"^(?:Whenever|When) you attack, ", build.description):
        raise Unsupported(
            "trigger.YouAttack: wording the event does not say",
            "trigger:YouAttack.wording",
        )
    return finish(node, build, "Ability::triggered(&Trigger::attack(Players::You))")


def phase(node: Node, build: Build) -> list[Ability]:
    """ "At the beginning of [whose] [step]": the player is the constraint's, or "each
    player" with none, and the description must say the same."""
    step = node.take("phase")
    constraint = node.take("constraint")
    key = tag(constraint)
    if key not in CONSTRAINT_WHOSE or (
        isinstance(constraint, dict) and len(constraint) != 1
    ):
        raise Unsupported(
            f"trigger.constraint: unsupported value {constraint!r}",
            "trigger.constraint",
        )
    whose = CONSTRAINT_WHOSE[key]
    if step not in STEPS:
        raise Unsupported(
            f"trigger.phase: unsupported value {step!r}", node_kind("phase", step)
        )
    if step == "EndCombat":
        words = END_OF_COMBAT.get(whose)
        pattern = words
    else:
        words = STEP_WORDS[str(step)].get(whose)
        pattern = f"At the beginning of {words}(?:, |$)" if words else None
        own = YOUR_EACH.get(str(step))
        if key is None and own and re.match(own[1], build.description, re.IGNORECASE):
            # "each of your postcombat main phases": Phase leaves the constraint empty.
            whose, pattern = own
    if pattern is None or not re.match(pattern, build.description, re.IGNORECASE):
        raise Unsupported(
            "trigger.Phase: wording that does not say the step and player",
            "trigger:Phase.wording",
        )
    for field in (
        "valid_card",
        "origin",
        "destination",
        "valid_target",
        "valid_source",
    ):
        node.expect(field, None)
    node.expect("batched", False)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    zones = node.take("trigger_zones", BATTLEFIELD)
    if zones not in (BATTLEFIELD, GRAVEYARD):
        raise Unsupported(
            f"trigger.trigger_zones: unsupported value {zones!r}",
            "trigger.trigger_zones",
        )
    head = f"Ability::triggered(&Trigger::step(TurnStep::{STEPS[str(step)]}, Players::{whose}))"
    result = finish(
        node, build, head, after=".in_graveyard()" if zones == GRAVEYARD else ""
    )
    if (
        whose != "You"
        and "that player" in build.description
        and not any("that_player()" in text for text in result[0].effects)
    ):
        # "that player" is the player whose step it is. An effect that does not name them
        # would act on the ability's controller, which is wrong.
        raise Unsupported(
            "trigger.Phase: an effect on the player whose step it is",
            "trigger:Phase.that-player",
        )
    return result


TRIGGERS.register("Phase", phase)
TRIGGERS.register(
    "ChangesZone",
    lambda node, build: changes_zone(node, build),
)
TRIGGERS.register(
    "LeavesBattlefield",
    event_trigger(
        "Leaves",
        {"Self": ["Battlefield", "Graveyard", "Exile"], "Other": BATTLEFIELD},
    ),
)
TRIGGERS.register("Attacks", combat_trigger("Attacks"))
TRIGGERS.register("Blocks", combat_trigger("Blocks"))
TRIGGERS.register("BecomesBlocked", combat_trigger("BecomesBlocked"))
TRIGGERS.register("YouAttack", you_attack)

ENTERS: TriggerReader = event_trigger(
    "Enters", {"Self": BATTLEFIELD, "Other": BATTLEFIELD}
)
DIES: TriggerReader = event_trigger("Dies", {"Self": GRAVEYARD, "Other": BATTLEFIELD})


def changes_zone(node: Node, build: Build) -> list[Ability]:
    """A zone change of an object: it enters (to the battlefield from anywhere) or dies
    (from the battlefield to the graveyard). Every other pair of zones is rejected."""
    pair = (node.fields.get("origin"), node.fields.get("destination"))
    if pair == (None, "Battlefield"):
        return ENTERS(node, build)
    if pair == ("Battlefield", "Graveyard"):
        from .bridge import b13_trigsubj

        if b13_trigsubj.bare_player(node.fields.get("valid_target")):
            return b13_trigsubj.put_into_graveyard(node, build)
        return DIES(node, build)
    raise Unsupported(
        f"trigger.ChangesZone: unsupported zones {pair!r}",
        f"trigger:ChangesZone.zones:{pair[0]}>{pair[1]}",
    )
