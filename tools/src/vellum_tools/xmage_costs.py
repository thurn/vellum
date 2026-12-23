"""The XMage exporter's answers to a choice of costs that XMage asks and Vellum settles
itself, as "blight 2 or pay {1}" where only blight can be paid, and the text of the cost an
activated ability starts with, which XMage's `activateAbility` matches."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING, cast

from .card_facts import EFFECT_WORDS, Cards, Json
from .mana_symbols import SELF_REFERENCE, cost_text, equip_line
from . import xmage_classes

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def settled_blight(exporter: Exporter, action: Json, p: Position) -> None:
    """XMage's `OrCost` asks "Blight N or pay {M}?" wherever a creature can be blighted, and
    Vellum asks only where both can be paid: where it did not ask, it blighted, so answer yes.
    Its own answer, where it asked, follows the cast."""
    card, face = cast(str, action["card"]), cast(int, action["face"])
    if (
        not exporter.cards.blight_first(card, face)
        or p.creatures[cast(int, action["player"])] == 0
    ):
        return
    who = exporter.player(action["player"])
    at = exporter.index + 1
    while at < len(exporter.actions) and exporter.actions[at]["action"] == "Answer":
        if exporter.trace[at].kind == "Priority":
            break
        if exporter.trace[at].purpose == "cost-choice":
            return
        at += 1
    exporter.emit(f"setChoice({who}, true);")


def ability_text(cards: Cards, card: str, how: str, index: int) -> str | None:
    """The start of an activated ability's rule text in XMage, which `activateAbility`
    matches (`Cards.ability_text`). XMage's rule text of unearth, embalm and eternalize
    starts with the keyword and its cost, "Unearth {B}", where its Oracle text's reminder
    says what the ability does. Of a card with several equip lines, the line names one:
    "Equip legendary creature {3}" (CR 702.6c)."""
    ability = cards.ability(card, how, index) or {}
    if keyword := ability.get("graveyard_keyword"):
        cost = cast(Json, ability.get("cost", {}))
        return f"{keyword} {cost.get('mana', '')}"
    text = cards.ability_text(card, how, index) or granted_text(
        cards, card, how, ability
    )
    if text is not None and text.startswith("Equip "):
        return equip_line(cards.paragraphs(cards.written_on(card, how)), text) or text
    return text


def granted_text(cards: Cards, card: str, how: str, ability: Json) -> str | None:
    """The start of the text of an ability one card grants, which its Oracle text says in
    quotation marks: `Equipped creature has "{1}, {T}: Tap target creature. ..."`. XMage's
    rule text of the granted ability is what the marks enclose."""
    if how != "Granted" or ability.get("kind") != "Activated":
        return None
    cost = cast(Json, ability.get("cost", {}))
    text = cost_text(ability, cost, cast(list[Json], cost.get("parts", [])))
    if text is None or not text.endswith(":"):
        return None
    quoted = [
        p.partition(f'"{text} ')[2]
        for p in cards.paragraphs(cards.written_on(card, how))
        if f'"{text} ' in p
    ]
    if len(quoted) != 1:
        return None
    effect = SELF_REFERENCE.split(quoted[0], maxsplit=1)[0]
    first = effect.partition(". ")[0].rstrip('."')
    return " ".join([text, *first.split()[:EFFECT_WORDS]])


def unasked_soulshift_yes(oracle: str) -> bool:
    """Whether `oracle` has soulshift and no other `may` clause outside reminder text.

    XMage's `SoulshiftAbility` omits `optional = true`, so it never asks `chooseUse`
    when returning the targeted Spirit card; skipping only `Yes` keeps `No` visible.
    """
    if re.search(r"(?m)^Soulshift \d+\b", oracle) is None:
        return False
    rules = re.sub(r"\([^)]*\)", "", oracle).lower()
    return re.search(r"\bmay\b", rules) is None


def puts_hand_card_by_choice(source: str | None) -> bool:
    """Whether XMage's class for `source` uses `PutCardFromHandOntoBattlefieldEffect`, which
    reads the hand card from the choice queue (`setChoice`) rather than the target queue
    (`addTarget`, as `ShowAndTellEffect` does).
    """
    return source is not None and xmage_classes.uses(
        source, "PutCardFromHandOntoBattlefieldEffect"
    )


def puts_hand_card_without_asking(exporter: Exporter, source: str | None) -> bool:
    """Whether XMage's class for `source`, or for a card spliced onto it, puts a creature card
    from the hand onto the battlefield with `PutCardIntoPlayWithHasteAndSacrificeEffect`.
    """
    if source is None:
        return False
    names = [source, *exporter.hand_cards.spliced.get(source, [])]
    return any(
        xmage_classes.uses(name, "PutCardIntoPlayWithHasteAndSacrificeEffect")
        for name in names
    )
