"""Phrases that Oracle text and the renderer use for one another, about who reveals a card and
who controls more permanents than whom. `card_words.PHRASES` holds them with its own, and applies these after them: its own
have already made "that card" and "it's" into "it"."""

from __future__ import annotations

PHRASES: list[tuple[str, str]] = [
    # The player chooses the cards in their own hand and reveals them, you choose one, and its
    # owner, who is that player, discards it (Blackmail, Cabal Interrogator, Hollow Specter).
    (
        r"\bchooses (\S+) cards from among their hand ?\. reveal them ?\. choose one of them"
        r" ?\. the owner of (?:that card|it) discards it\b",
        r"reveals \1 cards from their hand and you choose one of them . that player discards"
        r" it",
    ),
    # "You control more Wizards than each other player" is a count at least one greater than
    # the greatest among the others (Peer Pressure, Thoughtbound Primoc).
    (
        r"\bthe number of ([^.,]+?) you control is at least the greatest the number of \1 you"
        r" control among each other player plus 1\b",
        r"you control more \1 than each other player",
    ),
    (
        r"\bthe number of players for whom you control more ([^.,]+?) than each other player"
        r" is at least 1\b",
        r"a player controls more \1 than each other player",
    ),
    (
        r"\beach player who you control more ([^.,]+?) than each other player\b",
        r"the player who controls the most \1",
    ),
    # The same comparison with one other player (Goblin Goon). The attacking player is the
    # player whose turn it is (CR 506.2).
    (
        r"\bunless the number of (\w+) you control is at least the number of \1 (defending"
        r" player|each player who it(?:'s)? your turn) controls plus 1\b",
        r"if you do not control more \1 than \2",
    ),
    (r"\beach player who it(?:'s)? your turn\b", "attacking player"),
    # "Whenever this enchantment or a legendary creature you control enters" names the
    # permanent itself first, so any other is "another" (Calix, Guided by Fate).
    (r"\bwhenever ~ or an? ", "whenever ~ or another "),
]
