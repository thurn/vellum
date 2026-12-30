"""Whether two wordings of a card's rules text use the same words, whatever their phrasing.

The renderer (render_diff.py) and Oracle often word one instruction differently: "draw a card if
you control a Forest" and "if you control a Forest, draw a card", or "that creature" and "it". The
`card-text` check exists to find a clause that a definition leaves out, and a missing clause
takes its words with it. So this compares what is left of the differing paragraphs when the
phrasing is taken away:

- the words, without `FILLER` and in the singular, each counted once however often it is said;
- the numbers and mana symbols, each as often as it is said, since "{5}{B}" is not "{5}{B}{B}";
- the instructions in order ("draw", "discard"), with the number that follows, since "draw two
  cards, then discard three" is not "draw three cards, then discard two".

It cannot tell who does what to whom: "Cowards can't block Warriors" and "Warriors can't block
Cowards" are the same words. A card's scenarios show that, played in XMage and Forge, so
`card_text.needs_exact_text` holds a card that neither has confirmed to its exact text.
"""

from __future__ import annotations

import functools
import re
from collections import Counter
from collections.abc import Callable, Iterable
from dataclasses import dataclass
from typing import cast

from . import card_offers, card_phrases, catalogs, render_diff

# Words that say how a sentence is put together or point back at something already named. "You",
# "may", "control", "owner", "instead", "until" and "not" are not here: they say who acts, and
# whether and for how long.
FILLER: frozenset[str] = frozenset(
    (
        "a an the ~ it its they them their that this those these is are be been and or then if as "
        "of to in on from with for by at into onto under each all do does did so when whenever "
        "where also there have has get gain who which than equal number put return "
        "choose way"
    ).split()
)

NUMBERS: dict[str, str] = {
    word: str(value)
    for value, word in enumerate(
        "one two three four five six seven eight nine ten".split(), start=1
    )
}

# The word that stands for all of a player's opponents, however a text names them.
EVERY_OPPONENT = "every-opponent"

# Phrases that Oracle and the renderer use for one another.
PHRASES: list[tuple[str, str | Callable[[re.Match[str]], str]]] = [
    # "If a creature dealt damage this way would die this turn" is said of what the damage
    # just before was dealt to, which the renderer calls "it".
    (r"\bif a creature dealt damage this way would die\b", "if it would die"),
    # An Aura's land that becomes a creature "in addition to its other types" is still a land
    # (CR 205.1b). This comes before the rules below, which drop those words.
    (
        r"\b(enchanted (?:plains|island|swamp|mountain|forest|land) becomes [^.]*?"
        r"\bcreature(?: with \w+)?) in addition to its other types until end of turn ?\.",
        r"\1 until end of turn . it's still a land .",
    ),
    # A permanent put into a graveyard from the battlefield dies (CR 700.4).
    (
        r"\b(enchanted (?:plains|island|swamp|mountain|forest|land)) is put into a graveyard\b",
        r"\1 dies",
    ),
    # "Return this card from your graveyard" returns it only if you own it, which the
    # renderer says as a condition. A card goes to its owner's hand (CR 400.3).
    (
        r"\bif ~ is a card you own ?, you may return ~ to its owner's hand\b",
        "you may return ~ from your graveyard to your hand",
    ),
    # "Enchanted creature and other creatures that share a creature type with it" is one set:
    # the enchanted creature, and each creature that shares a type with it. The renderer says it
    # as a choice from among the two. Only the whole phrase is matched.
    (
        r"\benchanted creature and other creatures that share a creature type with it\b",
        "permanent among enchanted creature or permanent that shares a creature type with "
        "enchanted creature",
    ),
    # An Aura that returns from your graveyard attached to the creature that entered: the
    # renderer says the creature as a permanent among it, and leaves out the zone.
    (
        r"\breturn ~ from your graveyard to the battlefield attached to that creature\b",
        "return ~ to the battlefield attached to a permanent among it",
    ),
    # "If it's a snow card, you may reveal it and put it into your hand", said of the one card
    # looked at, is a choice of that card only if it fits, which the renderer words as choosing
    # one from among it. The card is yours, so your hand is its owner's.
    (
        r"\bif (?:it's an? ([^.,]+?) card|that card is (snow)) ?, you may reveal it and put it "
        r"into your hand\b",
        r"you may choose a \1\2 card from among it . reveal it and put it into its owner's hand",
    ),
    # "Damage that would be dealt by it" is the damage it would deal. Only the verb is changed, so
    # that no other words move.
    (r"\bwould be dealt( this turn)? by\b", r"would deal\1 by"),
    # "Sacrifice it unless you sacrifice two Mountains" is a choice to make that sacrifice, with
    # the permanent sacrificed if it isn't made. A definition says it as the choice followed by
    # "if you don't".
    (
        r"\bsacrifice it unless you sacrifice ([^.]+?) ?\.",
        r"you may sacrifice \1 . if you don't , sacrifice it .",
    ),
    # A card with suspend that is exiled with a time counter on it is suspended (CR 702.62b),
    # and the renderer says the counter. Its abilities that ask work only in exile.
    (r"\bif ~ has a time counter on it\b", "if ~ is suspended"),
    # A permanent that "didn't have a <kind> counter" "had no <kind> counters" on it.
    (
        r"\bdidn't have (?:(?:a|an|any) )?(?=[^.,]*\bcounters?\b)",
        "had no ",
    ),
    # "You attacked with N or more creatures" and "N or more creatures you controlled attacked"
    # count the same declared attackers.
    (
        r"\b(\w+) or more creatures you controlled attacked\b",
        r"you attacked with \1 or more creatures",
    ),
    # To play a card is to play it as a land or cast it as a spell (CR 701.18a), which the
    # renderer says in one word.
    (r"\bplay lands and cast spells from among (?:those )?cards\b", "play cards"),
    # A creature card revealed to pay a cost is chosen from the hand, which the renderer
    # calls the chosen creature or card. Only that cost is matched, so that another choice
    # still differs.
    (
        r"(\breveal a creature card from your hand\b.*?)\bthe chosen creature or card\b",
        r"\1the revealed card",
    ),
    # Oracle's "the chosen name" or "the chosen type" is the renderer's "that name" or "that
    # type": the one that was just chosen.
    (r"\bthe chosen (?:creature )?(name|type)\b", r"that \1"),
    # "Round up each time" rounds up each of three halves, and "Round down each time" down.
    # All three must round the same way, so that one that differs, or a fourth, still differs.
    (
        r"\bhalf ([^.]*?) ?, rounded (up|down) ?, then ([^.]*?\bhalf [^.]*?) ?, rounded \2 ?, "
        r"then ([^.]*?\bhalf [^.]*?) ?, rounded \2 ?\.",
        r"half \1 , then \3 , then \4 . round \2 each time .",
    ),
    # A Pact says "pay [cost]. If you don't, you lose the game", which the renderer words
    # as losing the game unless you pay that cost.
    (
        r"\byou lose the game unless you pay ((?:\{[^}]+\} ?)+)\.",
        r"pay \1. if you don't, you lose the game.",
    ),
    # An opening-hand card says "the first upkeep", which its delayed trigger says as the
    # next upkeep: nothing has had an upkeep when the card is revealed.
    (
        r"\bat the beginning of the first upkeep\b",
        "at the beginning of the next upkeep",
    ),
    # Some opponent is poisoned exactly when the greatest number of poison counters among the
    # opponents is at least one, which is how a continuous effect has to ask it.
    (
        r"\bthe greatest the number of your poison counters among each opponent is at least 1\b",
        "an opponent is poisoned",
    ),
    # "The creature with the greatest power or tied for the greatest power" is a creature
    # whose power is at least the greatest, which is how the renderer says it.
    (
        r"\b(creature|artifact) with the greatest (power|mana value) or tied for the"
        r" greatest \2\b",
        r"\1 with \2 greater than or equal to the greatest \2 among \1s",
    ),
    # The cards a player "has drawn" this turn are the cards they "drew" this turn.
    (r"\b(?:has|have) drawn\b(?=[^.]*\bthis turn\b)", "drew"),
    (r"\b(they|you)'ve drawn\b(?=[^.]*\bthis turn\b)", r"\1 drew"),
    # Cycling a card discards it (CR 702.29a), so the cards cycled are among those discarded.
    (r"\byou've cycled or discarded\b", "you've discarded"),
    # A life total that becomes equal to a number becomes that number.
    (r"\blife total becomes equal to\b", "life total becomes"),
    # An alternative cost of {0} is paid with nothing. A definition says it as one of no mana, which
    # the renderer words as other cards print it (Fierce Guardianship).
    (
        r"\bpay \{0\} rather than pay ~'s mana cost\b",
        "cast ~ without paying its mana cost",
    ),
    # A creature's power and toughness together: "a 1/1 creature" is a creature with power 1
    # and toughness 1, which the renderer says as two tests of one creature.
    (
        r"\b(creature(?: you control)?) with power (\d+) with toughness (\d+)\b",
        r"\2/\3 \1",
    ),
    # Discarding your hand discards every card in it.
    (r"\bdiscard all the cards in your hand\b", "discard your hand"),
    # Grandeur discards "another card named ~" from your hand. The ability is activated from
    # the battlefield, so any card of that name in your hand is another card.
    (r"\bdiscard another card named\b", "discard a card named"),
    # One life per card in hand is life equal to the size of that hand.
    (
        r"\bgain 1 life for each card in your hand\b",
        "gain life equal to the number of cards in your hand",
    ),
    # A permanent or card you own goes to your own hand, which the renderer says by its owner.
    (
        r"(\byou own to )(?:its owner's|their owner's|their owners') hands?\b",
        r"\1your hand",
    ),
    # "Create ten of those tokens instead" repeats the token the sentence before created, which
    # the renderer describes again. Both descriptions must match word for word.
    (
        r"(\bcreate \w+ (\d+/\d+ [^.]*? creature) tokens?((?: with [^.]*?)?) ?\. "
        r"if [^.]*?, create \w+ )\2 tokens\3\b",
        r"\1of those tokens",
    ),
    # A search for cards of a stated quality may find fewer than asked (CR 701.23b), so "up
    # to X basic land cards" and "X basic land cards" allow the same. Not so for any X cards.
    # The X may already be gone, as a count that "where X is" defines.
    (r"\bfor up to (?=(?:x )?\s*basic land cards\b)", "for "),
    # A counter for each one on the source is as many as it has: the renderer says them as
    # the source's counters.
    (
        r"\bput an? ([+-]1/[+-]1) counter on (target \w+) for each \1 counter on ~",
        r"put ~'s \1 counters on \2",
    ),
    # A count over two zones is rendered as two counts added: the cards in exile and the
    # cards in the graveyard are disjoint, so the sum is the total the card names.
    (
        r"\bnumber of instant or sorcery cards you own in exile plus the number of instant"
        r" and sorcery cards in your graveyard\b",
        r"total number of instant and sorcery cards you own in exile and in your graveyard",
    ),
    # "Addendum — If you cast this spell during your main phase": the renderer says the phase
    # of the cast as a condition read while casting.
    (
        r"\bit's your main phase as you cast ~",
        "you cast ~ during your main phase",
    ),
    # A look that lets its player take up to some number of cards lets them take none, which the
    # renderer leaves "you may" out of.
    (r"\byou may (reveal up to \w+ [^.]*? from among)\b", r"\1"),
    # An Aura that gives an enchanted Equipment an ability, as the Runes do: the renderer names
    # what that ability is attached to from the Aura's side.
    (
        r'(\bis an equipment ?, it has " ?)equipped creature\b',
        r"\1enchanted permanent",
    ),
    # One opponent alone controls that many exactly when the largest count among them
    # does. This comes before "each opponent" is read as every opponent.
    (
        r"\bthe greatest the number of ([^,.]+?) you control among each opponent is at"
        r" least (\w+)\b",
        r"an opponent controls at least \2 \1",
    ),
    (
        r"\bthe greatest the number of cards in your graveyard among each opponent is at"
        r" least (\w+)\b",
        r"an opponent has at least \1 cards in their graveyard",
    ),
    # One opponent controls none exactly when the fewest any of them controls is zero.
    (
        r"\bthe least the number of ([^,.]+?) you control among each opponent is equal to"
        r" 0\b",
        r"an opponent controls no \1",
    ),
    # One opponent has less life than you exactly when the least life total among them is less
    # than yours.
    (
        r"\byour life total is greater than the least your life total among each opponent\b",
        "you have more life than an opponent",
    ),
    # A number read from last known information is said in the present.
    (r"\bmana value was (\d+) or less\b", r"mana value is at most \1"),
    # Bushido is the trigger it abbreviates (CR 702.45a).
    (
        r"\bbushido (\d+)\b",
        r"whenever ~ blocks or becomes blocked, it gets +\1/+\1 until end of turn",
    ),
    # Damage equal to an amount names its target before or after the amount.
    (
        r"\bdamage (to target [\w ]+?) equal to (twice the number of times it was kicked)\b",
        r"damage equal to \2 \1",
    ),
    # Twice a count is two damage for each one counted, or two life.
    (
        r"\bgain 2 life for each time it was kicked\b",
        "gain life equal to twice the number of times it was kicked",
    ),
    (
        r"\bdamage equal to twice the number of (\w+?)s\b",
        r"2 damage for each \1",
    ),
    # Any number includes none, so "you may tap any number" is choosing any number and
    # tapping them, and what is then counted for each one tapped is "that many". The whole
    # instruction is matched, so that a tap that is left out still differs.
    (
        r"\bchoose any number of (untapped (\w+?)s) you control ?\. tap them ?\."
        r" draw that many cards\b",
        r"you may tap any number of \1 you control. draw a card for each \2 tapped this way",
    ),
    (
        r"\bchoose any number of untapped creatures you control ?\. tap them ?\."
        r" ~ gets \+x/\+x until end of turn ?, where x? ?is that many\b",
        # The comparison has already read Oracle's "for each" as a defined X with its
        # nouns singular, and `spoken` has dropped the X itself.
        r"you may tap any number of untapped creatures you control. ~ gets +x/+x until end"
        r" of turn, where is the number of creature tapped thi way",
    ),
    # These two come first, so that the rewrites below read the result on both sides.
    # A card that goes back into its owner's library is shuffled there by its owner, or
    # just shuffled into it (Lembas, Dread).
    (
        r"\bits owner shuffles it into their library\b",
        "shuffle it into its owner's library",
    ),
    # "If a creature card is revealed this way" asks what "if it's a creature card" asks of
    # the card an optional reveal showed.
    (r"\bif (an? [\w ]+? card) is revealed this way\b", r"if it's \1"),
    # The controller of a permanent an opponent controls, who may then search, is "its
    # controller" or "that player" (Assassin's Trophy, Boseiju, Who Endures).
    (
        r"\bits controller may search their library\b",
        "that player may search their library",
    ),
    # A card just discarded is "it" or "the discarded card", and is exiled "from your
    # graveyard" or just exiled.
    (r"\bif the discarded card was (?=an? )", "if it's "),
    (r"\bexile it from your graveyard\b", "exile it"),
    # In a free-for-all every other player is an opponent, so choosing "another player" who
    # then gains control of something is "an opponent gains control". The "you" that the
    # next sentence names again after "that player" goes with it.
    (
        r"\bchoose another player ?\. that player gains control of ([^.]+?) ?\. you draw\b",
        r"an opponent gains control of \1 . draw",
    ),
    # "Exile the top two cards of target opponent's library" is also said of that opponent:
    # "target opponent exiles the top two cards of their library".
    (
        r"\bexile the top (\w+) cards of target opponent's library\b",
        r"target opponent exiles the top \1 cards of their library",
    ),
    # A permanent that enters tapped on other players' turns says so either way.
    (r"\benters tapped if it's not your turn\b", "enters tapped unless it's your turn"),
    # A card exiled alone is "the exiled card" or "that card", and "this turn" is "until end
    # of turn" of a permission to cast it.
    (
        r"\byou may cast the exiled card this turn\b",
        "you may cast that card until end of turn",
    ),
    # "You and target opponent each draw a card" is each of the two drawing, you first.
    (
        r"\byou and target opponent each draw (a card|\w+ cards)\b",
        r"draw \1 . target opponent draws \1",
    ),
    # The next combat phase is the next combat.
    (r"\bnext combat phase this turn\b", "next combat this turn"),
    # One permanent of a kind is enough: "if you control one or more Eggs" is "if you control
    # an Egg".
    (r"\bif you control one or more (\w+?)s\b", r"if you control a \1"),
    # A comparison with one number says "exactly" or not.
    (r"\bis exactly (\d+)\b", r"is \1"),
    # One player attacks, so "a player attacks with three or more creatures" (Aurelia) and
    # "three or more creatures attack" (Argent Dais) say the same.
    (
        r"\bwhenever a player attacks with (\w+ or more [\w ]*?creatures)\b",
        r"whenever \1 attack",
    ),
    # Damage and losses to all of a player's opponents.
    (r"\beach of your opponents\b", "each opponent"),
    # Only a face-down permanent can be turned face up (Sumala Sentry says it, Secret Plans
    # doesn't).
    (
        r"\bwhenever a face-down permanent you control is turned face up\b",
        "whenever a permanent you control is turned face up",
    ),
    # Excess damage "was dealt to that creature" or the creature "is dealt" it.
    (
        r"\bif excess damage was dealt to that creature this way\b",
        "if that creature is dealt excess damage this way",
    ),
    # A type added to what was just returned: "it's a Spirit" or "it becomes a Spirit".
    (
        r"(\bcounter on it\. )it's (an? \w+ in addition to its other types)\b",
        r"\1it becomes \2",
    ),
    # A card put into a graveyard this turn may have come from anywhere, said or not.
    (r"\bput there from anywhere this turn\b", "put there this turn"),
    # A cost that a player may pay is paid with their choice, which cards say or leave out.
    (r"(\bunless [^.]*?) of (?:their|your) choice\b", r"\1"),
    # A trigger another trigger grants for the turn: "when [X], whenever [Y] this turn, [Z]",
    # or with the duration before it, which normalizes to the end of the instruction.
    (
        r"(\bwhen(?:ever)? [^,.]+? ?, whenever [^,.]+?) ?, ([^,.]+?) until end of turn\b",
        r"\1 this turn , \2",
    ),
    # A tally of this turn is said in the perfect or the past.
    (r"\byou've gained\b", "you gained"),
    (r"\byou've discarded\b", "you discarded"),
    # A second change of size is "additional" or not.
    (r"\b(gets?) an additional (?=[+-])", r"\1 "),
    # A delayed return names the exiled card "it" or "that card".
    (r"\breturn (?:it|that card) to the battlefield\b", "return it to the battlefield"),
    # Whether the card a condition asks about "is" or "was" of a kind, after it was exiled.
    (r"\bif it was a (\w+) card\b", r"if it's a \1 card"),
    # The duration of a permission to use one card stands before or after it.
    (
        r"\buntil the end of your next turn, you may (cast|play) that card\b",
        r"you may \1 it until the end of your next turn",
    ),
    # A spell's own timing permission: "~ has flash as long as [X]" or "If [X], you may cast ~
    # as though it had flash".
    (
        r"~ has flash as long as ([^.]+)",
        r"if \1, you may cast ~ as though it had flash",
    ),
    # A rule for one object stands under either word: "~ can't be blocked if [X]".
    (r"(~ can't be blocked) if\b", r"\1 as long as"),
    # A void spell's "[X]. Void — [Y] instead if [void]." renders as "If [void], [Y].
    # Otherwise, [X].". A spell's paragraphs are one, so the ability word is mid-text. Both
    # rewrites are tied to void, so no other "otherwise" is read away.
    (r"\. ?void ?— ?", ". "),
    # Likewise delirium on a spell's second paragraph. An ability word has no rules meaning.
    (r"\. ?delirium ?— ?", ". "),
    # And descend, which a spell's later sentence may begin with.
    (r"\. ?descend \d ?— ?", ". "),
    (r"(\ba spell was warped this turn, .*?\. )otherwise,", r"\1instead"),
    # A permanent remembers only that it was cast, whoever cast it, and Oracle text says so
    # either way of the permanent that just entered.
    (r"\bif it was cast\b", "if you cast it"),
    # A connive's own "when it connives this way" is the "when you do" of the trigger.
    (r"\bwhen it connives this way\b", "when you do"),
    # A creature that an instruction just targeted to exile was exiled if "you do".
    (
        r"(\bexile [^.]*?target (?:other )?creature\b[^.]*\. )if a creature is put into "
        r"exile this way\b",
        r"\1if you do",
    ),
    # A card that "is put into exile this way" is at least one that "was exiled this way".
    (
        r"\bif an? ((?:\w+ )?card) is put into exile this way\b",
        r"if at least one \1 was exiled this way",
    ),
    # One of the cards looked at is a card from among them.
    (r"\bone of those cards\b", "a card from among them"),
    # A choice of one untapped permanent other than this one, then a tap of it.
    (
        r"\bchoose an? (untapped [\w ]+?) you control other than ~ ?\. tap it\b",
        r"tap another \1 you control",
    ),
    # A loop over the players who control one, said as a condition and then every player.
    (
        r"\bif there are one or more ([^,.]+?)s each player controls ?, each player\b",
        r"each player who controls a \1",
    ),
    # A creature that attacks while there is exactly one attacking creature attacks alone
    # (CR 506.5).
    (
        r"(\bis attacking) and there (?:are|is) exactly one attacking creatures?(?= ?(?:[.,]|$))",
        r"\1 alone",
    ),
    # Mana values that are counted, not the objects that have them, are the different ones.
    (r"\bthe number of different mana values\b", "the number of mana values"),
    # A condition made of filler alone: without it, what follows always happens.
    (
        r"\b(if|when) (?:you|they|(?:that|the|a) player|its controller) do(?:es)?\b",
        r"\1-done",
    ),
    # Damage that any recipient may be dealt is named by Oracle or left out.
    (r" to (?:a|that) permanent or player\b", ""),
    (r"\btwice that much damage\b", "double that damage"),
    # "That amount of damage" is what Oracle says when another number stands between the
    # damage that was dealt and the amount, and "that much damage" otherwise.
    (r"\bthat amount of damage\b", "that much damage"),
    # What becomes of a card that wasn't put onto the battlefield.
    (
        r"\bif you don't put (?:the|that|it) ?(?:card )?onto the battlefield, put it\b",
        "otherwise, put it",
    ),
    (r"\ba creature you controlled died\b", "a creature died under your control"),
    (r"\b(?:that|those) (?:card|creature|permanent|spell|token)s?\b", "it"),
    # A permanent that "becomes a 5/5 green Plant Boar creature with haste" is rendered one
    # characteristic at a time, each type added to the ones it has (CR 205.1b).
    (
        r"\bhas base power and toughness (\w+/\w+) ?, (?:becomes (\w+) ?, )?"
        r"(gains haste ?, )?becomes a creature in addition to its other types ?, and "
        r"becomes an? ([a-z ]+?) in addition to its other types\b",
        lambda match: " ".join(
            word
            for word in (
                "becomes a",
                match[1],
                match[2],
                match[4],
                "creature",
                "with haste" if match[3] else None,
            )
            if word
        ),
    ),
    # "Becomes a 3/3 Monk creature" is rendered only of types added to the permanent's own,
    # which keeps the others (CR 205.1b). A type that is set renders in other words.
    (
        r"\b(becomes? an? [+-]?\w+/\w+ [^.]*?\bcreature(?: with [a-z ,]+?)?) in addition to "
        r"(?:its|their) other types\b",
        r"\1",
    ),
    # "They lose 3 life" names a player again: only players lose life.
    (r"\bthey lose (?=(?:(?:\d+|x) life|half their life)\b)", "that player loses "),
    # A card just exiled is played "from exile", which Oracle text says or leaves out.
    (r"\b(may (?:play|cast) (?:it|that card|those cards|them)) from exile\b", r"\1"),
    # A card returned under a player's control goes to the battlefield, said or not.
    (
        r"\b(return (?:it|that card|that creature)) to the battlefield (?=under\b)",
        r"\1 ",
    ),
    # Counters added to a permanent as it arrives are added to any it gets anyway.
    (r"\badditional (?=[+-]\d+/[+-]\d+ counters?\b)", ""),
    # Oracle text shortens "entered the battlefield this turn" to "entered this turn".
    (r"\b(enter(?:s|ed)?) the battlefield this turn\b", r"\1 this turn"),
    # A granted trigger that lasts the turn says so before or after its event. Only the
    # leading form is read: a trailing "until end of turn" may belong to what the trigger does.
    (
        r"(^|[.—] ?)until end of turn ?, (whenever [^.]*?\b(?:attacks?|dies?|enters?|casts?))\b",
        r"\1\2 this turn",
    ),
    # An artifact creature keeps its other types (CR 205.1b), said or not.
    (
        r"\b(becomes? an artifact creature) in addition to (?:its|their) other types\b",
        r"\1",
    ),
    # A Class refers to itself by its type, where the rendered text names it.
    (r"\bthis class\b", "~"),
    # Only effects create tokens, so these are one rule.
    (r"\ban effect would create\b", "would create"),
    (r"\b(?:would be|is|are) created\b", "create"),
    (r"\b(?:would|it) creates?\b", "create"),
    (r"\bless than or equal to\b", "at most"),
    (r"\bgreater than or equal to\b", "at least"),
    (r"\bpermanent that's one or more colors\b", "colored permanent"),
    # Both set the base power and toughness, whichever side of the types says them. The renderer
    # already says a color as Oracle does.
    (
        r"\b(becomes?) an? (?!(?:white|blue|black|red|green|colorless)\b)"
        r"([a-z']+ [a-z' ]+?) with base power and toughness (\d+/\d+)",
        r"\1 a \3 \2",
    ),
    # "Each Aura you control that's attached to a creature" says no more than the participle alone.
    (r"\b(?:that's|that are) attached to\b", "attached to"),
    # The turn cannot change while a spell is being cast or a trigger of that turn resolves.
    (r"\bif it(?:'s| is) your turn\b", "during your turn"),
    # A counted amount of one chosen color is said either way.
    (
        r"\bchoose a color\. add an amount of mana of that color equal to\b",
        # No x here: `spoken` has already dropped it from the side that says "where x is".
        "add mana of any one color, where",
    ),
    # "Them" after a mill is the cards milled this way.
    (r"\bfrom among the (?:cards milled this way|milled cards)\b", "from among them"),
    # A card in your graveyard is yours, so its owner's control is your control.
    (
        r"(\byour graveyard to the battlefield(?: tapped)?) under (?:its|their) "
        r"(?:owner's|owners') control\b",
        r"\1",
    ),
    # A spell's cost is set before it counts as cast, so for its own reduction "another spell
    # this turn" is "a spell this turn".
    (
        r"(~ costs (?:\{\w+\})+ less to cast if you've cast )another(?= spell this turn\b)",
        r"\1a",
    ),
    # A permanent only ever untaps in its controller's untap step (CR 502.3), so a lock that
    # the renderer says of "your" untap step is the one Oracle says of its controller's.
    (r"\b(doesn't untap during) its controller's (untap step)\b", r"\1 your \2"),
    # A cost that falls with the life the opponents lost this turn (the total of all of them).
    # Oracle's "for each" form arrives here with its nouns already singular.
    (
        r"\bcost(s?) \{x\} less to cast, where\s+is the amount of life each opponent lost this "
        r"turn\b",
        r"cost\1 {1} less to cast for each 1 life your opponent have lost thi turn",
    ),
    # A spell that can't be cast unless something holds is cast only if it does.
    (r"\byou can't cast ~ unless\b", "cast ~ only if"),
    # "Add {R} for each 1 life your opponents have lost this turn" arrives here as an amount
    # equal to "the number of 1 life" they lost, and is rendered as the amount of life they
    # lost: both are the total of all of them.
    (
        r"\b(add an amount of \{[wubrgc]\} equal to the )amount of life each opponent lost "
        r"this turn\b",
        r"\1number of 1 life your opponent have lost thi turn",
    ),
    # A step of every player's turn is "each player's end step" or "each end step".
    (r"\beach player's end step\b", "each end step"),
    # "For each {U}{U} spent to cast it, draw a card" is "draw a card for each ...".
    (
        r"\bfor each (\{[wubrg]\} ?\{[wubrg]\}) spent to cast (?:~|it), ([^.\n]+)",
        r"\2 for each \1 spent to cast it",
    ),
    # Without teams, each other player is an opponent.
    (r"\bfor each other player\b", "for each opponent"),
    # Several targets of several opponents are controlled by "an opponent" or by "your
    # opponents".
    (
        r"(\btarget (?:[\w-]+ )?(?:creatures|permanents|planeswalkers)) your opponents control\b",
        r"\1 an opponent controls",
    ),
    # Oracle text once said "a permanent entering the battlefield causes" a trigger, and now
    # says "entering".
    (r"\bentering the battlefield causes\b", "entering causes"),
    # The cards all of a player's opponents have drawn this turn are those each of them drew.
    (
        r"\bcard your opponents? have drawn (thi|this) turn\b",
        r"card each opponent drew \1 turn",
    ),
    # Every opponent is not the same as one of them ("target opponent", "an opponent"). The two
    # agree only in a game of two players, so XMage and Forge cannot tell them apart in one.
    (r"\b(?:each opponent|(?:your )?opponents)\b", EVERY_OPPONENT),
    # "And/or" says no more than "and" or "or", which are filler.
    (r"\band/or\b", "and"),
    # One counter of a kind is enough: "has one or more +1/+1 counters on it" is "has a +1/+1
    # counter on it".
    (r"\bhas one or more (\S+) counters on (it\b|~)", r"has a \1 counter on \2"),
    # Attacking with creatures and their attacking are one event. "Two or more" is another.
    (
        r"\bwhenever you attack with one or more ([^,.]+?),",
        r"whenever one or more \1 you control attack,",
    ),
    (r"\b(\w+) or more\b", r"at least \1"),
    (r"\b(\w+) or less\b", r"at most \1"),
    (r"\b(?:do|does|did|is|are|has|have)n't\b", "not"),
    (r"'(?:s|re|ve)\b|(?<=s)'(?=\s|$)", ""),
    # A trigger that lasts the turn says so in its event or before it. The latter reads as
    # "copy it until end of turn" once durations are moved to the end.
    (
        r"\b(whenever you cast [^,.]+), (copy (?:it|that spell)) until end of turn\b",
        r"\1 this turn, \2",
    ),
    (r"\bfrom among the milled cards\b", "from among them"),
    # Up to a number includes none, so "you may" adds nothing.
    (r"\byou may (put up to \w+)\b", r"\1"),
    # Any number includes none, so "you may" adds nothing, and a player sacrifices only
    # what they control.
    (r"\byou may sacrifice any number of\b", "sacrifice any number of"),
    (
        r"\b(sacrifice any number of (?:\w+ )?(?:permanents|creatures|lands|artifacts))"
        r" you control\b",
        r"\1",
    ),
    (
        r"\bchoose a color\. add one mana of that color for each different (\w+)"
        r" among ([^.]+)",
        r"add mana of any one color, the number of different \1 among \2",
    ),
    (r"\bcast the exiled card\b", "cast it"),
    # A permanent other than the source is "another" one (Blizzard Strix).
    (
        r"\btarget (permanent|creature)( you control)? other than ~",
        r"another target \1\2",
    ),
    # The same of a nonland permanent (Admonition Angel). "Up to one" such target is "up to one
    # other target", which is left alone.
    (
        r"(?<!up to one )\btarget nonland permanent other than ~",
        "another target nonland permanent",
    ),
    # A creature you had enter is one that entered under your control, whether or not it is
    # still there (Zhalfirin Decoy).
    (
        r"\byou had (an?|another) (creature|artifact|land) enter the battlefield under your"
        r" control\b",
        r"\1 \2 entered the battlefield under your control",
    ),
    # Losing or gaining life equal to a count is losing or gaining 1 life for each one counted (Rotwidow Pack). Only
    # where the count ends the sentence: an X that other instructions share stays as written.
    (
        r"\b(loses?|gains?) life equal to the number of (El|Dwar|Wol|Werewol)ves you control(?= ?\.)",
        r"\1 1 life for each \2f you control",
    ),
    (
        r"\b(loses?|gains?) life equal to the number of (\w+?)ies you control(?= ?\.)",
        r"\1 1 life for each \2y you control",
    ),
    (
        r"\b(loses?|gains?) life equal to the number of (\w+?)s you control(?= ?\.)",
        r"\1 1 life for each \2 you control",
    ),
    # "No other creatures of yours" is "you don't control another".
    (r"\byou control no other (\w+?)s\b", r"you not control another \1"),
    # "A creature other than ~" is "another creature" of an ability on ~.
    (r"\b(controls?) an? ([^,.]+?) other than ~", r"\1 another \2"),
    # After a search by another player, your own instruction may say "you" again.
    (r"(\bthen shuffle ?\. )you create\b", r"\1create"),
    (r"\byou draw a card and you lose\b", "you draw a card and lose"),
    # A single exiled card cannot satisfy both complementary type tests.
    (
        r"(\bexile target card from a graveyard ?\. if a (\w+) card was exiled "
        r"this way ?, [^.]+\. )otherwise ?, if a non\2 card was exiled this way\b",
        r"\1if a non\2 card was exiled this way",
    ),
    (r"\bif a (\w+) card is exiled this way\b", r"if a \1 card was exiled this way"),
    # The cards you just exiled "were exiled this way".
    (
        r"\bif you exiled an? (land|nonland) card this way\b",
        r"if at least one \1 card was exiled this way",
    ),
    # An opponent named again is "that opponent" or "that player".
    (r"\bthat opponent\b", "that player"),
    # A card in exile that is targeted is "target exiled card" or "target card in exile".
    (r"\btarget exiled ((?:creature )?card)\b", r"target \1 in exile"),
    # "A card for each verse counter" is "a number of cards equal to the number of verse
    # counters".
    (
        r"\b(draws?) a card for each ([\w+/-]+) counter on\b",
        r"\1 a number of cards equal to the number of \2 counters on",
    ),
    # "Other Elves you control" is rendered "other Elf creatures you control" by some
    # definitions, and likewise for Clerics and Soldiers. Only the plural, so "an Elf creature
    # card" keeps its words.
    (r"\b(?:elves|elf creatures)\b", "elf"),
    (r"\b(cleric|soldier) creatures\b", r"\1"),
    # Treefolk and Kithkin are their own plurals, which the renderer writes with an "s".
    (r"\b(treefolk|kithkin)s\b", r"\1"),
    # A permanent only dies, or is exiled by this trigger, from the battlefield (CR 700.4), which
    # the God-Eternals say and the renderer does not.
    (
        r"\bdies or is put into exile from the battlefield\b",
        "dies or is put into exile",
    ),
    # The life gained is what the instruction before dealt (Enter the God-Eternals).
    (
        r"\byou gain life equal to the damage dealt this way\b",
        "you gain that much life",
    ),
    # "Mana of the same color" is any one of the five colors, which the renderer lists.
    (
        r"\bat least three white mana was spent to cast (?:~|it) ?, at least three blue mana"
        r" was spent to cast (?:~|it) ?, at least three black mana was spent to cast (?:~|it)"
        r" ?, at least three red mana was spent to cast (?:~|it) ?, or at least three green"
        r" mana was spent to cast (~|it)",
        r"at least three mana of the same color was spent to cast \1",
    ),
    # A card that says both events of one ability ("when you cycle this card or when this
    # creature dies"), which the renderer says as one verb phrase. Both name the same two events.
    (
        r"\bwhen(?:ever)? you cycle ~ and when(?:ever)? ~ dies\b",
        "when ~ is cycled or dies",
    ),
    # "Target card other than a basic land card" is one that isn't a basic land card.
    (r"\bother than a basic land card\b", "that is not a basic land card"),
    # "Roll a six-sided die" and "roll a d6" are the same instruction (CR 706.1a).
    (r"\bsix-sided die\b", "d6"),
    # "They're still lands" adds the creature type to what the lands already are (CR 205.1b),
    # which the renderer says beside their base power and toughness.
    (
        r"\b(become) creatures in addition to their other types and have base power and"
        r" toughness (\d+/\d+) until end of turn\b",
        r"\1 \2 creatures until end of turn . still lands",
    ),
    # A card put from your hand on the bottom of a library goes to yours, which you own
    # (CR 400.3). The renderer chooses the cards, then moves them.
    (
        r"(?:, then| ?\.) choose (a|two) cards? from among your hand ?\. put (?:it|them) on"
        r" the bottom of (?:its|their) owners? librar(?:y|ies)\b",
        r", then put \1 cards from your hand on the bottom of your library",
    ),
]
PHRASES += card_offers.PHRASES + card_phrases.PHRASES

# "2", "+1/+1", "-X/-X", "X" and "{2}".
AMOUNT: re.Pattern[str] = re.compile(
    r"\{[^}]*\}|x|[+-]?(?:\d+|x)(?:/[+-]?(?:\d+|x))?", re.IGNORECASE
)

# What a player is told to do, beside the keyword actions of the Comprehensive Rules (CR 701).
PLAIN_ACTIONS: tuple[str, ...] = ("add", "deal", "draw", "look", "lose")
# Keyword actions that rules text mostly says in a condition or as a noun: "if you cast it",
# "a +1/+1 counter". Their place in a sentence is phrasing.
NOT_INSTRUCTIONS: frozenset[str] = frozenset(("cast", "counter"))
# The instructions whose number says how many.
COUNTED: frozenset[str] = frozenset("discard draw lose mill scry surveil".split())


def singular(word: str) -> str:
    """Plain English plurals and verb endings: "cards", "draws" and "libraries" become "card",
    "draw" and "library"."""
    if word in ("fungi", "fungus"):
        return "fungus"
    if len(word) > 4 and word.endswith("ies"):
        return word[:-3] + "y"
    if len(word) > 3 and word.endswith("s") and not word.endswith("ss"):
        return word[:-1]
    return word


@functools.cache
def catalog(name: str) -> tuple[str, ...]:
    found = cast(dict[str, list[str]], catalogs.load()["catalogs"])
    return tuple(entry.lower() for entry in found[name])


@functools.cache
def actions() -> frozenset[str]:
    return frozenset(
        singular(word)
        for word in [*catalog("keyword-actions"), *PLAIN_ACTIONS]
        if " " not in word and word not in NOT_INSTRUCTIONS
    )


@functools.cache
def ability_word() -> re.Pattern[str]:
    """An ability word, such as Landfall, and its dash. It has no rules meaning (CR 207.2c)."""
    written = "|".join(re.escape(word) for word in catalog("ability-words"))
    return re.compile(rf"(^|• ?)(?:{written}) ?— ?", re.IGNORECASE)


def spoken(paragraph: str) -> list[str]:
    """The words of a normalized paragraph that carry its meaning, in order."""
    text = card_phrases.drop_defined_x(ability_word().sub(r"\1", paragraph).lower())
    for pattern, plain in PHRASES:
        text = re.sub(pattern, plain, text)
    out: list[str] = []
    for said in render_diff.words(text):
        word = said.strip("'")
        if not re.search(r"[\w~{]", word) or word in FILLER:
            continue
        plain = singular(NUMBERS.get(word, word))
        if plain not in FILLER:
            out.append(plain)
    return out


def instructions(words: list[str]) -> list[str]:
    """The instructions among `words`, in order, each with its number: `["draw 2", "discard 3"]`."""
    out: list[str] = []
    for at, word in enumerate(words):
        if word in actions():
            after = words[at + 1] if at + 1 < len(words) else ""
            counted = word in COUNTED and AMOUNT.fullmatch(after)
            out.append(f"{word} {after}" if counted else word)
    return out


@dataclass(frozen=True)
class Difference:
    """What differs once phrasing is taken away, as an allowlist entry pins it."""

    # Oracle's words that the rendered text lacks, and the rendered text's own, sorted.
    missing: list[str]
    extra: list[str]
    # The two orders of the instructions, "draw, discard -> discard, draw", when they differ.
    order: str = ""

    @property
    def same(self) -> bool:
        return not (self.missing or self.extra or self.order)

    def pins(self) -> dict[str, object]:
        """The keys an entry of data/card-text-allowlist.json holds to allow this difference."""
        found: dict[str, object] = {"missing": self.missing, "extra": self.extra}
        return {**found, "order": self.order} if self.order else found


def tally(words: Iterable[str]) -> Counter[str]:
    """How often each amount is said, and 1 for any other word."""
    found = Counter(words)
    return Counter({w: n if AMOUNT.fullmatch(w) else 1 for w, n in found.items()})


def difference(diff: render_diff.Diff) -> Difference:
    """Compares the words of the paragraphs that differ in `diff`."""
    oracle = [w for old, _ in diff.pairs for w in spoken(old)]
    rendered = [w for _, new in diff.pairs for w in spoken(new)]
    a, b = tally(oracle), tally(rendered)
    before, after = instructions(oracle), instructions(rendered)
    order = "" if before == after else f"{', '.join(before)} -> {', '.join(after)}"
    return Difference(sorted((a - b).elements()), sorted((b - a).elements()), order)
