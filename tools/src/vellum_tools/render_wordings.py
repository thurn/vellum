"""Normalizations of `render_diff` for wordings that differ by one short phrase. Each writes
Oracle's way and the renderer's way as one."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .render_diff import Context

PHRASES: tuple[tuple[re.Pattern[str], str], ...] = tuple(
    (re.compile(pattern, re.IGNORECASE), plain)
    for pattern, plain in (
        # Drawing one card for each attacker draws as many cards as there are attackers.
        (
            r"\b(draws?) cards equal to the number of attacking creatures\b",
            r"\1 a card for each attacking creature",
        ),
        # After "the sacrificed creature's power", "its toughness" is that creature's.
        (
            r"\b(sacrificed creature's power, then you gain life equal to )its toughness\b",
            r"\1the sacrificed creature's toughness",
        ),
        # "Attack while creatures you control have total power 8 or greater" counts all of them.
        (r"\ball (creatures you control have total power)\b", r"\1"),
        # A permanent returned to a hand from the battlefield was put there.
        (
            r"\bwas returned to (your hand from the battlefield)\b",
            r"was put into \1",
        ),
        # "They" after "each opponent loses life" is that opponent.
        (
            r"\b(each opponent loses life equal to the life )they lost\b",
            r"\1that player lost",
        ),
        # The article before the second kind of card a search finds may be left out.
        (r"\b(basic land card or )an? (\w+ card)\b", r"\1\2"),
        # "Nontoken" before the first of two types covers both.
        (
            r"\b(nontoken (?:artifact|creature|enchantment|land) or )nontoken ",
            r"\1",
        ),
        # "The exiled card" is every card exiled with the object (CR 607.2a), which the renderer
        # lists where it can't tell that there is only one.
        (
            r"\breturn (?:all|the) cards exiled with ~ to the battlefield under their owners'"
            r" control\b",
            "return the exiled card to the battlefield under its owner's control",
        ),
        # Sacrificing and then searching is the same in one sentence or two.
        (r"\b(sacrifice any number of lands you control), then (search)\b", r"\1. \2"),
        # An activation limit and a cost reduction say the same in either order.
        (
            r"\b(activate only once each turn\.) (this ability costs [^.\n]*\.)",
            r"\2 \1",
        ),
        # One owner may own several objects, and Oracle text writes the singular.
        (r"\bunder their owners' control\b", "under their owner's control"),
        (r"\b(for as long as [^.\n]*?, )it's (an? )", r"\1it is \2"),
        # Setting base power and toughness reads either way after "you may have".
        (
            r"\bhave ~'s base power and toughness become (\S+)",
            r"have ~ have base power and toughness \1",
        ),
        # "They" after "each player" in a damage amount is that player.
        (
            r"\b(damage to each player equal to [^.\n]*?)\bthey control\b",
            r"\1that player controls",
        ),
        # The duration of a permission to play an exiled card may come first.
        (
            r"\buntil the end of your next turn, you may play (it|that card|those cards)\b",
            r"you may play \1 until the end of your next turn",
        ),
        (
            r"\b(activate only during your turn) and only once each turn\b",
            r"\1. activate only once each turn",
        ),
        # Two restrictions on an attacking creature read in either order.
        (r"\ba nontoken attacking creature\b", "an attacking nontoken creature"),
        (r"\bthe owner of (target \w+) puts\b", r"\1's owner puts"),
        # Choosing an Equipment and then attaching it is "you may attach an Equipment".
        (
            r"\bmay choose (an equipment you control)\. attach it to (it|that creature)\b",
            r"may attach \1 to \2",
        ),
        (r"\bif that creature is (an? [\w-]+, you may attach)\b", r"if it's \1"),
        # Two things an Aura does to what it enchants, in one sentence or two.
        (
            r"\b(enchanted creature loses all abilities)\. enchanted creature (doesn't untap)\b",
            r"\1 and \2",
        ),
        # "Unless you have two or more opponents" is the opposite of having fewer than two.
        (
            r"\bif the number of opponents you have is less than (?:2|two), ~ enters tapped\b",
            "~ enters tapped unless you have two or more opponents",
        ),
        # "Have her deal damage" reads "her" as a possessive, but it is the one dealing it.
        (r"\bhave its (?=(?:deal|fight)\b)", "have it "),
        # A copy's exceptions read as a list or as one "and" after another.
        (
            r"\b(except its name is ~) and (it's \d+/\d+) and (it has [^.,]+?) and it has"
            r" (this ability)\b",
            r"\1, \2, and \3 and \4",
        ),
        # "A mana value of at least 5" is one of 5 or greater.
        (r"\b(mana value is) at least (\d+)\b", r"\1 \2 or greater"),
        # "Three of those tokens" are three of the token the sentence before creates.
        (
            r"\b(create an? ([^.]+?) token\. if [^.]+?, create \w+ )of those tokens instead\b",
            r"\1\2 tokens instead",
        ),
    )
)


def unify_short_wordings(text: str, context: Context) -> str:
    """Applies `PHRASES`, and reads a card named for two people as one object: "when David and
    Carol Marcus enter" is "when ~ enters", and "~ deal" is "~ deals". So is a card named for a
    family: "when The Sackville-Bagginses enter"."""
    for pattern, plain in PHRASES:
        text = pattern.sub(plain, text)
    if any(
        " and " in name or (name.startswith("The ") and name.endswith("s"))
        for name in context.names
    ):
        text = re.sub(r"~ (enter|deal)\b", r"~ \1s", text)
    return text
