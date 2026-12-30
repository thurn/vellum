"""Cost, loyalty, and ability-start text helpers for oracle matching."""

from __future__ import annotations

import json
import re
from collections.abc import Sequence
from typing import cast

from .keyword_costs import keyword_cost
from .mana_symbols import Json, limit_prefix

# Counter kinds as their name in a cost's text, where it is not the kind in lower case.
_COUNTER_WORDS: dict[str, str] = {"PlusOne": "+1/+1", "MinusOne": "-1/-1"}

# How many counters a cost removes, as Oracle text spells the number.
NUMBER_WORDS: tuple[str, ...] = tuple(
    "zero one two three four five six seven eight nine ten eleven twelve".split()
)
_TEENS_WORDS: tuple[str, ...] = tuple(
    "thirteen fourteen fifteen sixteen seventeen eighteen nineteen".split()
)
_TENS_WORDS: tuple[str, ...] = (
    "",
    "",
    "twenty",
    "thirty",
    "forty",
    "fifty",
    "sixty",
    "seventy",
    "eighty",
    "ninety",
)


def count_word(count: int) -> str:
    """Spell a count as Oracle text does, falling back to digits for 100 or more."""
    if 0 <= count < len(NUMBER_WORDS):
        return NUMBER_WORDS[count]
    if 13 <= count <= 19:
        return _TEENS_WORDS[count - 13]
    if 20 <= count <= 99:
        tens, ones = divmod(count, 10)
        return (
            _TENS_WORDS[tens]
            if ones == 0
            else f"{_TENS_WORDS[tens]}-{NUMBER_WORDS[ones]}"
        )
    return str(count)


# The actions of a cost whose objects its payer chooses, written as their first word.
CHOSEN_COSTS = ("Sacrifice", "Discard", "Exile", "Tap")


def shared_start(
    ability: Json, abilities: Sequence[Json], written: list[str]
) -> str | None:
    """Which of the Oracle paragraphs `written`, all starting with the same cost words, is
    `ability`'s: the card's `abilities` of those words are listed in the order their
    paragraphs are printed. None where the two don't pair off."""
    if len(written) == 1:
        return written[0]

    def words(a: Json) -> str | None:
        cost = cast(Json, a.get("cost", {}))
        parts = cast(list[Json], cost.get("parts", []))
        if a["kind"] == "Loyalty":
            return loyalty_text(parts[0])
        return cost_text(a, cost, parts)

    peers = [
        a
        for a in abilities
        if a["kind"] == ability["kind"] and words(a) == words(ability)
    ]
    if len(peers) != len(written) or ability not in peers:
        return None
    return written[peers.index(ability)]


def typecycling_line(
    ability: Json,
    cost: Json,
    parts: list[Json],
    paragraphs: list[str],
    abilities: Sequence[Json] = (),
) -> str | None:
    """The keyword and cost of a typecycling ability (CR 702.29e), "Swampcycling {2}" or
    "Basic landcycling {1}", as the card's Oracle `paragraphs` print it; None for any other
    ability, and where no one keyword has the cost."""
    discards = [(p["action"], p.get("of")) for p in parts] == [("Discard", "This")]
    kinds = [i["kind"] for i in cast(list[Json], ability.get("instructions", []))]
    if not discards or "Search" not in kinds or "mana" not in cost:
        return None
    mana = re.escape(cast(str, cost["mana"]))
    lines = [
        found
        for p in paragraphs
        for found in re.findall(rf"(?:^|, )([A-Za-z ]*cycling) {mana}(?![{{\w])", p)
    ]
    if not lines:
        return None
    if len(set(lines)) == 1:
        line = lines[0]
    elif len(named := _naming_subtype(set(lines), ability)) == 1:
        line = named[0]
    else:
        # The abilities are listed in the order the line prints their keywords.
        peers = [a for a in abilities if a.get("cost") == ability.get("cost")]
        if len(peers) != len(lines) or ability not in peers:
            return None
        line = lines[peers.index(ability)]
    return f"{line[0].upper()}{line[1:]} {cost['mana']}"


def _naming_subtype(lines: set[str], ability: Json) -> list[str]:
    """The typecycling keywords whose land type the ability's search names, as
    "Islandcycling" names Island. A definition may list them in another order."""
    said = json.dumps(ability.get("instructions", [])).lower()
    return [
        line
        for line in lines
        if f'"{line.lower().removesuffix("cycling").strip()}"' in said
    ]


def cost_text(ability: Json, cost: Json, parts: list[Json]) -> str | None:
    """XMage's activation cost prefix, including a colon for a complete cost."""
    keyword = keyword_cost(ability, cost, parts)
    discards_this = [p["action"] for p in parts] == ["Discard"] and parts[0].get(
        "of"
    ) == "This"
    if keyword is not None or discards_this:
        return keyword
    words: list[str] = []
    if "mana" in cost:
        words.append(cast(str, cost["mana"]))
    if {"action": "Tap", "of": "This"} in parts:
        words.append("{T}")
    if {"action": "Untap", "of": "This"} in parts:
        # CR 107.6: the untap symbol.
        words.append("{Q}")
    if any(part["action"] == "GenericMana" for part in parts):
        # Mana for an amount that the card counts is written "{X}", with what X is after the effect.
        words.insert(0, "{X}")
    for part in parts:
        if part["action"] == "GenericMana":
            continue
        if part["action"] == "SpendOnlyOnX":
            # Both engines select the ability by the cost before the colon. The spending
            # restriction appears after the effect, and the activation still costs {X}.
            continue
        if part["action"] == "Mill":
            # CR 701.17b: milling as a cost, "Mill a card" or "Mill N cards".
            count = cast(int, part["count"])
            words.append(
                "Mill a card" if count == 1 else f"Mill {NUMBER_WORDS[count]} cards"
            )
            continue
        if part["action"] == "RollDie":
            # CR 601.2h: a random cost, paid last and written "Roll a d8".
            words.append(f"Roll a d{part['count']}")
            continue
        if part["action"] == "ExileTopOfGraveyard":
            # "Exile the top creature card of your graveyard", as the card's text goes on.
            return ", ".join([*words, "Exile the top"])
        if part["action"] == "ExileTop":
            # "Exile the top card of your library", "Exile the top ten cards of your library".
            count = cast(int, part["count"])
            cards = "card" if count == 1 else f"{NUMBER_WORDS[count]} cards"
            words.append(f"Exile the top {cards} of your library")
            continue
        if part["action"] == "Life":
            # CR 119.4: paying life is a cost of its own, written "Pay N life".
            words.append(f"Pay {part['amount']} life")
            continue
        if part["action"] == "LifeX":
            # CR 107.3a: the X that the ability's {X} announces, "Pay X life".
            words.append("Pay X life")
            continue
        if part["action"] == "LifeFor" and part is parts[-1]:
            instructions = cast(list[Json], ability.get("instructions", []))
            if [i["kind"] for i in instructions] == ["Attach"]:
                # "Equip\u2014Pay 1 life for each card in your hand" is told by its keyword.
                return None
            # The amount is in the card's own words, "Pay half your life, rounded up" or "Pay
            # life equal to the number of colors in your commanders' color identity".
            return ", ".join([*words, "Pay "])
        if part["action"] == "PayCounters" and part["counter"] == "Energy":
            # CR 107.14: "To pay {E}, a player removes one energy counter from themselves."
            # Oracle text and XMage repeat the symbol up to five times: "Pay six {E}".
            count = cast(int, part["count"])
            spelled = 5 < count < len(NUMBER_WORDS)
            words.append(
                f"Pay {NUMBER_WORDS[count]} {{E}}"
                if spelled
                else "Pay " + "{E}" * count
            )
            continue
        if part["action"] == "PayCountersX" and part["counter"] == "Energy":
            # CR 107.3a: the X is announced as the ability is activated, "Pay X {E}".
            words.append("Pay X {E}")
            continue
        if part["action"] == "DiscardHand":
            words.append("Discard your hand")
            continue
        if part["action"] == "ReturnToHand" and part.get("of") == "Chosen":
            return ", ".join([*words, "Return "])
        if part["action"] == "RemoveCounter" and part.get("of") == "Chosen":
            # "Remove two +1/+1 counters from among artifacts you control".
            kind = cast("str | None", part.get("counter"))
            counter = (
                "" if kind is None else _COUNTER_WORDS.get(kind, kind.lower()) + " "
            )
            if part.get("count") == 1:
                # "Remove a time counter from a permanent you control".
                return ", ".join([*words, f"Remove a {counter}counter from"])
            # Or "Remove X +1/+1 counters from among creatures you control".
            count = (
                "X" if part.get("exactly_x") else NUMBER_WORDS[cast(int, part["count"])]
            )
            return ", ".join([*words, f"Remove {count} {counter}counters from among"])
        if part["action"] == "RemoveCountersFromOne":
            # "Remove X counters from an artifact or creature you control".
            return ", ".join([*words, "Remove X counters from"])
        if "total_mana_value" in part:
            if part.get("filtered"):
                # "Exile any number of historic cards from your graveyard with total mana
                # value 30 or greater", which is no keyword.
                return ", ".join([*words, "Exile any number of"])
            # Both oracles name the keyword, not the exile it means (see CR 701.59a).
            return ", ".join([*words, f"Collect evidence {part['total_mana_value']}"])
        if part.get("of") == "Chosen" and part["action"] in CHOSEN_COSTS:
            # "Sacrifice a creature", "Discard a card", "Exile a card from your
            # graveyard" and "Tap an untapped Wizard you control", as the card's text goes
            # on: the count and the filter's words are left to the text.
            return ", ".join([*words, cast(str, part["action"])])
        if part["action"] == "Process":
            # "Put a card an opponent owns from exile into that player's graveyard".
            return ", ".join([*words, "Put"])
        if part.get("of") in ("Granter", "Source"):
            # "Exile The Dominion Bracelet", "Tap Fishing Pole" and "Unattach an Equipment from
            # Captain America": the permanent or filter's words are left to the card's text.
            return ", ".join([*words, cast(str, part["action"])])
        if part.get("of") != "This":
            return None
        action = part["action"]
        if action in ("Tap", "Untap"):
            continue
        if action in ("Sacrifice", "Exert"):
            # "Exert Basri": the name is left to the card's text.
            return ", ".join([*words, action])
        if action == "Exile":
            # "Exile this card from your graveyard", as the card's text goes on.
            return ", ".join([*words, "Exile"])
        if action == "ReturnToHand":
            # "Return this land to its owner's hand", as the card's text goes on.
            return ", ".join([*words, "Return"])
        if action == "Bottom":
            # "Put this creature on the bottom of its owner's library", as the card's text goes on.
            return ", ".join([*words, "Put"])
        if action == "RevealChosenOpponent":
            return ", ".join([*words, "Reveal the player you chose"])
        if action == "Reveal":
            # "Reveal this card from your hand", as the card's text goes on.
            return ", ".join([*words, "Reveal"])
        if action == "PutCounters":
            # "Put a page counter on this artifact", or "Put two page counters on" it.
            kind = cast(str, part["counter"])
            counter = _COUNTER_WORDS.get(kind, kind.lower())
            count = cast(int, part["amount"])
            if count > 1:
                return ", ".join(
                    [*words, f"Put {count_word(count)} {counter} counters"]
                )
            article = "an" if counter[0] in "aeiou" else "a"
            return ", ".join([*words, f"Put {article} {counter} counter"])
        if action == "RemoveCounter":
            # A counter of any kind has no `counter`: "Remove a counter from this creature".
            kind = cast("str | None", part.get("counter"))
            counter = (
                "" if kind is None else _COUNTER_WORDS.get(kind, kind.lower()) + " "
            )
            article = "an" if counter[:1] in tuple("aeiou") else "a"
            return ", ".join([*words, f"Remove {article} {counter}counter"])
        if action == "RemoveCounters":
            # "Remove two +1/+1 counters from this creature", the count spelled out.
            kind = cast("str | None", part.get("counter"))
            counter = (
                "" if kind is None else _COUNTER_WORDS.get(kind, kind.lower()) + " "
            )
            # Or "Remove X", "Remove any number of" and "Remove all" of them.
            open_number = cast("str | None", part.get("counted"))
            count = open_number or count_word(cast(int, part["count"]))
            return ", ".join([*words, f"Remove {count} {counter}counters"])
        return None
    if not words and not parts and ability.get("kind") == "Activated":
        # "{0}: Regenerate enchanted creature.": the facts write {0} as no mana.
        return "{0}:"
    return ", ".join(words) + ":" if words else None


def loyalty_text(part: Json) -> str:
    """A loyalty cost as both oracles write it: "+1:", "0:", "-3:", and "-X:" for one whose
    number its controller announces."""
    if part.get("counted") is not None:
        return "-X:"
    amount = cast(int, part["amount"])
    return f"+{amount}:" if amount > 0 else f"{amount}:"


def rule_start(ability: Json, cost: Json, parts: list[Json]) -> tuple[str, str] | None:
    """How a loyalty or activated ability's text starts in XMage and in Oracle text: its cost,
    up to the colon, or a keyword and its cost, which has no colon. None for a cost that can't
    be written and for any other kind of ability."""
    if ability["kind"] == "Loyalty":
        # XMage writes a loyalty ability's cost as "+N", "0" or "-N" (CR 606.4), where
        # the Oracle text writes a minus sign.
        text = loyalty_text(parts[0])
        return text, text.replace("-", "\u2212")
    if ability["kind"] != "Activated":
        return None
    written = cost_text(ability, cost, parts)
    if written is None:
        return None
    # XMage's rule text starts with the keyword of an ability with a limit, as
    # "Boast &mdash; {1}:" and "Exhaust &mdash; waterbend {20}".
    oracle = limit_prefix(ability) + written
    return oracle.replace("\u2014", "&mdash;", 1), oracle


# An equip ability that a card's sentence gives to other permanents, "equip Pirate {1}".
GIVEN_EQUIP: re.Pattern[str] = re.compile(r"\bequip (?:[A-Za-z]+ )*(?:\{[^}]+\})+")


def equip_line(
    paragraphs: list[str], keyword: str, *, lone_quality: bool = False
) -> str | None:
    """The line of an equip ability among a card's Oracle `paragraphs`, "Equip {7}", or with
    its quality, "Equip legendary creature {3}" (CR 702.6c), which both oracles'
    descriptions repeat, on a card with several equip lines; None on a card with one, or
    where no one line has the cost. `keyword` is "Equip" and the cost. With `lone_quality`,
    also a card's only equip line when it has a quality, which XMage's rule text repeats.
    A card with no equip line of its own may give others equip abilities within a sentence:
    "Treasures you control ... have ... equip Pirate {1}, and equip {3}."
    """
    lines = [
        p.split(" (")[0] for p in paragraphs if p.startswith(("Equip ", "Equip\u2014"))
    ] or [
        line[0].upper() + line[1:]
        for p in paragraphs
        for line in cast("list[str]", GIVEN_EQUIP.findall(p))
    ]
    qualified = any(not line.startswith(("Equip {", "Equip\u2014")) for line in lines)
    if len(lines) < 2 and not (lone_quality and qualified):
        return None
    mana = keyword[len("Equip ") :]
    matching = [line for line in lines if line.endswith(" " + mana)]
    return matching[0] if len(matching) == 1 else None


# A paragraph that is a mana ability: a cost, a colon, then "Add".
MANA_PARAGRAPH: re.Pattern[str] = re.compile(r"[^:\"]*: Add ")


def nonmana_paragraphs(paragraphs: list[str]) -> list[str]:
    """The paragraphs a nonmana activated ability can be written in: without the mana
    abilities ("{T}: Add {W}."), which share a cost prefix such as "{T}:" with a nonmana
    ability (CR 605.1a)."""
    return [p for p in paragraphs if not MANA_PARAGRAPH.match(p)]
