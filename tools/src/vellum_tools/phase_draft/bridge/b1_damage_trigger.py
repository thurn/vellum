"""Phase's `DamageDone` trigger on the source side: "whenever this creature deals combat
damage to a creature", "deals damage", "deals combat damage to a player", "deals damage to an
opponent", read as `TriggerEvent::DealsDamage { dealing, to }`.

- `damage_kind`: `Any` is `Dealing::Any`, `CombatOnly` `Dealing::Combat` and
  `NoncombatOnly` `Dealing::Noncombat`.
- `valid_source`: read by `trigger_events.subject`: `SelfRef` is `Subject::This`, `AttachedTo`
  ("equipped creature", "enchanted creature") `Subject::AttachedTo`, and a `Typed` filter
  ("a creature you control", "a source you control") `Subject::A`. The kernel rejects
  `Subject::A` with a recipient other than a player (`DealtTo::Anything` or
  `DealtTo::Permanent`), so those are rejected as `DamageDone.valid_source:Typed`.
- `valid_target`: `Player` is `DealtTo::Player` for each player, a `Typed` opponent with no
  types `DealtTo::Player` for each opponent, and a `Typed` creature with no controller or
  properties `DealtTo::Permanent(creature)`.
- A null `valid_target` drops the recipient, so it is decided from the trigger's Oracle text,
  by exact phrasing only: "deals damage," "deals combat damage," and "deals noncombat
  damage," are `DealtTo::Anything`, and "deals combat damage to a creature," and "deals damage
  to a creature," are `DealtTo::Permanent(creature)`. Any other wording is rejected as
  `DamageDone.valid_target:null`.

Phase writes the damaged creature of the effect ("destroy that creature") as `ParentTarget`.
Under a creature recipient that is `Objects::TriggeredOn`. Under any other damage trigger it
is rejected as `target:ParentTarget@DamageDone`. In any other ability, `parent_target` reads
it from the chain of links (see its docstring) and rejects what the chain cannot say as
`target:ParentTarget@<gap>`.
"""

from __future__ import annotations

import re

from ..build import Ability, Build, Target
from ..compose import ability
from ..node import Node, Unsupported, tag
from ..registry import TARGETS, TRIGGERS
from ..target_counts import TargetCounts
from ..trigger_events import subject

DEALING: dict[str, tuple[str, str]] = {
    # Phase's damage kind: the `Dealing` variant, and the words of the Oracle text.
    "Any": ("Any", ""),
    "CombatOnly": ("Combat", "combat "),
    "NoncombatOnly": ("Noncombat", "noncombat "),
}

CREATURE = "DealtTo::Permanent(&creature())"

# Each (dealing, recipient, whose) with a constant of its own.
CONSTANTS: dict[tuple[str, str, str], str] = {
    ("Any", "DealtTo::Anything", ""): "DEALS_DAMAGE",
    ("Combat", "DealtTo::Anything", ""): "DEALS_COMBAT_DAMAGE",
    ("Combat", CREATURE, ""): "DEALS_COMBAT_DAMAGE_TO_A_CREATURE",
    ("Combat", "DealtTo::Player", ""): "DEALS_COMBAT_DAMAGE_TO_A_PLAYER",
    ("Any", "DealtTo::Player", ""): "DEALS_DAMAGE_TO_A_PLAYER",
    ("Any", "DealtTo::Player", "Players::EachOpponent"): "DEALS_DAMAGE_TO_AN_OPPONENT",
    (
        "Combat",
        "DealtTo::PlayerOrPlaneswalker",
        "",
    ): "DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER",
}

# The subject of a trigger: "this creature", the card's name, "equipped creature", "enchanted
# creature", or a filter's words ("a creature you control", "a Goblin you control").
SUBJECT = (
    r"Whenever (?:this creature|equipped creature|enchanted creature"
    r"|an? [^,]*?|[A-Z][^,]*?) deals "
)

# The opening of a creature-recipient trigger, which a `ParentTarget` may name.
TO_A_CREATURE: re.Pattern[str] = re.compile(
    SUBJECT + r"(?:combat )?damage to a creature, "
)
# The opening of any source-side damage trigger.
DEALS_DAMAGE: re.Pattern[str] = re.compile(SUBJECT + r"(?:\w+ )?damage\b")


def recipient(node: Node, build: Build, words: str) -> tuple[str, str]:
    """The `DealtTo` of a trigger and the players its `whose` names, from `valid_target`, or
    from the Oracle text when Phase left it null."""
    # Imported here: the bridge modules import in name order.
    from .b13_damage import either_recipient, normalized

    value = node.take("valid_target")
    text = normalized(build.description)
    if value is None:
        if re.match(f"{SUBJECT}{words}damage, ", text):
            return "DealtTo::Anything", ""
        if words != "noncombat " and re.match(
            f"{SUBJECT}{words}damage to a creature, ", text
        ):
            return CREATURE, ""
        raise Unsupported(
            "trigger.DamageDone: a recipient the wording does not say",
            "DamageDone.valid_target:null",
        )
    target = Node(value, "valid_target")
    kind = target.take("type")
    if kind == "Or":
        to, whose, noun = either_recipient(value)
    elif kind == "Player":
        target.finish()
        to, whose, noun = "DealtTo::Player", "", "a player"
    elif kind == "Typed":
        filters = target.take("type_filters")
        controller = target.take("controller")
        target.expect("properties", [])
        target.finish()
        if filters == [] and controller == "Opponent":
            to, whose, noun = "DealtTo::Player", "Players::EachOpponent", "an opponent"
        elif filters == ["Creature"] and controller is None:
            to, whose, noun = CREATURE, "", "a creature"
        else:
            raise Unsupported(
                "trigger.DamageDone: an unsupported typed recipient",
                "DamageDone.valid_target:Typed",
            )
    else:
        raise Unsupported(
            f"trigger.DamageDone: unsupported recipient {kind!r}",
            f"DamageDone.valid_target:{kind}",
        )
    if not re.match(f"{SUBJECT}{words}damage to {noun}, ", text):
        raise Unsupported(
            "trigger.DamageDone: wording that differs from the recipient",
            "DamageDone.wording",
        )
    return to, whose


def damage_done(node: Node, build: Build) -> list[Ability]:
    """A source-side damage trigger of the permanent with the ability."""
    node.expect("valid_card", None)
    node.expect("trigger_zones", ["Battlefield"])
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("optional", False)
    node.expect("secondary", False)
    node.expect("batched", False)
    source = node.take("valid_source")
    if tag(source) not in ("SelfRef", "AttachedTo", "Typed"):
        raise Unsupported(
            "trigger.DamageDone: a source the reader cannot say",
            f"DamageDone.valid_source:{tag(source) or 'null'}",
        )
    who = subject(source, build)
    damage_kind = node.take("damage_kind")
    if damage_kind not in DEALING:
        raise Unsupported(
            f"trigger.DamageDone: unsupported damage kind {damage_kind!r}",
            "DamageDone.damage_kind",
        )
    dealing, words = DEALING[str(damage_kind)]
    to, whose = recipient(node, build, words)
    if who.startswith("vellum_card::Subject::A(") and to in (
        "DealtTo::Anything",
        CREATURE,
    ):
        # The kernel's listener refuses a filtered source with these recipients.
        raise Unsupported(
            "trigger.DamageDone: a filtered source with a recipient that is not a player",
            "DamageDone.valid_source:Typed",
        )
    who = who.removeprefix("vellum_card::")
    constant = CONSTANTS.get((dealing, to, whose))
    if constant is not None and who == "Subject::This":
        head = f"Ability::triggered(&Trigger::{constant})"
    else:
        build.uses.add("use vellum_card::{Dealing, DealtTo, Subject};")
        trigger = f"Trigger::deals_damage({who}, Dealing::{dealing}, {to})"
        if whose:
            trigger = f"{trigger}.whose({whose})"
        head = f"Ability::triggered(&{trigger})"
    return [ability(node.take("execute"), build, head)]


# Why a `ParentTarget` cannot be read, whatever the chain: each is the `@<gap>` of its kind,
# in the order they are tried. Phase names only the first of two targets, and the effect of
# the second clause acts on the other one ("It deals damage equal to its power to target
# creature"); a replacement ("if that creature would die this turn, exile it instead") and a
# condition on a later clause ("If a creature dealt damage this way ...") change what "it" is.
GAPS: tuple[tuple[str, re.Pattern[str]], ...] = (
    ("SecondTarget", re.compile(r"\btarget\b.*\btarget\b", re.I | re.DOTALL)),
    ("Replacement", re.compile(r"\b(?:would|instead)\b")),
    ("Conditional", re.compile(r"\bif\b", re.I)),
)

# "If it's a Cyclops", "if that creature is a Cat": a test of the object "it" then names.
TESTS_IT: re.Pattern[str] = re.compile(
    r"\bif (?:it['\u2019]s|it is|it was|that (?:creature|permanent|spell) (?:is|was)) an? ",
    re.I,
)


def tests_its_own_target(text: str) -> bool:
    """Whether every "if" of the text asks what the one target is, so that "it" after the
    condition is still that target."""
    return len(TESTS_IT.findall(text)) == len(re.findall(r"\bif\b", text, re.I))


# "Its controller", "that land's controller", "their owner": the player behind the target,
# for an effect that acts on players. Phase writes both this and "it" as `ParentTarget`.
PLAYER_OF_TARGET: re.Pattern[str] = re.compile(
    r"\b(?:its|their|that [\w -]+?['\u2019]s) (?:controller|owner)\b"
)
# "Return that card to the battlefield", "return it", "return them": the cards an earlier
# link exiled.
RETURN_EXILED: re.Pattern[str] = re.compile(
    r"\breturn (?:that card|those cards|it|them)\b", re.I
)
# The effects whose `ParentTarget` may be the player behind the target.
ACTS_ON_PLAYERS: frozenset[str] = frozenset({"DealDamage", "LoseLife", "GainLife"})
# The effects that act on every permanent a filter names, with no target of their own and
# without moving any: a later "untap them" is the objects they acted on.
ACTS_ON_ALL: frozenset[str] = frozenset({"PumpAll"})


BY_BLOCKER: re.Pattern[str] = re.compile(
    r"^Whenever [^,]+ becomes blocked by [^,]+, [^.]*that creature"
)


def untargeted_parent(build: Build) -> Target | None:
    """What a `ParentTarget` names in an ability that has no target, decided from the links
    before it and the trigger's `valid_card`, or None when none of the four shapes fits:

    - the first link of a trigger names the triggering object: the permanent with the
      ability when `valid_card` is `SelfRef` (`this()`, which is also what a trigger that
      an effect granted names), and otherwise the object `valid_card` matched (`that_card()`);
    - after an effect on every permanent of a filter, "them" is those permanents;
    - after the permanent with the ability exiled itself, "it" is the card in exile
      (CR 400.7), which `those()` names."""
    if not build.links:
        card = build.trigger_card
        if not build.trigger_mode or not isinstance(card, dict):
            return None
        # "Whenever this creature becomes blocked by a creature, destroy that creature":
        # the blocker is what the event is about, not the permanent with the ability.
        if build.trigger_mode == "BecomesBlocked" and BY_BLOCKER.match(
            build.description
        ):
            return Target(objects="that_card()", kind="Parent")
        if tag(card) == "SelfRef":
            return Target(objects="this()", kind="Parent")
        return Target(objects="that_card()", kind="Parent")
    kind, target_tag, destination = build.links[-1]
    if kind in ACTS_ON_ALL:
        return Target(objects="those()", kind="Parent")
    if (kind, target_tag, destination) == (
        "ChangeZone",
        "SelfRef",
        "Exile",
    ) and build.consumer == "ChangeZone":
        return Target(objects="those()", kind="Parent")
    return None


def parent_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    """`ParentTarget`: the damaged creature of a creature-recipient damage trigger, or the
    one target the ability's earlier links named. `build.moved` says whether an earlier link
    moved that target off the battlefield: while it has not, `target()` is still the object;
    once it has, the object is a new one (CR 400.7), so the effect reads the player behind
    it by last known information (CR 608.2h) or, after an exile, the card by `those()`.
    Every other use is rejected as `target:ParentTarget@<what is missing>`."""
    if build.links and build.links[-1][0] in ("RevealTop", "SearchLibrary"):
        # "Reveal the top card of your library and put that card into your hand": "that
        # card" is what the reveal showed, whether or not the ability has a target (the
        # target of "target player reveals" is the player, never the card).
        return Target(objects="those()", kind="Parent")
    text = build.description
    if TO_A_CREATURE.match(text):
        return Target(objects="that_card()")
    if DEALS_DAMAGE.match(text):
        raise Unsupported(
            "target: ParentTarget of a damage trigger without a creature recipient",
            "target:ParentTarget@DamageDone",
        )
    if not text:
        raise Unsupported(
            "target.type: unsupported value 'ParentTarget'", "target:ParentTarget"
        )
    player = PLAYER_OF_TARGET.search(text) is not None
    if not build.targets and not (player and build.consumer in ACTS_ON_PLAYERS):
        found = untargeted_parent(build)
        if found is not None:
            return found
    if not build.targets:
        gap = "NoTarget"
    else:
        gap = next((name for name, found in GAPS if found.search(text)), "")
        if gap == "Conditional" and not player and tests_its_own_target(text):
            gap = ""
        elif gap == "Conditional" and player:
            # "If you win, it deals damage to that creature's controller": Phase loses
            # which of the two the later clause acts on.
            gap = "Controller"
    if gap or len(build.targets) != 1:
        gap = gap or "SecondTarget"
        raise Unsupported(
            f"target: ParentTarget the reader cannot say ({gap})",
            f"target:ParentTarget@{gap}",
        )
    consumer = build.consumer
    if player and consumer in ACTS_ON_PLAYERS:
        return Target(players="controller_of(target())", kind="Parent")
    if (
        build.moved == "exiled"
        and consumer == "ChangeZone"
        and RETURN_EXILED.search(text)
    ):
        return Target(objects="those()", kind="Parent")
    if build.moved or player:
        gap = "Moved" if build.moved else "Controller"
        raise Unsupported(
            f"target: ParentTarget the reader cannot say ({gap})",
            f"target:ParentTarget@{gap}",
        )
    return Target(objects="target()", kind="Parent")


TRIGGERS.register("DamageDone", damage_done)
TARGETS.register("ParentTarget", parent_target)
