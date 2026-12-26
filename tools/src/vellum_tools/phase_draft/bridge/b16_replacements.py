"""Replacements the readers before this refuse, for which Vellum already has an entry: "If
you would gain life, you gain twice that much life instead", "enters tapped unless you
revealed a Dragon card this way or you control a Dragon", "If this creature would die,
exile it instead", "As long as this creature is untapped, all damage that would be dealt
to you by artifacts is dealt to this creature instead" and prevention with a condition on
the party.

Each wraps the reader registered before it for its event and takes only the shapes it reads.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import condition
from ..build import Ability, Build
from ..node import Json, Node, items, number
from ..registry import REPLACEMENTS
from .b13_replcond import TAP_SELF, body, filtered, said

# Imported for their registrations, whose readers this module wraps.
from . import b14_replexec as _previous  # noqa: F401
from .b14_replexec import ALL_PREVENTED, COMBAT, damage_ability, reject

UNTAPPED: re.Pattern[str] = re.compile(r"As long as [^,.]+ is untapped, all ")
GAINED: Json = {"type": "Ref", "qty": {"type": "EventContextAmount"}}
DIES = "would die, exile it instead."
PARTY: Json = {
    "type": "Ref",
    "qty": {"type": "PartySize", "player": {"type": "Controller"}},
}


def gain_life(node: Node, build: Build) -> Ability:
    """ "If you would gain life, you gain that much life plus 1 instead" (CR 614.1a)."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", None)
    node.expect("condition", None)
    node.expect("valid_player", None)
    node.expect("quantity_modification", None)
    text = said(node, build)
    code = body(node.take("execute"))
    code.expect("type", "GainLife", required=True)
    changed = Node(code.take("amount"), "replacement.execute.effect.amount")
    code.expect("player", None)
    code.finish()
    kind = changed.take("type")
    if kind == "Multiply":
        n = number(changed.take("factor"), 2, 255)
        builder = "multiplies_life_gained"
        words = "twice that much life" if n == 2 else " times that much life"
    elif kind == "Offset":
        n = number(changed.take("offset"), 1, 255)
        builder = "plus_life_gained"
        words = f"that much life plus {n} "
    else:
        raise reject("replacement.execute.effect.amount", f"{kind!r}")
    changed.expect("inner", GAINED, required=True)
    changed.finish()
    if not text.startswith("If you would gain life, ") or words not in text:
        raise reject("replacement.description", "not the amount gained")
    build.description = ""
    return Ability(f"Ability::replacing(&Replacement::{builder}(Players::You, {n}))")


def reveal_or_control(node: Node, build: Build) -> Ability:
    """ "Unless you revealed a Dragon card this way or you control a Dragon". A land that
    says only "If you don't, it enters tapped" has no entry: controlling one of the named
    permanents would not untap it."""
    what = "replacement.execute.effect:RevealFromHand"
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("condition", None)
    node.expect("destination_zone", "Battlefield")
    text = said(node, build)
    code = body(node.take("execute"))
    code.expect("type", "RevealFromHand", required=True)
    shown = cast(Json, code.take("filter"))
    declined = Node(code.take("on_decline"), what)
    code.finish()
    declined.expect("kind", "Spell")
    if declined.take("effect") != TAP_SELF:
        raise reject(what, "something other than entering tapped")
    unless = declined.take("condition")
    declined.expect("sub_ability", None)
    declined.expect("cost", None)
    declined.expect("description", None)
    declined.expect("duration", None)
    controlled = {
        "type": "Not",
        "condition": {
            "type": "ControllerControlsMatching",
            "filter": {**shown, "controller": "You"},
        },
    }
    # The other fields of the ability are the parser's defaults.
    for key in ("sorcery_speed", "optional", "optional_targeting", "forward_result"):
        declined.expect(key, False)
    declined.expect("target_prompt", None)
    declined.finish()
    if unless != controlled or " or you control " not in text:
        raise reject(what, "tapped even with such a permanent on the battlefield")
    revealed = filtered(shown, build, other=False)
    build.description = ""
    return Ability(
        "Ability::replacing(&Replacement::enters_tapped_unless_reveal_or_control("
        f"&{revealed}))"
    )


def this_dies_to_exile(node: Node, build: Build) -> Ability:
    """ "If this creature would die, exile it instead" (CR 700.4: "dies" is put into a
    graveyard from the battlefield)."""
    node.expect("mode", {"type": "Mandatory"})
    node.expect("valid_card", {"type": "SelfRef"})
    node.expect("condition", None)
    node.expect("destination_zone", "Graveyard", required=True)
    said(node, build)
    code = body(node.take("execute"))
    code.expect("type", "ChangeZone", required=True)
    code.expect("origin", None)
    code.expect("destination", "Exile", required=True)
    code.expect("target", {"type": "SelfRef"}, required=True)
    for key in (
        "owner_library",
        "enter_transformed",
        "enter_tapped",
        "enters_attacking",
    ):
        code.expect(key, False)
    code.finish()
    build.description = ""
    return Ability(
        "Ability::replacing(&Replacement::put_into(&Filter::All(&["
        "Filter::OneOf(&Objects::This), Filter::InZone(Zone::Battlefield)]), "
        "Zone::Graveyard, Zone::Exile))"
    )


def redirected_while_untapped(node: Node, build: Build) -> Ability:
    """ "As long as this creature is untapped, all damage that would be dealt to you by
    artifacts is dealt to this creature instead" (CR 614.9)."""
    node.expect("mode", {"type": "Mandatory"})
    for key in ("execute", "damage_modification", "valid_card"):
        node.expect(key, None)
    node.expect("condition", {"type": "SourceTappedState", "tapped": False})
    node.expect("redirect_target", {"type": "SelfRef"}, required=True)
    node.expect("damage_target_filter", {"Player": {"player": {"type": "Controller"}}})
    node.expect("shield_kind", ALL_PREVENTED)
    text = said(node, build)
    build.uses.add("use vellum_card::Recipients;")
    scope = node.take("combat_scope")
    if scope not in COMBAT or (" combat damage " in text) != (scope == "CombatOnly"):
        raise reject("replacement.combat_scope", f"{scope!r}")
    if not UNTAPPED.match(text):
        raise reject("replacement.description", "not 'as long as ~ is untapped'")
    source = node.take("damage_source_filter")
    if source is None or " by " not in text:
        raise reject("replacement.damage_source_filter", "the text names a source")
    by = filtered(source, build, other=False)
    build.description = ""
    build.uses.add("use vellum_card::Replaced;")
    return Ability(
        "Ability::replacing(&Replacement::redirects_damage_matching(&DamageMatch { "
        f"source: {by}, to: Some(Recipients::Players(Players::You)), "
        f"combat: {COMBAT[scope]}, ..DamageMatch::ANY }}, Objects::This))"
        ".only_if(&Condition::Not(&Condition::Matches(Objects::This, Filter::Tapped)))"
    )


def prevented_with_full_party(node: Node, build: Build) -> Ability:
    """ "As long as you have a full party, prevent all damage that would be dealt to
    equipped creature" (CR 700.8: a full party is four)."""
    node.expect("mode", {"type": "Mandatory"})
    for key in ("execute", "damage_modification", "redirect_target"):
        node.expect(key, None)
    node.expect("damage_source_filter", None)
    node.expect("damage_target_filter", None)
    node.expect("combat_scope", None)
    node.expect("shield_kind", ALL_PREVENTED, required=True)
    text = said(node, build)
    host = {
        "type": "Typed",
        "type_filters": ["Creature"],
        "controller": None,
        "properties": [{"type": "EquippedBy"}],
    }
    node.expect("valid_card", host, required=True)
    full: Json = {
        "type": "OnlyIfQuantity",
        "lhs": PARTY,
        "comparator": "GE",
        "rhs": {"type": "Fixed", "value": 4},
    }
    node.expect("condition", full, required=True)
    if not text.startswith("As long as you have a full party, prevent all damage "):
        raise reject("replacement.description", "not 'a full party'")
    test = condition({**full, "type": "QuantityComparison"}, build)
    ability = damage_ability(
        "to: Some(Recipients::Permanents(Objects::AttachedTo))", "None", build
    )
    return Ability(f"{ability}.only_if(&{test})")


def effect_of(node: Node) -> object:
    execute = node.fields.get("execute")
    effect = cast(Json, execute).get("effect") if isinstance(execute, dict) else None
    return cast(Json, effect).get("type") if isinstance(effect, dict) else None


def moved(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        text = node.fields.get("description")
        kind = effect_of(node)
        if kind == "RevealFromHand" and node.fields.get("condition") is None:
            return reveal_or_control(node, build)
        if (
            kind == "ChangeZone"
            and node.fields.get("valid_card") == {"type": "SelfRef"}
            and isinstance(text, str)
            and text.endswith(DIES)
            and cast(Json, node.fields["execute"]).get("sub_ability") is None
        ):
            return this_dies_to_exile(node, build)
        return previous(node, build)  # type: ignore[operator]

    return read


def damage(previous: object) -> object:
    def read(node: Node, build: Build) -> Ability:
        test = node.fields.get("condition")
        kind = cast(Json, test).get("type") if isinstance(test, dict) else None
        if kind == "SourceTappedState" and node.fields.get("redirect_target"):
            return redirected_while_untapped(node, build)
        subject = node.fields.get("valid_card")
        if (
            kind == "OnlyIfQuantity"
            and cast(Json, test).get("lhs") == PARTY
            and isinstance(subject, dict)
            and {"type": "EquippedBy"}
            in items(cast(Json, subject).get("properties", []))
        ):
            return prevented_with_full_party(node, build)
        return previous(node, build)  # type: ignore[operator]

    return read


REPLACEMENTS.register("GainLife", gain_life)
REPLACEMENTS.readers["Moved"] = moved(REPLACEMENTS.readers["Moved"])  # type: ignore[assignment]
REPLACEMENTS.readers["DamageDone"] = damage(REPLACEMENTS.readers["DamageDone"])  # type: ignore[assignment]
