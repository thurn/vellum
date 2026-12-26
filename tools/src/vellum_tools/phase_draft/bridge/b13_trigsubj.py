"""Readers of the objects and players that set a trigger off.

- `Blocks` and `BecomesBlocked` with a `valid_target`: the creature on the other side,
  `Trigger::blocks_a`, `becomes_blocked_by` and `blocks_or_becomes_blocked_by`.
- `Attacks` with a `valid_target` of the ability's controller: "a creature attacks you",
  or with `attack_target_filter` "you or a planeswalker you control".
- `Attacks` while saddled, which Phase writes as a `valid_card` `And` of this permanent
  and a saddled filter.
- `YouAttack` with a `valid_card`: "you attack with one or more [creatures]".
- `BecomesTarget` of another object than the permanent with the ability, with the spell or
  ability that targets it in `valid_source`.

The vocabulary has no filtered "attacks you or a planeswalker you control" and no
"[creatures] you control attack a player", so those are refused.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..node import Json, Node, Unsupported, node_kind, tag
from ..targets import filter_of
from ..trigger_events import (
    ATTACHED,
    BATTLEFIELD,
    SELF,
    expect_plain,
    finish,
    subject,
)

CONTROLLER: Json = {"type": "Controller"}
SADDLED: Json = {
    "type": "And",
    "filters": [
        SELF,
        {
            "type": "Typed",
            "type_filters": [],
            "controller": None,
            "properties": [{"type": "IsSaddled"}],
        },
    ],
}
BLOCK_VERBS: dict[str, tuple[str, str]] = {
    "blocks": ("Blocks", "Trigger::blocks_a"),
    "becomes blocked by": ("BecomesBlocked", "Trigger::becomes_blocked_by"),
    "blocks or becomes blocked by": (
        "BlocksOrBecomesBlocked",
        "Trigger::blocks_or_becomes_blocked_by",
    ),
}
BLOCK_WORDING: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) [^,]+? "
    r"(?P<verb>blocks or becomes blocked by|becomes blocked by|blocks) "
    r"(?:a|an) (?P<what>[^,]+), "
)
# Words that name more than the other creature's characteristics.
MORE_THAN_A_FILTER: re.Pattern[str] = re.compile(
    r"\b(?:and|alone|each|first|time|turn|while|during|if)\b"
)
# Words whose property Phase must have read.
NEEDS_PROPERTY: re.Pattern[str] = re.compile(
    r"\b(?:with|without|white|blue|black|red|green|power|toughness)\b"
)
ATTACKS_YOU: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) an? [^,]+? attacks you"
    r"(?P<walkers> or a planeswalker you control)?, "
)
# The render comparison reads the two wordings as one event (`card_words`).
ATTACK_WITH: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) (?:you attack with one or more [^,]+"
    r"|one or more [^,]+? you control attack), "
)
TARGETED_WORDING: re.Pattern[str] = re.compile(
    r"^(?:Whenever|When) [^,]+? becomes the target of (?P<what>a spell or ability"
    r"(?: an opponent controls)?|a spell), "
)
# "An opponent's spell or ability", as `shapes` rewrites Phase's `And` of a stack spell.
OPPONENTS_STACK: Json = {
    "type": "Or",
    "filters": [
        {
            "type": "Typed",
            "type_filters": [],
            "controller": "Opponent",
            "properties": [{"type": "InZone", "zone": "Stack"}],
        },
        {"type": "StackAbility", "controller": "Opponent"},
    ],
}
# "A spell", as `shapes` rewrites Phase's `StackSpell`.
A_SPELL: Json = {
    "type": "Typed",
    "controller": None,
    "type_filters": ["Card"],
    "properties": [{"type": "InZone", "zone": "Stack"}],
}
# Phase's `valid_target` on a trigger whose words name no player: it says nothing of which
# events set the trigger off.
ANY_PLAYER: Json = {"type": "Player"}
# Whose graveyard a `valid_target` and an `Owned` property name.
GRAVEYARDS: dict[str, tuple[str, str]] = {
    "You": ("Players::You", "your"),
    "Opponent": ("Players::EachOpponent", "an opponent's"),
}
# The `valid_source`, event and whose of each wording.
TARGETED_BY: dict[str, tuple[object, str, str]] = {
    "a spell": (A_SPELL, "BecomesTargetOfSpell", ""),
    "a spell or ability": (None, "BecomesTargetOfSpellOrAbility", ""),
    "a spell or ability an opponent controls": (
        OPPONENTS_STACK,
        "BecomesTargetOfSpellOrAbility",
        ".whose(Players::EachOpponent)",
    ),
}


def says_the_other_creature(condition: str, effect: str) -> bool:
    """Whether "that creature" is the other creature of a block trigger that says what it
    is: the engine triggers once for each such creature, with it as the trigger's object
    (CR 509.3b, 509.3d)."""
    return (
        re.search(r"\b(?:blocks|becomes blocked by) an? [^,]+$", condition) is not None
        and re.search(r"\bthat creature(?!'s)\b", effect) is not None
    )


def refuse(event: str, why: str) -> Unsupported:
    return Unsupported(
        f"trigger.{event}: {why}", node_kind("trigger", f"{event}.{why}")
    )


def triggered(trigger: str) -> str:
    return f"Ability::triggered(&const {{ {trigger} }})"


# A filter expression that borrows, or that calls a const fn: `Filter::Subtype(..)`,
# `Filter::Colors(..)`, `Filter::stat(..)` or a prelude function. A borrow of what a const fn
# returns does not live past its statement unless a const block holds it.
CONSTRUCTED: re.Pattern[str] = re.compile(
    r"&|::(?:Subtype|Colors|stat)\(|(?<![\w:])[a-z_]\w*\("
)


def lasting(code: str) -> str:
    """`code`, which the caller borrows, in its own const block where that needs one."""
    return f"const {{ {code} }}" if CONSTRUCTED.search(code) else code


def object_filter(value: object, event: str, build: Build) -> str:
    """The `Filter` of one `Typed` object with no controller."""
    if not isinstance(value, dict) or tag(value) != "Typed":
        raise refuse(event, f"valid_target-{tag(value)}")
    if value.get("controller") is not None:
        raise refuse(event, "valid_target-controller")
    node = Node(dict(value), "valid_target")
    node.expect("type", "Typed")
    code = filter_of(node, build)
    node.finish()
    return code


def saddled_self(node: Node, build: Build) -> None:
    """Writes "this creature while saddled" as the permanent itself, whose saddled clause
    the attack reader takes from the description."""
    if node.fields.get("valid_card") != SADDLED:
        return
    if " attacks while saddled, " not in build.description:
        raise refuse("Attacks", "saddled-wording")
    node.fields["valid_card"] = dict(SELF)


def any_player(node: Node) -> None:
    """Drops a `valid_target` of any player. The caller's reader matches the trigger's
    first clause exactly, so a clause that names a defender or a player is still refused.
    """
    if node.fields.get("valid_target") == ANY_PLAYER:
        node.take("valid_target")


def bare_player(value: object) -> str | None:
    """The controller of a `valid_target` that names "you" or an opponent and no more, or
    None."""
    if isinstance(value, dict) and value.get("controller") in GRAVEYARDS:
        player = {**value, "controller": None}
        if player == {
            "type": "Typed",
            "type_filters": [],
            "controller": None,
            "properties": [],
        }:
            return str(value["controller"])
    return None


def put_into_graveyard(node: Node, build: Build) -> list[Ability]:
    """ "Whenever [permanent] is put into [whose] graveyard from the battlefield": Phase
    names the graveyard's owner by `valid_target` and by the subject's `Owned` property.
    """
    owner = bare_player(node.take("valid_target"))
    assert owner is not None
    whose, possessive = GRAVEYARDS[owner]
    owned: Json = {"type": "Owned", "controller": owner}
    valid_card = node.take("valid_card")
    this = False
    if tag(valid_card) == "And" and isinstance(valid_card, dict):
        rest: Json = {
            "type": "Typed",
            "type_filters": [],
            "controller": None,
            "properties": [owned],
        }
        this = valid_card.get("filters") == [SELF, rest]
    elif isinstance(valid_card, dict) and tag(valid_card) == "Typed":
        properties = valid_card.get("properties")
        if isinstance(properties, list) and owned in properties:
            valid_card = {
                **valid_card,
                "properties": [p for p in properties if p != owned],
            }
        else:
            raise refuse("ChangesZone", "owner")
    else:
        raise refuse("ChangesZone", "owner")
    words = f" is put into {possessive} graveyard from the battlefield, "
    if words not in build.description:
        raise refuse("ChangesZone", "owner-wording")
    node.expect("batched", False)
    node.expect("destination", "Graveyard", required=True)
    node.expect("origin", "Battlefield", required=True)
    node.expect("phase", None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_source", None)
    zones = node.take("trigger_zones")
    if this and zones == ["Graveyard"]:
        head = f"Trigger::put_into_graveyard({whose}, Some(Zone::Battlefield))"
        return finish(node, build, triggered(head))
    if this or zones not in (BATTLEFIELD, ["Graveyard"]):
        raise refuse("ChangesZone", "trigger_zones")
    who = subject(valid_card, build, True)
    head = triggered(
        "Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard "
        f"{{ from: Some(Zone::Battlefield) }}, {who}).whose({whose})"
    )
    after = ".in_graveyard()" if zones == ["Graveyard"] else ""
    return finish(node, build, head, after=after)


def blocking(node: Node, build: Build) -> list[Ability]:
    """A block trigger that says what the other creature is."""
    found = BLOCK_WORDING.match(build.description)
    if found is None:
        raise refuse("Blocks", "wording")
    event, constructor = BLOCK_VERBS[found["verb"]]
    valid_card = node.take("valid_card")
    other = node.take("valid_target")
    if valid_card not in (SELF, ATTACHED) or (
        valid_card == ATTACHED and event != "BecomesBlocked"
    ):
        raise refuse(event, "valid_card")
    what = found["what"]
    properties = other.get("properties") if isinstance(other, dict) else None
    if MORE_THAN_A_FILTER.search(what) or (
        NEEDS_PROPERTY.search(what) and not properties
    ):
        raise refuse(event, "wording")
    code = lasting(object_filter(other, event, build))
    node.expect("batched", False)
    node.expect("destination", None)
    node.expect("origin", None)
    node.expect("phase", None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("valid_source", None)
    node.expect("trigger_zones", BATTLEFIELD)
    if valid_card == ATTACHED:
        head = triggered(
            "Trigger::of(vellum_card::TriggerEvent::BecomesBlocked "
            f"{{ by: Some(&{code}) }}, vellum_card::Subject::AttachedTo)"
        )
    else:
        head = triggered(f"{constructor}(&{code})")
    return finish(node, build, head)


def attacks_you(node: Node, build: Build) -> list[Ability]:
    found = ATTACKS_YOU.match(build.description)
    walkers = node.take("attack_target_filter")
    if found is None or node.take("valid_target") != CONTROLLER:
        raise refuse("Attacks", "defender")
    allowed = ("PlayerOrPlaneswalker",) if found["walkers"] else (None, "Player")
    if walkers not in allowed:
        raise refuse("Attacks", "attack_target_filter")
    valid_card = node.take("valid_card")
    node.expect("batched", False)
    expect_plain(node, zones=BATTLEFIELD)
    node.expect("destination", None)
    who = subject(valid_card, build)
    if found["walkers"]:
        if who != "vellum_card::Subject::A(Filter::Types(Types::CREATURE))":
            raise refuse("Attacks", "filtered-planeswalker-defender")
        # The subject of this name is matched only for a delayed trigger
        # (`vellum_kernel::listener`); a printed one filters its attackers.
        who = (
            "vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::AttackingYouOrYourPlaneswalkers]))"
        )
    trigger = f"Trigger::of(vellum_card::TriggerEvent::Attacks, {who})"
    if not found["walkers"]:
        if not who.startswith("vellum_card::Subject::A"):
            raise refuse("Attacks", "defender-subject")
        trigger += ".attacking(Players::You)"
    return finish(node, build, triggered(trigger))


def you_attack_with(node: Node, build: Build) -> list[Ability]:
    if not ATTACK_WITH.match(build.description):
        raise refuse("YouAttack", "wording")
    # "You attack" again: the attacking player is the ability's controller.
    if bare_player(node.fields.get("valid_target")) == "You":
        node.take("valid_target")
    valid_card = node.take("valid_card")
    if not isinstance(valid_card, dict):
        raise refuse("YouAttack", "valid_card")
    branches = valid_card.get("filters") if tag(valid_card) == "Or" else [valid_card]
    if not isinstance(branches, list) or any(
        not isinstance(branch, dict) or branch.get("controller") not in (None, "You")
        for branch in branches
    ):
        raise refuse("YouAttack", "valid_card")
    who = subject(
        (
            {**valid_card, "controller": None}
            if tag(valid_card) == "Typed"
            else valid_card
        ),
        build,
    )
    prefix = "vellum_card::Subject::A("
    if not who.startswith(prefix):
        raise refuse("YouAttack", "valid_card")
    # "One or more" is said once for the declaration, which Phase may call batched.
    node.expect("batched", bool(node.fields.get("batched")))
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    filtered = who[len(prefix) : -1]
    head = triggered(
        f"Trigger::attack_with(Players::You, {filtered}, Declared::at_least(1))"
    )
    return finish(node, build, head)


def targeted(node: Node, build: Build) -> list[Ability]:
    found = TARGETED_WORDING.match(build.description)
    if found is None:
        raise refuse("BecomesTarget", "wording")
    source, event, whose = TARGETED_BY[found["what"]]
    if node.take("valid_source") != source:
        raise refuse("BecomesTarget", "valid_source")
    who = subject(node.take("valid_card"), build)
    node.expect("batched", False)
    node.expect("destination", None)
    expect_plain(node, zones=BATTLEFIELD)
    trigger = f"Trigger::of(vellum_card::TriggerEvent::{event}, {who}){whose}"
    return finish(node, build, triggered(trigger))
