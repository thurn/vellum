"""Oracle scenarios that choose at random among several cards, as Crabomination's "a card at
random from their graveyard". Vellum, XMage and Forge each draw from their own random source, so
the card each exiles differs, and no command replays Vellum's draw. Both exporters refuse such a
scenario, and play the ones where every zone has at most one card to choose among. A pile chosen
at random (Whims of the Fates) differs too, unless the piles are alike."""

from __future__ import annotations

from collections import Counter
from typing import cast

from .card_facts import Cards, Json, Unsupported


def refuse_random_choices(cards: Cards, setup: Json) -> None:
    """Refuses a scenario with a card that chooses at random when a player starts with two or
    more cards in their hand or in their graveyard (the zones such a choice is made from).
    """
    players = cast(list[Json], setup["players"])
    named = {
        cast(str, card)
        for player in players
        for zone in ("hand", "battlefield", "library", "graveyard", "exile")
        for entry in cast(list[object], player.get(zone, []))
        for card in [entry["card"] if isinstance(entry, dict) else entry]
    }
    if not any(cards.instruction(name, "ChooseAtRandom") for name in named):
        return
    if any(
        len(cast(list[object], player.get(zone, []))) >= 2
        for player in players
        for zone in ("hand", "graveyard")
    ):
        raise Unsupported("a random choice among several cards")


def refuse_random_piles(cards: Cards, entry: Json) -> None:
    """Refuses a scenario in which a player's permanents are separated into three piles, one of
    them chosen at random, unless the three hold the same cards: then the game goes on the same
    way whichever each engine chooses."""
    actions = cast(list[Json], entry["actions"])
    trace = cast(list[Json], entry.get("trace", []))
    picked: dict[int, list[Counter[str]]] = {}
    for action, position in zip(actions, trace, strict=False):
        stack = cast(list[Json], position.get("stack", []))
        if (
            action["action"] != "Answer"
            or position.get("purpose") != "separate-revealed"
            or not stack
            or not cards.instruction(
                cast(str, stack[-1]["name"]), "SeparatePermanentsRandom"
            )
        ):
            continue
        piles = picked.setdefault(cast(int, position["decider"]), [Counter()])
        card = cast(Json, action["pick"]).get("card")
        if card is None:
            piles.append(Counter())
        else:
            piles[-1][cast(str, card)] += 1
    players = cast(list[Json], cast(Json, entry["setup"])["players"])
    for player, piles in picked.items():
        # The permanents the player put in neither of the first two piles are the third.
        rest = Counter(
            cast(str, permanent["card"] if isinstance(permanent, dict) else permanent)
            for permanent in cast(list[object], players[player]["battlefield"])
        )
        for pile in piles:
            rest.subtract(pile)
        if len(piles) != 3 or any(pile != rest for pile in piles[:2]):
            raise Unsupported("a random choice among piles that differ")
