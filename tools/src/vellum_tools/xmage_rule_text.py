"""The start of an activated or loyalty ability's rule text in XMage, which its
`activateAbility` matches."""

from __future__ import annotations

import re

from typing import TYPE_CHECKING, cast

from .mana_symbols import (
    SELF_REFERENCE,
    after_card_name,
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
        # prints: "{2}: Unattach this permanent." A cost that is more than mana is read from
        # the keyword's line, "Reconfigure\u2014Pay {2} or {E}{E}{E}.".
        paid = cast(str, cost.get("mana", ""))
        if parts:
            lines = cards.paragraphs(cards.written_on(card, how))
            line = next(p for p in lines if p.startswith("Reconfigure\u2014"))
            paid = line.removeprefix("Reconfigure\u2014").split(".", 1)[0]
        return f"{paid}: Unattach"
    if ability.get("craft"):
        # XMage's rule text of craft is its keyword line, "Craft with creature {4}{B}".
        return "Craft with"
    if ability.get("mana_keyword"):
        # XMage's rule text starts with the keyword's line too, "Aura swap {2}{U}".
        return f"{ability['mana_keyword']} {cost.get('mana', '')}"
    if ability.get("channel"):
        # XMage's selector matches the raw HTML ability word and printed cost.
        return f"<i>Channel</i> &mdash; {cost['mana']}, Discard this card"
    paragraphs = cards.paragraphs(cards.written_on(card, how))
    if typecycling := typecycling_line(
        ability, cost, parts, paragraphs, cards.abilities(card)
    ):
        return typecycling
    if ability.get("kind") == "Activated" and (
        attach := attach_text(ability, cost, paragraphs)
    ):
        return attach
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
            line = " ".join([f"{text}{rest}:", *first]).split(". ")[0]
            word = next(
                (word_prefix(p, own) for p in found if p.endswith(f" \u2014 {own}")),
                None,
            )
            return (
                line
                if word in (None, GRANTING_WORD)
                else f"<i>{word}</i> &mdash; {line}"
            )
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
    # The flavor or ability word before each paragraph that has one.
    words = {}
    # A loyalty ability that adds mana still uses the stack (CR 605.1a). Keep its
    # paragraph so that two abilities with the same loyalty cost stay in printed order.
    if ability["kind"] != "Loyalty":
        paragraphs = nonmana_paragraphs(paragraphs)
    for p in paragraphs:
        if p.startswith(f"{oracle} "):
            written.append(p)
        elif word := word_prefix(p, f"{oracle} "):
            written.append(p[len(word) + len(" \u2014 ") :])
            words[written[-1]] = word
    shared = len(written) > 1
    others = []
    if shared:
        own = shared_start(ability, cards.abilities(card), written)
        others = [
            p[len(oracle) :]
            for p in written
            if p != own and words.get(p) == words.get(own or "")
        ]
        written = [own] if own is not None else []
    if len(written) != 1:
        return None
    # XMage writes the ability's own word first: "<i>Search the Room</i> &mdash;".
    if (word := words.get(written[0])) not in (None, GRANTING_WORD):
        text = f"<i>{word}</i> &mdash; {text}"
    rest = written[0][len(oracle) :]
    if not shared and rest.startswith(" Any player may pay "):
        # XMage says this as "... unless any player pays {1}", so only the cost is shared.
        return text
    if not shared and rest.startswith(" Until end of turn, "):
        # XMage's text of an effect that lasts until end of turn ends with that phrase,
        # "{1}{B}{G}: {this} becomes a 2/2 ... until end of turn", so the cost names it.
        return text
    effect = SELF_REFERENCE.split(rest, maxsplit=1)[0]
    if shared and not effect.strip() and SELF_REFERENCE.search(rest):
        # "{B}: This creature gets +1/+1": XMage writes "{this}" for the reference.
        effect = " {this}" + SELF_REFERENCE.split(rest, maxsplit=1)[1]
    # XMage's rule text keeps `{this}` or uses the full name where Oracle text names it.
    name = cards.printed_name(cards.written_on(card, how))
    named = effect
    effect = cut_card_name(effect, name)
    if shared and not effect.strip() and (after := after_card_name(named, name)):
        # Chandra's two "+1:" abilities: "+1: Chandra deals 2 damage to any target" would be
        # named by its cost alone, which her other one matches first.
        effect = f" {{this}}{after}"
    words_needed = telling_words(rest, others)
    return " ".join([text, *xmage_words(effect)[:words_needed]]).split(". ")[0]


def xmage_words(effect: str) -> list[str]:
    """The words of `effect`, up to those that XMage writes otherwise. It puts "&mdash;" before
    a list of modes ("Choose one \u2014"), writes "Proliferate twice" as "Proliferate, then
    proliferate again" (CR 701.34a), and inserts HTML reminder text right after `{E}` before
    any comma or period ("You get {E} <i>(an energy counter)</i>")."""
    effect = effect.partition(" \u2014")[0]
    effect = re.sub(r"^( ?Proliferate) twice\b.*", r"\1", effect)
    effect = re.sub(r"^( ?You get (?:\{E\})+)[,.].*", r"\1", effect)
    return effect.split()


def telling_words(rest: str, others: list[str]) -> int:
    """How many words of the effect `rest` it takes to differ from each of `others`, the
    effects of the card's other abilities of the same cost, and at least `EFFECT_WORDS`.
    """
    words = rest.split()
    count = EFFECT_WORDS
    while count < len(words) and any(
        o.split()[:count] == words[:count] for o in others
    ):
        count += 1
    return count


def attach_text(ability: Json, cost: Json, paragraphs: list[str]) -> str | None:
    """The start of the text of an ability that attaches its Equipment where the cost and the
    word "Equip" don't say it: "{B}{B}: Attach this Equipment to target creature you control"
    is no equip ability (CR 702.6a: "Equip [cost]" means "[Cost]: Attach this permanent to
    target creature you control"), and equip with a cost that isn't mana is written
    "Equip\u2014Sacrifice a creature.", which XMage writes as "Equip&mdash;Sacrifice", or
    "Equip\u2014Pay 1 life for each card in your hand.", as "Equip&mdash;Pay".
    """
    instructions = cast(list[Json], ability.get("instructions", []))
    if [i["kind"] for i in instructions] != ["Attach"]:
        return None
    if instructions[0].get("objects") != "This":
        return None
    equips = [p for p in paragraphs if p.startswith("Equip")]
    mana = cast(str, cost.get("mana", ""))
    parts = cast(list[Json], cost.get("parts", []))
    if parts:
        worded = [p for p in equips if p.startswith("Equip\u2014")]
        action = cast(str, parts[0]["action"])
        verb = "Pay" if action.startswith("Life") else action
        if action == "OneOf" and len(worded) == 1:
            # "Equip\u2014Pay {3} or discard a card.": the words are the card's own.
            verb = worded[0].removeprefix("Equip\u2014").split()[0]
        return f"Equip&mdash;{verb}" if len(worded) == 1 else None
    written = [p for p in paragraphs if p.startswith(f"{mana}: Attach ")]
    if written and not any(p.split(" (")[0].endswith(f" {mana}") for p in equips):
        return f"{mana}: Attach"
    return None
