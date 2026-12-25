"""Phase's `TriggeringSource` target: "it", "that creature" or "that card" of a trigger.

Phase writes it for the object the trigger's event happened to, but also where the Oracle
"it" means the permanent with the ability ("When this creature dies, you may exile it") and
where the event has two objects. A target reader is not told the trigger's subject as the
Oracle text words it, so this one decides from the trigger's opening (`Build.description`)
and `valid_card`, never from the pronoun, and accepts only these shapes:

- the permanent with the ability (`valid_card` is `SelfRef`) entering or attacking:
  `this()`; dying: the card in the graveyard, `Objects::TriggeredOnIn(Zone::Graveyard)`;
  being cast: `that_card()`, the spell;
- another single object entering, dying, attacking, becoming tapped, being sacrificed,
  turned face up, cast or discarded: `that_card()`, or `that_card_from_your_graveyard()`
  when the effect says "from your graveyard";
- a source dealing damage to a player: `that_card()`, the source.

Everything else is rejected as `target:TriggeringSource@<why>`: a block or a crew has two
objects, "a spell that targets this creature" names a second one in the opening, a delayed
or reflexive instruction has a trigger of its own, and after an earlier instruction on
something else "it" may be what that instruction made or moved.
"""

from __future__ import annotations

import re

from ..build import Build, Target, put_onto
from ..effects import change_zone as _  # noqa: F401  (registers `ChangeZone` first)
from ..node import Node, Unsupported, tag
from ..registry import EFFECTS, TARGETS, Reader
from ..target_counts import TargetCounts

KEY = "TriggeringSource"
BLOCK_MODES: tuple[str, ...] = ("Blocks", "BecomesBlocked", "BlocksOrBecomesBlocked")

# An ability word ("Landfall — ") and the trigger's condition, up to its first comma.
OPENING: re.Pattern[str] = re.compile(
    r"^(?:[A-Z][^.—]*? — )?(?:When|Whenever) (?P<condition>[^,]+), (?P<effect>.+)$",
    re.DOTALL,
)
SELF = r"(?:~|this (?:creature|artifact|enchantment|land|permanent|Aura|Equipment|Vehicle))"
SELF_NAMED: re.Pattern[str] = re.compile(rf"~|\bthis\b", re.IGNORECASE)
SELF_OR_ANOTHER: re.Pattern[str] = re.compile(rf"^{SELF} or another ", re.IGNORECASE)
# A second event or a second object in the condition.
SECOND: re.Pattern[str] = re.compile(
    r"\bblocks?\b|\bblocked\b|\btargets?\b|\bone or more\b|\band\b|\bwith \w+ or more\b"
)
# An instruction that is carried out by a later trigger.
LATER: re.Pattern[str] = re.compile(
    r"\bat the (?:beginning|end) of\b|\bwhen(?:ever)?\b", re.IGNORECASE
)
SELF_ENTERS: re.Pattern[str] = re.compile(rf"{SELF} (?:enters|attacks)", re.IGNORECASE)
SELF_DIES: re.Pattern[str] = re.compile(
    rf"{SELF} (?:dies|is put into a graveyard from the battlefield)", re.IGNORECASE
)
SELF_CAST: re.Pattern[str] = re.compile(r"you cast this spell(?: from your hand)?")
ATTACHED_BLOCKS: re.Pattern[str] = re.compile(
    r"(?:equipped|enchanted) creature blocks or becomes blocked"
)
# The events whose one object is the trigger's, by the trigger's mode.
EVENTS: dict[str, re.Pattern[str]] = {
    mode: re.compile(words)
    for mode, words in {
        "ChangesZone": r".+ (?:enters|dies|is put into a graveyard from the battlefield)",
        "Attacks": r".+ attacks(?: alone| you(?: or a planeswalker you control)?)?",
        "Taps": r".+ becomes tapped",
        "Sacrificed": r"(?:you|an opponent|a player) sacrifices? .+",
        "TurnFaceUp": r".+ is turned face up|you turn .+ face up",
        "SpellCast": r"(?:you|an opponent|a player|another player) casts? .+",
        "Discarded": r"(?:you|an opponent|a player) discards? .+",
        "DamageDone": r".+ deals (?:combat |noncombat )?damage to "
        r"(?:you|a player|an opponent)",
    }.items()
}
FROM_YOUR_GRAVEYARD: re.Pattern[str] = re.compile(r"\bfrom your graveyard\b")


def reject(why: str) -> Unsupported:
    return Unsupported(f"target: {KEY}, {why}", f"target:{KEY}@{why}")


def found_object(objects: str) -> Target:
    # The "Parent" kind is an object no target names, which damage may be dealt to.
    return Target(objects=objects, kind="Parent")


def triggering_source(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    mode = build.trigger_mode
    found = OPENING.match(build.description)
    if up_to or not mode or found is None:
        raise reject("NoTrigger")
    condition, effect = found["condition"], found["effect"]
    if LATER.search(effect):
        # Imported here: the bridge modules import in name order.
        from .b15_delayed import before_later

        first = before_later(effect, build)
        if first is None:
            raise reject("LaterTrigger")
        effect = first
    # Sacrificing the permanent with the ability makes nothing "it" could name.
    if any(
        link[1] != KEY and link[:2] != ("Sacrifice", "SelfRef") for link in build.links
    ):
        raise reject("EarlierInstruction")
    # Imported here: the bridge modules import in name order.
    from .b13_trigsubj import says_the_other_creature

    if mode in BLOCK_MODES and says_the_other_creature(condition, effect):
        return found_object("Objects::TriggeredOn")
    card = build.trigger_card
    if card == {"type": "AttachedTo"} and ATTACHED_BLOCKS.fullmatch(condition):
        # "it" after a block that names no other creature is the attached one.
        return found_object("Objects::AttachedTo")
    if isinstance(card, dict) and tag(card) == "SelfRef":
        if mode == "SpellCast" and SELF_CAST.fullmatch(condition):
            return found_object("that_card()")
        if mode in ("ChangesZone", "Attacks") and SELF_ENTERS.fullmatch(condition):
            return found_object("this()")
        if mode == "ChangesZone" and SELF_DIES.fullmatch(condition):
            return found_object("Objects::TriggeredOnIn(Zone::Graveyard)")
        raise reject(f"Self{mode}")
    event = EVENTS.get(mode)
    if event is None or event.fullmatch(condition) is None or SECOND.search(condition):
        raise reject(f"Event{mode}")
    # "Whenever a player casts a spell that ... this creature": "it" may be either.
    if SELF_NAMED.search(SELF_OR_ANOTHER.sub("", condition)):
        raise reject("TwoObjects")
    if FROM_YOUR_GRAVEYARD.search(effect):
        return found_object("that_card_from_your_graveyard()")
    return found_object("that_card()")


# A card that the event put into a graveyard.
IN_GRAVEYARD: re.Pattern[str] = re.compile(
    r"\b(?:dies|is put into a graveyard from the battlefield|discards? .+)$"
)
_change_zone: Reader = EFFECTS.reader("ChangeZone")


def change_zone(code: Node, build: Build) -> str:
    """ "Return that card to the battlefield [tapped] [under your control]": the card in the
    graveyard, put onto the battlefield. Every other move is the family reader's."""
    found = OPENING.match(build.description)
    if (
        code.fields.get("target") != {"type": KEY}
        or code.fields.get("destination") != "Battlefield"
        or build.scope.duration is not None
        or found is None
        or IN_GRAVEYARD.search(found["condition"]) is None
    ):
        return _change_zone(code, build)
    subject = triggering_source(
        Node(code.take("target"), "target"), build, build.scope.up_to
    )
    build.subject = subject
    origin = code.take("origin")
    if origin not in (None, "Graveyard"):
        raise Unsupported(
            f"effect.origin: unsupported value {origin!r}", code.field_kind("origin")
        )
    for flag in ("owner_library", "enter_transformed", "enters_attacking"):
        code.expect(flag, False)
    code.take("destination")
    tapped = code.take("enter_tapped", False)
    under_yours = code.take("under_your_control", False)
    said = re.search(r"\bunder your control\b", found["effect"]) is not None
    if type(tapped) is not bool or type(under_yours) is not bool or under_yours != said:
        raise Unsupported(
            "effect.under_your_control: differs from the text",
            "effect:ChangeZone.under_your_control",
        )
    player = "you()" if under_yours else ""
    return put_onto(build, subject.objects, player, tapped=tapped)


TARGETS.register(KEY, triggering_source)
EFFECTS.readers["ChangeZone"] = change_zone
