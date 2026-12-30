"""Oracle scenarios that choose at random among several cards, as Crabomination's "a card at
random from their graveyard". Vellum, XMage and Forge each draw from their own random source, so
the card each exiles differs, and no command replays Vellum's draw. Both exporters refuse such a
scenario, and play the ones where every zone has at most one card to choose among. A pile chosen
at random (Whims of the Fates) differs too, unless the piles are alike. A random discard whose
follow-up checks which cards were discarded (such as "if two cards that share a card type are
discarded this way") also differs across engines, whereas plain random discards are already
checked without naming the discarded candidates."""

from __future__ import annotations

import re
from collections import Counter
from collections.abc import Sequence
from typing import cast

from .card_facts import Cards, Json, Unsupported

_DISCARDED_THIS_WAY: re.Pattern[str] = re.compile(r"\bif\b[^.]*\bdiscarded this way\b")


def activation_target(
    actions: Sequence[Json], trace: Sequence[Json], i: int
) -> Json | None:
    """The target Vellum drew during an activation that finished before the next action."""
    if (
        not 0 <= i < min(len(actions), len(trace) - 1)
        or actions[i]["action"] != "Activate"
    ):
        return None
    activation = cast(Json, trace[i + 1].get("random_activation", {}))
    if (activation.get("source"), activation.get("player")) == (
        actions[i]["card"],
        actions[i]["player"],
    ):
        return cast(Json, activation["target"])
    return None


def refuse_battlefield_throw(cards: Cards, trace: Sequence[Json]) -> None:
    """The oracles have separate collision models, with no input for Vellum's aim."""
    for position in trace:
        purpose = position.get("purpose")
        stack = cast(list[Json], position.get("stack", []))
        if purpose == "throw" or (
            purpose == "choose-player"
            and stack
            and cards.instruction(cast(str, stack[-1]["name"]), "Throw")
        ):
            raise Unsupported("a physical battlefield throw with a scripted aim")


def refuse_random_choices(cards: Cards, setup: Json) -> None:
    """Refuses a scenario with a card that chooses at random when a player starts with two or
    more cards in their hand or in their graveyard (the zones such a choice is made from), or
    with a card whose random discard is followed by a check of which cards were discarded when
    the discarding player can have two or more cards in hand.
    """
    players = cast(list[Json], setup["players"])
    named = {
        cast(str, card)
        for player in players
        for zone in ("hand", "battlefield", "library", "graveyard", "exile")
        for entry in cast(list[object], player.get(zone, []))
        for card in [entry["card"] if isinstance(entry, dict) else entry]
    }
    has_two_in_hand = any(
        len(cast(list[object], player.get("hand", []))) >= 2 for player in players
    )
    if any(cards.instruction(name, "ChooseAtRandom") for name in named) and (
        has_two_in_hand
        or any(
            len(cast(list[object], player.get("graveyard", []))) >= 2
            for player in players
        )
    ):
        raise Unsupported("a random choice among several cards")
    for name in named:
        if not cards.instruction(name, "DiscardAtRandom"):
            continue
        text = cards.oracle.get(name, "").lower()
        if not _DISCARDED_THIS_WAY.search(text):
            continue
        if (
            has_two_in_hand
            or cards.instruction(name, "Draw")
            or cards.instruction(name, "Search")
        ):
            raise Unsupported(
                "a random discard whose outcome depends on which cards were discarded"
            )


_FROM_COMBAT: frozenset[str] = frozenset(
    {
        "BeginningOfCombat",
        "DeclareAttackers",
        "DeclareBlockers",
        "FirstStrikeDamage",
        "CombatDamage",
        "EndOfCombat",
        "PostcombatMain",
        "End",
        "Cleanup",
    }
)


def refuse_random_keywords(cards: Cards, entry: Json) -> None:
    """Refuses a scenario in which a permanent's ability gives a keyword chosen at random, as
    Blitzwing, Adaptive Assailant's "choose flying or indestructible at random" does: each engine
    makes its own choice, so what the permanent has afterwards differs. The ability is seen on
    the stack, or, where an advance resolves it, follows from a face that has it being on the
    battlefield, or cast, before the game reaches combat."""
    trace = cast(list[Json], entry.get("trace", []))
    seen = any(
        not item.get("spell")
        # A front face's name is its card's too, and its own abilities are those of face 0, as
        # a back face's are under its own name.
        and cards.instruction(cast(str, item["name"]), "ModifyAtRandom", 0)
        for position in trace
        for item in cast(list[Json], position.get("stack", []))
    )
    players = cast(list[Json], cast(Json, entry["setup"])["players"])
    faces = [
        (cast(str, permanent["card"]), cast(int, permanent.get("face", 0)))
        for player in players
        for permanent in cast(list[object], player.get("battlefield", []))
        if isinstance(permanent, dict)
    ] + [
        (cast(str, action["card"]), cast(int, action.get("face", 0)))
        for action in cast(list[Json], entry["actions"])
        if action["action"] == "Cast"
    ]
    reached = any(position.get("step") in _FROM_COMBAT for position in trace)
    if seen or (
        reached
        and any(cards.instruction(name, "ModifyAtRandom", face) for name, face in faces)
    ):
        raise Unsupported("a keyword chosen at random")


def refuse_random_discard_plays(actions: Sequence[Json], trace: Sequence[Json]) -> None:
    """Refuses a scenario in which a player casts or plays a card that an earlier random
    discard could have taken: an oracle makes its own pick, and may no longer hold it.
    """
    for action, position in zip(actions, trace, strict=False):
        if action["action"] not in ("Cast", "PlayLand"):
            continue
        taken = cast(list[object], position.get("random_discards", []))
        if [action["player"], action["card"]] in taken:
            raise Unsupported("a play of a card that a random discard could have taken")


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
