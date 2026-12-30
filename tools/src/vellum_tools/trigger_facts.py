"""Recognize the ability named by an oracle script that orders triggers."""

import re
from typing import cast

from .card_facts import Cards, Json, Unsupported

# Casting keywords that supply their own enters trigger: CR 702.74a, evoke: "When this
# permanent enters, if its evoke cost was paid, its controller sacrifices it";
# CR 702.175a, offspring: "When this permanent enters, if its offspring cost was paid,
# create a token that's a copy of it, except it's 1/1";
# CR 702.157a, squad: "When this creature enters, if its squad cost was paid, create a token
# that’s a copy of it for each time its squad cost was paid."
KEYWORD_TRIGGERS: frozenset[str] = frozenset({"Evoke", "Offspring", "Squad"})

# Gift's enters trigger on a permanent (CR 702.174b): "When this permanent enters, if its gift
# cost was paid, [effect]." What it does depends on the gift, so the card's description marks
# it (`gift`) rather than naming its instruction. Forge names it by its keyword, and XMage by
# its trigger phrase (`xmage_java.trigger_order_choice`).
GIFT = "Gift"

# Enlist's reflexive trigger (CR 702.154a). Neither oracle names its keyword: Forge describes it
# as `FORGE_ENLIST`, and XMage by what it does (`xmage_java.trigger_order_choice`).
ENLIST = "Enlist"
FORGE_ENLIST = "When you do, add its power to this creature's until end of turn"

# How a triggered ability's Oracle text starts: its trigger word and the card's reference to
# itself, which XMage's rule text writes as `{this}`.
TRIGGER_START: re.Pattern[str] = re.compile(r"^(When|Whenever|At) (this \w+|.+?) ")
# The ability word or flavor word printed before a trigger, "Three Autostubs — Whenever ...". It has
# no rules meaning (CR 207.2c), and both harnesses leave it out of the text they compare.
ABILITY_WORD: re.Pattern[str] = re.compile(r"^[^—.]+ — (?=(?:When|Whenever|At) )")
THIS_TRIGGER: re.Pattern[str] = re.compile(r"^(When|Whenever|At) this \w+ ")


def is_batched_trigger(cards: Cards, card: str, index: int) -> bool:
    """Whether this ability listens once for a simultaneous group of zone changes."""
    ability = cards.ability(card, "Own", index)
    return ability is not None and ability.get("batched_trigger") is True


def xmage_trigger_text(text: str, card: str) -> str:
    """XMage uses {this} for a trigger that names its own card or uses its short name, in its event
    ("When Monoxa enters") or as the last word after it ("Whenever you roll a 3 or higher, Monoxa").
    """
    names = {card, card.partition(", ")[0]}
    for name in sorted(names, key=len, reverse=True):
        text = re.sub(rf"^(When|Whenever|At) {re.escape(name)} ", r"\1 {this} ", text)
        text = re.sub(rf", {re.escape(name)}$", ", {this}", text)
    return THIS_TRIGGER.sub(r"\1 {this} ", text)


def trigger_keyword(ability: Json) -> str | None:
    """The keyword that provides a trigger with no printed paragraph of its own."""
    if ability.get("gift"):
        return GIFT
    paid = ability.get("trigger_if_paid")
    return paid if isinstance(paid, str) and paid in KEYWORD_TRIGGERS else None


def first_trigger_text(cards: Cards, card: str) -> str | None:
    """Where `card` has two triggered abilities on one event, which wait together, the
    start of XMage's text of Vellum's first of them by index, which a TriggerOrder answer
    naming the card puts on the stack first: XMage tells the two apart by their text. None
    where the card has no two such triggers, or where Vellum's first is the trigger a
    casting keyword (`KEYWORD_TRIGGERS`) or prowess gives, which XMage lists first too.

    Otherwise Vellum's first is the card's first written trigger, as triggers that keywords
    give have no paragraph of their own, and XMage's rule text for it starts as its Oracle
    text does, with the card's reference to itself written `{this}`. The text runs to the
    word after the trigger's comma, or to the comma where the card's name follows it, which
    XMage writes as `{this}` or "it"."""
    triggers = [a for a in cards.abilities(card) if a["kind"] == "Triggered"]
    events = [a.get("trigger") for a in triggers]
    repeated = [a for a in triggers if events.count(a.get("trigger")) > 1]
    if not repeated:
        return None
    paragraphs = cards.oracle.get(card, "").split("\n")
    does = [i["kind"] for i in cast(list[Json], repeated[0].get("instructions", []))]
    if (
        trigger_keyword(repeated[0])
        or (does == ["Modify"] and any(p.startswith("Prowess") for p in paragraphs))
        or (
            does == ["AddManaKept"]
            and any(p.startswith("Firebending") for p in paragraphs)
        )
    ):
        return None
    written = next((p for p in paragraphs if TRIGGER_START.match(p)), None)
    if written is None:
        raise Unsupported(f"ordering two triggers of {card} on one event")
    text = xmage_trigger_text(written, card)
    # A card that refers to itself by neither its name nor "this creature".
    if text == written and not repeated[0].get("batched_trigger"):
        text = TRIGGER_START.sub(r"\1 {this} ", written, count=1)
    trigger, comma, rest = text.partition(", ")
    if not comma:
        raise Unsupported(f"ordering two triggers of {card} on one event")
    if rest.startswith((f"{card} ", f"{card.partition(', ')[0]} ")):
        return f"{trigger},"
    return f"{trigger}, {rest.split(' ')[0]}"


def _prowess(cards: Cards, card: str) -> Json | None:
    """The first ability of `card` that only changes a permanent, where its text says "Prowess":
    a keyword that the facts do not name."""
    if not any(p.startswith("Prowess") for p in cards.oracle.get(card, "").split("\n")):
        return None
    for ability in cards.abilities(card):
        does = [i["kind"] for i in cast(list[Json], ability.get("instructions", []))]
        if ability["kind"] == "Triggered" and does == ["Modify"]:
            return ability
    return None


def _firebending(cards: Cards, card: str) -> Json | None:
    """The first triggered ability of `card` that adds kept mana, where its text says
    "Firebending": a keyword that the facts do not name."""
    if not any(
        p.startswith("Firebending") for p in cards.oracle.get(card, "").split("\n")
    ):
        return None
    for ability in cards.abilities(card):
        does = [i["kind"] for i in cast(list[Json], ability.get("instructions", []))]
        if ability["kind"] == "Triggered" and does == ["AddManaKept"]:
            return ability
    return None


def _enlist(cards: Cards, card: str) -> Json | None:
    """The reflexive trigger of `card` that only changes a permanent, where its text says "Enlist"
    (CR 702.154a): a keyword that the facts do not name."""
    if not any(p.startswith("Enlist") for p in cards.oracle.get(card, "").split("\n")):
        return None
    for ability in cards.abilities(card):
        does = [i["kind"] for i in cast(list[Json], ability.get("instructions", []))]
        if ability.get("trigger") == "Reflexive" and does == ["Modify"]:
            return ability
    return None


def _ravenous(cards: Cards, card: str) -> Json | None:
    """The first triggered ability of `card`, the one that draws a card, where its text says
    "Ravenous" (CR 702.156a): a keyword that the facts do not name."""
    if not any(
        p.startswith("Ravenous") for p in cards.oracle.get(card, "").split("\n")
    ):
        return None
    return next((a for a in cards.abilities(card) if a["kind"] == "Triggered"), None)


def _is_ward(ability: Json) -> bool:
    """Whether `ability` is ward (CR 702.21a), a trigger whose paragraph starts with the keyword."""
    does = [i["kind"] for i in cast(list[Json], ability.get("instructions", []))]
    return ability["kind"] == "Triggered" and does == ["Ward"]


def trigger_selector(cards: Cards, card: str, index: int) -> tuple[str, bool]:
    """The start of a written trigger, or the casting keyword that supplies it."""
    triggers = [a for a in cards.abilities(card) if a["kind"] == "Triggered"]
    ability = next((a for a in triggers if a["index"] == f"Own {index}"), None)
    if ability is None:
        raise Unsupported(f"ordering trigger {index} of {card}")
    keyword = trigger_keyword(ability)
    if keyword is not None:
        return keyword, True
    prowess = _prowess(cards, card)
    if ability is prowess:
        return "Prowess", True
    firebending = _firebending(cards, card)
    if ability is firebending:
        return "Firebending", True
    enlist = _enlist(cards, card)
    if ability is enlist:
        return ENLIST, True
    ravenous = _ravenous(cards, card)
    if ability is ravenous:
        return "Ravenous", True
    written = [
        a
        for a in triggers
        if trigger_keyword(a) is None
        and a is not prowess
        and a is not firebending
        and a is not enlist
        and a is not ravenous
        and (a is ability or not _is_ward(a))
    ]
    heads = [i for i, a in enumerate(written) if not a.get("shares_paragraph")]
    paragraphs = [
        text
        for line in cards.oracle.get(card, "").splitlines()
        if TRIGGER_START.match(text := ABILITY_WORD.sub("", line))
    ]
    if len(heads) != len(paragraphs):
        raise Unsupported(f"matching trigger {index} of {card} to its Oracle text")
    position = written.index(ability)
    paragraph = sum(head <= position for head in heads) - 1
    if paragraph < 0:
        raise Unsupported(f"matching trigger {index} of {card} to its Oracle text")
    text = paragraphs[paragraph]
    other = paragraphs[:paragraph] + paragraphs[paragraph + 1 :]
    trigger, comma, effect = text.partition(",")
    prefix = trigger + comma
    # An effect that starts with the card's short name is written another way by XMage, so the
    # event alone tells the ability apart where it can.
    names_itself = effect.split()[:1] == card.split()[:1]
    if names_itself and not any(p.startswith(prefix) for p in other):
        return prefix, False
    for word in effect.split():
        prefix += " " + word
        if not any(p.startswith(prefix) for p in other):
            return prefix, False
    raise Unsupported(f"distinguishing trigger {index} of {card} by text")


def forge_trigger_pick(cards: Cards, pick: dict[str, object]) -> dict[str, object]:
    """Add the keyword or text the Forge harness uses to identify this trigger."""
    card = cast(str, pick["card"])
    index = cast(int, pick["ability"])
    selector, keyword = trigger_selector(cards, card, index)
    pick = dict(pick)
    if selector == ENLIST and keyword:
        pick["text"] = pick["named_text"] = FORGE_ENLIST
    elif keyword:
        pick["keyword"] = selector
    else:
        pick["text"] = selector
        if is_batched_trigger(cards, card, index):
            pick["batched_trigger"] = True
        pick["named_text"] = THIS_TRIGGER.sub(rf"\1 {card} ", selector)
    return pick
