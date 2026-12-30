"""Casts the XMage exporter makes with an ability of the card itself, from the graveyard or
exile: flashback, harmonize, beam me up and a foretold card's "Foretell {cost}". Also the
casts from the top of a library that XMage asks nothing about."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING, cast

from .additional_costs import taps_as_cost
from .card_facts import FREE, Cards, Json, Unsupported
from .casting_facts import GRANTED_HARMONIZE
from .given_costs import given_keyed
from . import xmage_costs
from .xmage_java import activate_on_stack, java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import ObjectPayment, Position


def land_selector(ex: Exporter, action: Json, p: Position, name: str) -> str:
    """Name the zone so XMage can distinguish playable copies of the same land."""
    if p.cast_from is None:
        # Old traces named the land but omitted its source zone. A resolved
        # permission to play an exiled card can make both copies playable.
        for earlier, before in zip(ex.actions[: ex.index], ex.trace[: ex.index]):
            if earlier["action"] != "Resolve" or not before.stack:
                continue
            top = before.stack[-1]
            if top["controller"] != action["player"]:
                continue
            card = cast(str, top["name"])
            if "may play" in ex.cards.oracle.get(card, "").lower() and any(
                {i["kind"] for i in cast(list[Json], a.get("instructions", []))}
                >= {"Exile", "PermitCast"}
                for a in ex.cards.abilities(card)
            ):
                raise Unsupported(
                    f"playing {name} after an exile permission without a recorded land zone"
                )
        return name
    zone = "EXILED" if p.cast_from == "Exile" else p.cast_from.upper()
    return f"{name}\t{zone}"


def own_ability_cast(ex: Exporter, action: Json, p: Position, face: int) -> bool:
    """Casts a card for an option XMage activates as an ability of its own — a foretold
    card's foretell cost, a harmonize or beam me up cost, or a card's printed flashback
    cost, or one that an effect gave it — and says whether it did."""
    card = cast(str, action["card"])
    costs = cast(int, action["costs"])
    given = given_keyed(ex.cards, card, costs)
    if given is not None and given[0] == "Flashback":
        own_graveyard_cast(ex, action, p, "granted flashback", f"Flashback {given[1]}")
        return True
    if costs == GRANTED_HARMONIZE:
        harmonize(ex, action, p, ex.faces.mana_cost[ex.cards.cast_face(card, face)])
        return True
    for keyword, cast_with in (
        ("Foretell", foretold),
        ("Harmonize", harmonize),
        ("Flashback", printed_flashback),
        ("BeamMeUp", beam_me_up),
    ):
        bit = ex.cards.casting_bit(card, keyword, face)
        if bit is not None and costs & (1 << bit):
            if costs != 1 << bit:
                raise Unsupported(
                    f"{keyword.lower()} of {card} with another casting option"
                )
            cast_with(ex, action, p)
            return True
    return False


def plot_top(ex: Exporter, action: Json, p: Position) -> None:
    """Plots the top card of a library for its mana cost, with an ability XMage gives the card
    and names as it does a printed plot ability."""
    who = ex.player(action["player"])
    card = cast(str, action["card"])
    ex.prepare(who, p)
    ex.pay(who, p, None)
    ex.plotted.add(card)
    text = f"{card}\tPlot {ex.faces.mana_cost[card]}"
    ex.emit(activate_on_stack(ex.at(p), who, text, p.spell_on_top()))


def using_plot(ex: Exporter, action: Json) -> str:
    """What XMage's name of a cast adds for a plotted card. A card is plotted by a special action,
    or as the spell it was cast as resolves, where a permanent says so: once its caster has cast
    every copy they started with in hand, the next cast is of one that became plotted.
    """
    card, seat = cast(str, action["card"]), cast(int, action["player"])
    plots_spells = any(
        ability.get("plots_spells")
        for name in ex.cards.faces
        for ability in ex.cards.abilities(name)
    )
    if plots_spells:
        players = cast(list[Json], ex.setup["players"])
        held = cast(list[str], players[seat].get("hand", [])).count(card)
        if 0 < held <= ex.casts[seat, card] and not action["costs"]:
            ex.plotted.add(card)
        ex.casts[seat, card] += 1
    return " using Plot" if card in ex.plotted else ""


def harmonize(
    ex: Exporter, action: Json, p: Position, granted: str | None = None
) -> None:
    """Casts a card from its owner's graveyard for its harmonize cost, printed on it or
    `granted` by an effect, which XMage activates as the card's "Harmonize {cost}" ability. XMage asks whether to tap a creature and which
    as the cost is found, which the "tap-cost" answer that follows queues ([`tap_cost`]). Its
    targets follow in the target queue."""
    who = ex.player(action["player"])
    card = cast(str, action["card"])
    found = re.search(r"Harmonize (\{[^\s(]*)", ex.faces.oracle.get(card, ""))
    cost = granted or (found.group(1) if found else None)
    if cost is None or p.stack:
        raise Unsupported(f"harmonize cast of {card} onto a stack")
    ex.prepare(who, p, starts=True)
    ex.pay(who, p, None)
    text = java_string(f"Harmonize {cost}")
    ex.emit(f"activateAbility({ex.at(p)}, {who}, {text});")


def tap_cost(ex: Exporter, who: str, p: Position, card: str | None, spell: str) -> None:
    """Answers a creature tap as part of casting a spell. Conspire already queued whether
    to pay the cost. Harmonize asks whether to tap a creature, then chooses it and taps it.
    """
    if card is None:
        ex.emit(f"setChoice({who}, false);")
        return
    name = java_string(p.object_name(card))
    if taps_as_cost(ex.cards, spell) or (
        p.paying_objects and p.stack and not p.stack[-1]["spell"]
    ):
        # A required cost to cast or activate: XMage asks which permanent, with no yes or no first.
        ex.emit(f"setChoice({who}, {name});")
        return
    if ex.conspire_taps_pending:
        ex.conspire_taps_pending -= 1
        ex.emit(f"setChoice({who}, {name});")
        return
    ex.emit(f"setChoice({who}, true);")
    ex.emit(f"setChoice({who}, {name});")
    ex.emit(f"setChoice({who}, {name});")


def graveyard_used_up(
    ex: Exporter, action: Json, p: Position, source: str | None
) -> bool:
    """Whether `source` targets cards "from a single graveyard" and the last one chosen, a card
    that only one player's graveyard started with, leaves no other card there to choose.
    """
    if source is None:
        return False
    left = p.graveyard_cards
    if left is None:
        return False
    if "single graveyard" not in ex.faces.oracle.get(source, ""):
        return False
    pick = cast(Json, action["pick"])
    if "card" not in pick:
        return False
    name = p.object_name(cast(str, pick["card"]))
    players = cast("list[Json]", ex.setup["players"])
    owners = [
        i
        for i, player in enumerate(players)
        if name in cast("list[object]", player["graveyard"])
    ]
    return len(owners) == 1 and left[owners[0]] == ex.targets_announced


def foretold(ex: Exporter, action: Json, p: Position) -> None:
    """Casts a foretold card from exile for its foretell cost, which XMage activates as the
    card's "Foretell {cost}" ability (it is a spell ability that works from exile once the
    card is foretold). Its targets follow in the target queue."""
    who = ex.player(action["player"])
    card = cast(str, action["card"])
    found = re.search(r"Foretell (\{[^\s(]*)", ex.faces.oracle.get(card, ""))
    if found is None or p.stack:
        raise Unsupported(f"foretold cast of {card} without a foretell cost")
    ex.prepare(who, p, starts=True)
    ex.pay(who, p, None)
    text = java_string(f"Foretell {found.group(1)}")
    ex.emit(f"activateAbility({ex.at(p)}, {who}, {text});")


def _flashback_prefix(oracle: str) -> str | None:
    """The prefix of XMage's `FlashbackAbility.toString()` for a card's printed flashback
    ability. `CastFromGraveyardAbility` sets `name` to `"Flashback " + cost.getText()`, so
    a mana or mana-plus-other cost usually starts with `"Flashback {mana}"`. XMage
    constructs flashback with a variable sacrifice from the sacrifice cost first."""
    if re.search(r"(?m)^Flashback—(?:\{[^}]+\})+, Sacrifice X\b", oracle):
        return "Flashback Sacrifice X "
    mana = re.search(r"(?m)^Flashback(?: |—)(\{[^\s(,.]*)", oracle)
    if mana is not None:
        return f"Flashback {mana.group(1)}"
    if re.search(r"(?m)^Flashback—", oracle) is not None:
        return "Flashback "
    return None


def beam_me_up(ex: Exporter, action: Json, p: Position) -> None:
    """Casts a card from its owner's graveyard for its beam me up cost, which XMage activates as
    the card's "Beam me up {cost}" ability. The creature returned to hand follows in the player's
    choices, and the targets in the target queue."""
    card = cast(str, action["card"])
    found = re.search(r"Beam me up (\{[^\s(]*)", ex.faces.oracle.get(card, ""))
    if found is None:
        raise Unsupported(f"beam me up cast of {card} without a beam me up cost")
    own_graveyard_cast(ex, action, p, "beam me up", f"Beam me up {found.group(1)}")


def printed_flashback(ex: Exporter, action: Json, p: Position) -> None:
    """Casts a card from its owner's graveyard for its own printed flashback cost, which
    XMage activates as the card's `FlashbackAbility` rather than `Cast <card>`. Targets and
    non-mana cost choices follow in the player's queues."""
    card = cast(str, action["card"])
    face_name = ex.cards.cast_face(card, cast(int, action["face"]))
    prefix = _flashback_prefix(ex.faces.oracle.get(face_name, ""))
    if prefix is None:
        raise Unsupported(f"printed flashback of {card} without a flashback cost")
    own_graveyard_cast(ex, action, p, "printed flashback", prefix)


def own_graveyard_cast(
    ex: Exporter, action: Json, p: Position, way: str, prefix: str
) -> None:
    """Casts a card from its owner's graveyard with the ability of its own whose text starts with
    `prefix`. `way` names the ability where the cast is refused."""
    who = ex.player(action["player"])
    card = cast(str, action["card"])
    face = cast(int, action["face"])
    if ex.cards.targets_in_cast(card, face) or ex.cards.targets_abilities(card, face):
        raise Unsupported(f"{way} of {card} with inline cast targets")
    if p.stack and p.spell_on_top() is None:
        raise Unsupported(f"{way} of {card} onto a stack of abilities")
    ex.prepare(who, p, starts=True)
    ex.pay(who, p, None)
    ex.emit(activate_on_stack(ex.at(p), who, f"{card}\t{prefix}", p.spell_on_top()))


def flashback(ex: Exporter, action: Json, p: Position, face: str) -> None:
    """Casts a card with flashback for its mana cost (Snapcaster Mage), or for the cost the
    effect that granted it says (Iroh, Grand Lotus's Lesson cards), from its owner's graveyard, which XMage activates as the card's "Flashback {cost}" ability. A split card's
    `face` is the half cast, whose own cost names the ability. Its targets follow in the
    target queue. Onto a stack, it is unsupported: the ability that granted flashback
    resolved in the same Vellum action as what put it there, where XMage's commands resolve
    one object at a time."""
    who = ex.player(action["player"])
    card = cast(str, action["card"])
    if action["costs"]:
        raise Unsupported(f"flashback of {card} with a casting option")
    if p.stack:
        raise Unsupported(f"flashback of {card} onto a stack")
    cost = p.flashback_costs.get(card, ex.faces.mana_cost[face])
    text = java_string(f"Flashback {cost}")
    ex.prepare(who, p, starts=True)
    ex.pay(who, p, None)
    xmage_costs.phyrexian_life(ex, who, cost)
    ex.emit(f"activateAbility({ex.at(p)}, {who}, {text});")


def enlist(ex: Exporter, who: str, p: Position, card: str | None) -> None:
    """Answers XMage's enlist confirmation and optional creature pick (CR 702.154a)."""
    if card is not None:
        ex.emit(f"setChoice({who}, true);")
        ex.emit(f"setChoice({who}, {java_string(p.object_name(card))});")
    else:
        ex.emit(f"setChoice({who}, false);")


def object_only_payment(who: str, payment: ObjectPayment) -> list[str]:
    """Queue the object picks for XMage's automatic no-mana payment.

    Convoke asks for creatures through the target queue and delve asks for cards
    through the choice queue. XMage can therefore replay both even when it asks
    about them in a different order.
    """
    if payment.taps or payment.mana:
        raise Unsupported("a no-mana spell with a recorded mana payment")
    if any(color is not None for _, color in payment.objects):
        raise Unsupported(
            "an explicit convoke color in XMage's automatic no-mana payment"
        )
    return [
        *(f"addTarget({who}, {java_string(card)});" for card, _ in payment.objects),
        *(f"setChoice({who}, {java_string(card)});" for card in payment.delve),
    ]


def asked_costs(cards: Cards, costs: int) -> int:
    """The casting options among `costs` that XMage asks about. A spell cast from the top of a
    library, or from among the cards a permanent exiled, for life rather than its mana cost has no
    other way to be cast from there, so XMage
    pays the life without offering a menu, where Vellum names the cost as it does any that a rule
    gives (`Castings::FREE`)."""
    for_life = any(
        a.get("casts_for_life")
        or any(
            i.get("rule") == "CastFromLibraryTopForLife"
            for i in cast(list[Json], a.get("instructions", []))
        )
        for card in cards.faces
        for a in cards.abilities(card)
    )
    return costs & ~FREE if for_life else costs
