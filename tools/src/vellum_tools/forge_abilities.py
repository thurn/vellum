"""Which of a card's abilities the Forge harness activates: the text that picks it out of
Forge's descriptions of the card's abilities."""

from __future__ import annotations

import re
from typing import cast

from .card_facts import Cards, Unsupported
from .keyword_costs import keyword_cost
from .mana_symbols import (
    SYMBOLS,
    SELF_REFERENCE as FORGE_SELF,
    cost_text,
    equip_line,
    limit_prefix,
    loyalty_text,
    nonmana_paragraphs,
    shared_start,
    typecycling_line,
    word_prefix,
)

JsonObject = dict[str, object]

# The usual number of effect words needed to select an ability.
EFFECT_WORDS = 3

# Forge writes a card's reference to itself as the card's name.
SELF_REFERENCE: re.Pattern[str] = re.compile(r"\b[Tt]his \w+")
CLAUSE_END: re.Pattern[str] = re.compile(r"[.,(]")
EFFECT_WORD: re.Pattern[str] = re.compile(r"[^\s.,(]+")


def loyalty_selector(
    cards: Cards, card: str, how: str, ability: JsonObject, part: JsonObject
) -> str:
    """The loyalty change that starts a loyalty ability's description, with the first words
    of its effect where the card has another ability of the same change, as The Royal
    Scions has two "+1" abilities."""
    change = loyalty_text(part)
    same = [
        a
        for a in cards.abilities(card)
        if a.get("kind") == "Loyalty"
        and loyalty_text(
            cast(list[JsonObject], cast(JsonObject, a["cost"])["parts"])[0]
        )
        == change
    ]
    if len(same) < 2:
        return change
    paragraphs = [
        p
        for p in cards.paragraphs(cards.written_on(card, how))
        # Oracle text writes a minus sign, U+2212, where Forge writes a hyphen.
        if p.replace("\u2212", "-").startswith(change)
    ]
    if len(paragraphs) != len(same):
        raise Unsupported("loyalty abilities of one cost not found in Oracle text")
    effect = paragraphs[same.index(ability)].partition(": ")[2]
    first_clause = CLAUSE_END.split(effect, maxsplit=1)[0]
    return f"{change} {' '.join(first_clause.split()[:EFFECT_WORDS])}"


def plot_selector(cost: str) -> str:
    """Words of Forge's description of the plot ability of cost `cost`, which tell a card's own
    from the one an effect gives it: "Plot (You may pay {1}{R} and exile this card ...".
    """
    return f"pay {cost} and exile"


def grants_equip(cards: Cards) -> bool:
    """Whether a card of the scenario gives permanents an equip ability."""
    for _, abilities in cards.grants:
        for ability in abilities:
            cost = cast(JsonObject, ability.get("cost", {}))
            parts = cast(list[JsonObject], cost.get("parts", []))
            if (keyword_cost(ability, cost, parts) or "").startswith("Equip "):
                return True
    return False


def ability_selector(cards: Cards, card: str, how: str, index: int) -> str:
    """Text that picks the ability a scenario activates out of Forge's descriptions of the
    card's abilities, which the harness matches by containment: a loyalty ability's loyalty
    change (CR 606.4), a keyword ability's keyword, and any other activated ability the first
    words of its effect in its paragraph of Oracle text, from which Forge builds its
    description."""
    ability = cards.ability(card, how, index)
    if ability is None:
        raise Unsupported("an ability the scenario's card descriptions do not list")
    cost = cast(JsonObject, ability.get("cost", {}))
    parts = cast(list[JsonObject], cost.get("parts", []))
    if any("total_mana_value" in part for part in parts):
        raise Unsupported(
            "an activation that collects evidence with cards Forge chooses"
        )
    if ability["kind"] == "Loyalty":
        return loyalty_selector(cards, card, how, ability, parts[0])
    if ability["kind"] == "Mana":
        # One only activated at priority, by its first cost part, or a land's, "{T}: Add {G}".
        text = (
            cards.instant_mana_text(card, how, index)
            or cards.tap_mana_text(card, how, index)
            or cards.priced_activation_text(card, how, index)
        )
        if text is None:
            raise Unsupported("a mana ability the exporter cannot select")
        return text
    if ability["kind"] != "Activated":
        raise Unsupported("activating an ability that is not an activated ability")
    printed = cards.paragraphs(cards.written_on(card, how))
    if typecycling := typecycling_line(
        ability, cost, parts, printed, cards.abilities(card)
    ):
        # Forge's description starts with the keyword: "Basic landcycling {1} (...)".
        return typecycling.rsplit(" ", 1)[0]
    keyword = keyword_cost(ability, cost, parts)
    if keyword is not None and keyword.startswith("Encore"):
        # Forge activates encore, but its declaration of attackers never completes once the
        # copy must attack: the harness loops until Java runs out of memory.
        raise Unsupported("an encore copy's requirement to attack, which hangs Forge")
    if ability.get("reconfigure"):
        # Forge describes reconfigure's two abilities as "Reconfigure {2}: Attach" and
        # "Reconfigure {2}: Unattach".
        return f": {ability['reconfigure']}"
    if keyword is not None and keyword.startswith("Equip "):
        # A card with several equip abilities, as Blackblade Reforged's "Equip legendary
        # creature {3}" and "Equip {7}", is told apart by its whole line.
        line = equip_line(cards.paragraphs(cards.written_on(card, how)), keyword)
        if line is not None:
            return line
        if grants_equip(cards):
            # An Equipment that is also given an equip ability has two, which Forge describes
            # by their costs: "Equip {1}" beside Armed with Proof's "Equip {2}".
            return keyword
    if keyword is not None and keyword.startswith("Plot "):
        return plot_selector(keyword.removeprefix("Plot "))
    if ability.get("mana_keyword"):
        # Forge describes these by the whole name, "Aura swap {2}{U}".
        return cast(str, ability["mana_keyword"])
    if keyword is not None:
        # Forge's description of a keyword ability names the keyword.
        return keyword.split(" ")[0].capitalize()
    text = cost_text(ability, cost, parts)
    instructions = cast(list[JsonObject], ability.get("instructions", []))
    if text is None and [i["kind"] for i in instructions] == ["Attach"]:
        # "Equip\u2014Pay 1 life for each card in your hand", which Forge describes so too.
        lines = cards.paragraphs(cards.written_on(card, how))
        if sum(p.startswith("Equip\u2014") for p in lines) == 1:
            return "Equip\u2014"
    if text is None:
        raise Unsupported("an activated ability of a cost the exporter cannot write")
    # A boast, exhaust or power-up ability's paragraph starts with its keyword.
    keyword = limit_prefix(ability)
    paragraphs = nonmana_paragraphs(cards.paragraphs(cards.written_on(card, how)))
    written = (
        [(p, p) for p in paragraphs if p.startswith(keyword + text)]
        + [
            # A flavor or ability word before the cost, as "Search the Room — {5}{U}:".
            (p, p[len(word) + len(" \u2014 ") :])
            for p in paragraphs
            if not keyword and (word := word_prefix(p, text))
        ]
        + [
            # An ability a permanent grants, written in quotation marks: All Slivers have
            # "{2}, Sacrifice this permanent: ...".
            (p, p.partition('"')[2])
            for p in paragraphs
            if not keyword and how == "Granted" and f'"{text}' in p
        ]
    )
    if len(written) > 1 and not keyword:
        starting = [p for p, _ in written]
        own = shared_start(ability, cards.abilities(card), starting)
        written = [w for w in written if w[0] == own]
    if len(written) != 1:
        raise Unsupported("an activated ability not found by its cost in Oracle text")
    paragraph, activation = written[0]
    others = [p for p in paragraphs if p != paragraph and ": " in p]
    # Forge's description of equip writes out "Attach to target creature you control", even
    # where the card prints only the keyword.
    others += [": Attach" for p in paragraphs if p.startswith("Equip ")]
    whole_effect = activation.partition(": ")[2]
    effect = SELF_REFERENCE.split(whole_effect, maxsplit=1)[0]
    cost_words = activation.partition(": ")[0]
    if not effect and any(f"{cost_words}:" in p for p in others):
        # "This creature gets +0/+5": Forge writes the card's name, so the words after it
        # tell the ability apart.
        effect = SELF_REFERENCE.split(whole_effect, maxsplit=1)[1].lstrip()
    # A legend's short name, as "If Frodo is a Citizen", is its whole name in Forge's
    # description, so the selector holds only words before or after it.
    nickname = card.partition(",")[0]
    if nickname != card and nickname in effect:
        pieces = [piece.strip() for piece in effect.split(nickname)]
        effect = next(
            (p for p in pieces if p and all(p not in o for o in others)), effect
        )
    first_clause = CLAUSE_END.split(effect, maxsplit=1)[0]
    short = " ".join(first_clause.split()[:EFFECT_WORDS])
    if short:
        if all(short not in p for p in others):
            return short
        for word in EFFECT_WORD.finditer(effect, len(short)):
            prefix = effect[: word.end()]
            if all(prefix not in p for p in others):
                return prefix
    # Effects can be identical or start with a reference Forge replaces with the card's name.
    if all(text not in p for p in others):
        return text
    # Or the whole cost: "Sacrifice a land" beside "Sacrifice a creature".
    whole = activation.partition(": ")[0]
    if all(f"{whole}:" not in p for p in others):
        return f"{whole}:"
    raise Unsupported(
        "an activated ability whose effect and cost match another ability"
    )


def activate_step(cards: Cards, action: JsonObject) -> JsonObject:
    """The harness's step for the activation `action`."""
    card = cast(str, action["card"])
    written, source, index = cards.ability_card(card, action["ability"])
    described = cards.ability(written, source, index)
    selector = ability_selector(cards, written, source, index)
    out: JsonObject = {
        "op": "activate",
        "player": action["player"],
        "card": action["card"],
        "ability": selector,
    }
    spent = cast(JsonObject, (described or {}).get("cost", {}))
    # How many cards its cost discards, which the payment's picks are counted against.
    discards = sum(
        cast(int, part.get("count", 0))
        for part in cast(list[JsonObject], spent.get("parts", []))
        if part["action"] == "Discard" and part.get("of") == "Chosen"
    )
    if discards:
        out["discards"] = discards
    if any(
        part["action"] == "Tap" and part.get("of") == "Chosen"
        for part in cast(list[JsonObject], spent.get("parts", []))
    ):
        # "Tap an untapped Wizard you control": the picks are the creatures to tap.
        out["taps_chosen"] = True
    if any(
        part["action"] == "Unattach" and part.get("of") == "Source"
        for part in cast(list[JsonObject], spent.get("parts", []))
    ):
        out["unattach-cost"] = []
    if described is not None and described["kind"] == "Mana":
        out["mana"] = True
        if cards.priced_activation_text(written, source, index) is not None:
            out["priced_mana"] = True
            out["ability"] = FORGE_SELF.sub(lambda _: f" {card}", selector)
    elif described is not None and described.get("once_each_turn"):
        out["once_each_turn"] = True
    return out


def pay_life_step(action: JsonObject) -> JsonObject:
    """The harness's step for `action`, a payment of life for mana at priority. Forge makes
    the permission an effect in the command zone that has a mana ability."""
    symbol = SYMBOLS[cast(str, action["color"])]
    return {
        "op": "activate",
        "player": action["player"],
        "ability": f"Pay {action['life']} life: Add {symbol}",
        "mana": True,
        "from_effect": True,
    }
