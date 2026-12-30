"""Phrases that Oracle text and the renderer use for one another, such as who reveals a card,
who controls more permanents than whom and how many opponents a player has. `card_words.PHRASES`
holds them with its own, and applies these after them: its own have already made "that card" and
"it's" into "it", and "two or more opponents" into "at least two every-opponent"."""

from __future__ import annotations

import re

PHRASES: list[tuple[str, str]] = [
    # A delayed block trigger that lasts the turn is printed with its duration first
    # (Benefactor's Draught) or after the event (Mage Hunters' Onslaught). The comparison has
    # already moved a leading duration to the end of the sentence.
    (
        r"\b(whenever [^.,]+? blocks) ?, ([^.]*?) until end of turn ?\.",
        r"\1 this turn , \2 .",
    ),
    # Setting "power and toughness each equal to" an amount sets the base values (CR 613.4b),
    # and Oracle prints it both with and without "base" (Karn, Sydri).
    (
        r"\bbase power and (?:base )?toughness each equal to\b",
        "power and toughness each equal to",
    ),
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
    # "Unless you have two or more opponents" is the opposite of having fewer than two
    # (Morphic Pool and the other Battlebond lands).
    (
        r"\bif the number of every-opponent you have is less than (\w+)\b",
        r"unless you have at least \1 every-opponent",
    ),
    # "Dies" means "is put into a graveyard from the battlefield" (CR 700.4), which the renderer
    # spells out for a permanent that isn't a creature (U.S.S. Enterprise-C).
    (r"\benters or is put into a graveyard from the battlefield\b", "enters or dies"),
    (
        r"\bif-done , draw a card for each card discarded this way\b",
        "if-done , draw that many cards",
    ),
    # The greatest number any one opponent controls is the number "an opponent" controls at
    # most, each counted apart. `card_words` reads the comparisons with that count first.
    (
        r"\bthe greatest the number of ([^,.]+?) you control among every-opponent\b",
        r"the greatest number of \1 an opponent controls",
    ),
    # A token's creature types are stored as a set, which the renderer names in its own order,
    # not the order the card prints them.
    (r"\bsoldier wizard\b", "wizard soldier"),
    # A player who returns a card from their own graveyard picks it among the cards there, and
    # its owner's hand is theirs (Donnie & April, Adorkable Duo).
    (
        r"\bchooses a card from among ([^.]+?) cards in their graveyard ?\. return (?:it|that"
        r" card) to its owner(?:'s)? hand\b",
        r"returns a \1 card from their graveyard to their hand",
    ),
    # An activated ability that sacrifices another creature calls its power either
    # "the sacrificed creature's power" (Ghoulcaller Gisa) or "that creature's power"
    # (Shadowheart, Dark Justiciar). Earlier rules in `card_words` drop the possessive
    # and reduce "that creature's power" to "power".
    (r"\bthe sacrificed creature power\b", "power"),
    # "Put your choice of a first strike or trample counter" is "put a first strike or trample
    # counter": whoever puts the counter chooses its kind.
    (r"\bput your choice of (?=an? [^.]*?\bcounter\b)", "put "),
    # "Any player may activate this ability but only as a sorcery" is the renderer's "... this
    # ability. Activate only as a sorcery."
    (r"\bbut only as a sorcery\b", "activate only as a sorcery"),
]


def drop_defined_x(text: str) -> str:
    """Drops X when the same text defines it."""
    if "where x is" not in text:
        return text
    # Preserve the inclusive mana-value limit before dropping its X. Oracle may state the
    # creature's power directly, or define X at the end of the sentence.
    text = re.sub(
        r"\bmana value x or less\b(?=[^.]*\bwhere x is (?:~'s|its) power\b)",
        "mana value at most x",
        text,
    )
    return re.sub(r"(?<![\w{/+-])x(?![\w}/])", "", text)
