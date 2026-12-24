"""The start of an activated or loyalty ability's rule text in XMage, which its
`activateAbility` matches."""

from __future__ import annotations

import re

from typing import TYPE_CHECKING, cast

from .mana_symbols import (
    SELF_REFERENCE,
    cut_card_name,
    nonmana_paragraphs,
    rule_start,
    shared_start,
    typecycling_line,
    word_prefix,
)

if TYPE_CHECKING:
    from .card_facts import Cards

Json = dict[str, object]

# How many words of an ability's effect follow its cost in the text that names it: enough to
# tell two abilities of one cost apart, but not past a sentence's end (XMage's reminders).
EFFECT_WORDS = 3

# XMage's max speed ability grants the ability printed after the word while its controller's
# speed is 4, and the granted ability's own rule text has no word before its cost.
GRANTING_WORD = "Max speed"


def rule_text(cards: Cards, card: str, how: str, index: int) -> str | None:
    """`Cards.ability_text` of the ability a scenario activates of `card` as `{how: index}`."""
    ability = cards.ability(card, how, index)
    if ability is None:
        return None
    cost = cast(Json, ability.get("cost", {}))
    parts = cast(list[Json], cost.get("parts", []))
    if ability.get("reconfigure") == "Unattach":
        # XMage's rule text of reconfigure's second ability, which no Oracle paragraph
        # prints: "{2}: Unattach this permanent."
        return f"{cost.get('mana', '')}: Unattach"
    if ability.get("craft"):
        # XMage's rule text of craft is its keyword line, "Craft with creature {4}{B}".
        return "Craft with"
    if ability.get("channel"):
        # XMage's selector matches the raw HTML ability word and printed cost.
        return f"<i>Channel</i> &mdash; {cost['mana']}, Discard this card"
    paragraphs = cards.paragraphs(cards.written_on(card, how))
    if typecycling := typecycling_line(
        ability, cost, parts, paragraphs, cards.abilities(card)
    ):
        return typecycling
    start = rule_start(ability, cost, parts)
    if start is None:
        return None
    text, oracle = start
    if not text.endswith(":"):
        # XMage writes a flavor or ability word before this cost too, as
        # "<i>Fateful Bite</i> &mdash; {2}, Sacrifice {this}:".
        found = paragraphs
        starting = [
            p[len(word) + len(" \u2014 ") :] if word else p
            for p in nonmana_paragraphs(found)
            if (word := word_prefix(p, oracle)) or p.startswith(oracle)
        ]
        if len(starting) > 1:
            # Two abilities open with the same words: XMage's text goes on to the
            # colon and the effect's first words.
            own = shared_start(ability, cards.abilities(card), starting)
            if own is None:
                return None
            rest, _, effect = own[len(oracle) :].partition(": ")
            # XMage writes the card's reference to itself in a cost as "{this}".
            rest = SELF_REFERENCE.sub(" {this}", rest)
            effect = re.sub(r"^[Tt]his \w+", "{this}", effect)
            effect = SELF_REFERENCE.split(effect, maxsplit=1)[0]
            name = cards.printed_name(cards.written_on(card, how))
            first = cut_card_name(effect, name).split()[:EFFECT_WORDS]
            return " ".join([f"{text}{rest}:", *first]).split(". ")[0]
        words = {word_prefix(p, oracle) for p in found if oracle in p}
        word = words.pop() if len(words) == 1 else None
        return (
            text if word in (None, GRANTING_WORD) else f"<i>{word}</i> &mdash; {text}"
        )
    # A full cost ends at its colon, where another permanent's ability of the same cost
    # would match too, as a land's "{T}: Add" does an ability "{T}: Draw", or Teferi's
    # "+1:" does Jace's. XMage's rule text goes on as the ability's Oracle text does:
    # its first words tell them apart.
    written = []
    for p in nonmana_paragraphs(cards.paragraphs(cards.written_on(card, how))):
        if p.startswith(f"{oracle} "):
            written.append(p)
        elif word := word_prefix(p, f"{oracle} "):
            # XMage writes a flavor or ability word first: "<i>Search the Room</i> &mdash;".
            written.append(p[len(word) + len(" \u2014 ") :])
            if word != GRANTING_WORD:
                text = f"<i>{word}</i> &mdash; {text}"
    shared = len(written) > 1
    if shared:
        own = shared_start(ability, cards.abilities(card), written)
        written = [own] if own is not None else []
    if len(written) != 1:
        return None
    rest = written[0][len(oracle) :]
    effect = SELF_REFERENCE.split(rest, maxsplit=1)[0]
    if shared and not effect.strip() and SELF_REFERENCE.search(rest):
        # "{B}: This creature gets +1/+1": XMage writes "{this}" for the reference.
        effect = " {this}" + SELF_REFERENCE.split(rest, maxsplit=1)[1]
    # XMage's rule text keeps `{this}` or uses the full name where Oracle text names it.
    effect = cut_card_name(effect, cards.printed_name(cards.written_on(card, how)))
    return " ".join([text, *effect.split()[:EFFECT_WORDS]]).split(". ")[0]
