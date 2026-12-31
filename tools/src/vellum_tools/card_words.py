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
EVERY_OPPONENT: str = card_phrases.EVERY_OPPONENT

# Phrases that Oracle and the renderer use for one another.
PHRASES: list[tuple[str, str | Callable[[re.Match[str]], str]]] = [
    # A delayed payment's deadline names its step or not: "before that draw step".
    (r"\bbefore that (?:draw|upkeep) step\b", "before that step"),
    # "Reveal the top three cards and put one of them into your hand ... Put all other cards
    # revealed this way into your graveyard" is a choice among the revealed cards, the move of
    # that card, and then a move of whatever is still revealed.
    (
        r"\bchoose the card you revealed ?\. put it into your hand\b",
        "put one of them into your hand",
    ),
    (
        r"(\bput one of them into your hand ?\. you gain life [^.]*\. )put the card you "
        r"revealed into (?:your graveyard\b|their owners' graveyards)",
        r"\1put all other cards revealed this way into your graveyard",
    ),
    # The high bidder of a bidding is the player it chose, and the high bid is "that much".
    (
        r"\bhigh bidder loses life equal to the high bid\b",
        "chosen player loses that much life",
    ),
    # A redirection or prevention of the damage of a kind of permanent: "by artifacts" and
    # "by Deserts" are its sources.
    (r"\bby (artifact|desert) sources\b", r"by \1s"),
    # To blight 1 is to put a -1/-1 counter on a creature you control (CR 701.68a).
    (r"\bblight 1\b", "put a -1/-1 counter on a creature you control"),
    # The opponent a spell targets and has choose is "they" in "a creature they control".
    (
        r"\b(target opponent chooses a creature) that player controls\b",
        r"\1 they control",
    ),
    # A ban on playing lands for "this turn" ends at cleanup, as "until end of turn" does.
    (r"\b(can't play lands) this turn\b", r"\1 until end of turn"),
    # "If you do" after "you may reveal cards until you reveal a creature card" means "if you
    # chose to reveal", which the rest of the instruction already depends on.
    (
        r"(\byou may reveal cards from the top of your library until you reveal an? [\w ]+? "
        r"card ?\. )if you do ?, ",
        r"\1",
    ),
    (
        r"\bshuffle all other cards revealed this way into your library\b",
        "the rest back into your library",
    ),
    # Once one revealed card is taken, "all other cards revealed this way" are the rest.
    (r"\bexile all other cards revealed this way\b", "the rest into exile"),
    (
        r"\bif you reveal a card named ([^.,]+?) this way ?,",
        r"if it's a card named \1 ,",
    ),
    # A card found in your own library is yours, so your hand is its owner's.
    (
        r"(\bsearch your library for .*?\botherwise ?, )put that card into your hand\b",
        r"\1return it to its owner's hand",
    ),
    (
        r"\bplay lands and cast spells from among cards exiled this way\b",
        "play those cards",
    ),
    # The player who was just chosen is "that player", and chooses the color of the mana
    # they add.
    (
        r"(\bchoose a player ?\. )that player adds (\w+) mana of any one color they choose\b",
        r"\1the chosen player adds \2 mana of any one color",
    ),
    # "Lesser power" in this creature's own attack trigger is less than its power.
    (
        r"(\bwhenever ~ attacks ?,[^.]*?) with lesser power\b",
        r"\1 with power less than ~'s power",
    ),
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
    # One creature destroyed by the instruction before is "it".
    (
        r"\ba creature destroyed this way can't be regenerated\b",
        "it can't be regenerated",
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
    # The number of targets "where X is the number of counters on" the source is set as the
    # ability is activated (CR 601.2c, 602.2b), which the renderer says after the count.
    (
        r"(\bnumber of [\w+/-]+ counters on )(?:it|~) as you activate this ability\b",
        r"\1~",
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
        r"\bthe greatest the number of (?:your poison counters|poison counters you have)"
        r" among each opponent is at least 1\b",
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
    # "That many" after a roll is the result of the roll (Ancient Silver Dragon).
    (r"\bdraw cards equal to the result\b", "draw that many cards"),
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
    # Cards print both contractions of "if it is not a [kind]".
    (r"\bif it's not (a|an)\b", r"if it isn't \1"),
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
    # What you controlled when it left is what left under your control (CR 603.10a). Only a
    # permanent that left this turn is matched, so that one that died or entered still differs.
    (
        r"\ba permanent you controlled left the battlefield this turn\b",
        "a permanent left the battlefield under your control this turn",
    ),
    # "If you do" after exiling up to one target card asks whether a card was exiled. Only the
    # sentence right after that exile is matched, so that a changed condition still differs.
    (
        r"(\bexile up to one target [^.]*\bcard\b[^.]*\. )if you exiled a card this way\b",
        r"\1if you do",
    ),
    # One player attacks, so "a player attacks with three or more creatures" (Aurelia) and
    # "three or more creatures attack" (Argent Dais) say the same.
    (
        r"\bwhenever a player attacks with (\w+ or more [\w ]*?creatures)\b",
        r"whenever \1 attack",
    ),
    # Oracle counts six or more mana of one color where the renderer writes each symbol.
    (
        r"\badd (six|seven|eight|nine|ten) (\{[wubrgc]\})",
        lambda said: "add " + said[2] * int(NUMBERS[said[1]]),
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
    (r"(~ can't (?:be blocked|attack)) if\b", r"\1 as long as"),
    # A void spell's "[X]. Void — [Y] instead if [void]." renders as "If [void], [Y].
    # Otherwise, [X].". A spell's paragraphs are one, so the ability word is mid-text. Both
    # rewrites are tied to void, so no other "otherwise" is read away.
    (r"\. ?void ?— ?", ". "),
    # Likewise "Will of the Planeswalkers" on the second paragraph of a spell.
    (r"\. ?will of the planeswalkers ?— ?", ". "),
    # A vote between two words goes to the second exactly when the first does not get more votes.
    (r"\bif \w+ gets more votes or the vote is tied,", "otherwise,"),
    # No format has a planar deck, so planeswalking does nothing whether or not it is offered.
    (r"(\bplaneswalk gets more votes, )you may planeswalk\b", r"\1planeswalk"),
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
    # A player just chosen at random is "that player" on the card and "the chosen player"
    # in the rendered text.
    (
        r"(\bchoose (?:a player|an opponent) at random ?\. )the chosen player\b",
        r"\1that player",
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
    # "All nonland permanents you control are white" is true exactly when you control no
    # nonland permanent that isn't white, with none at all too.
    (
        r"\ball nonland permanents you control are (white|blue|black|red|green)\b",
        r"you control no nonland, non\1 permanents",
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
    # "Each of X targets" is any target, which the renderer lists by the permanent types it takes
    # beside players (CR 115.4). Only the counted form is matched.
    (
        r"(\beach of [\w ]*?)\btarget battles ?, creatures ?, and/or planeswalkers\b",
        r"\1targets",
    ),
    # Cards that are exiled and then each get a counter are exiled with one.
    (
        r"(\bexile the top card of each player's library )and put (an? [\w+/-]+ counter)"
        r" on each of them\b",
        r"\1with \2 on it",
    ),
    # A copy's exceptions say what the object is and what it has, with "it" once or twice.
    (r"(\bin addition to its other types and )it has\b", r"\1has"),
    # Attractions are opened one at a time (CR 701.51b), so two opens in a row open two. The
    # second open ends its sentence, and two sentences join only from the start of the first:
    # otherwise a condition, "may" or "for each" would cover only one of them.
    (
        r"(?<!\bmay )\bopen an attraction(?:,? then |,? and )open an attraction\b(?= ?(?:\.|$))",
        "open two attractions",
    ),
    (
        r"(^|[.—] ?)open an attraction ?\. open an attraction\b(?= ?(?:\.|$))",
        r"\1open two attractions",
    ),
    # A word is counted once however often it is said, so an optional sticker, and one that
    # goes on your own permanent, get a word each. Another "may" or "own" can't hide their loss.
    (r"\bmay (?=put an? (?:[\w-]+ )?sticker\b)", "may maysticker "),
    (r"(\bsticker on [^.]*? you own)\b", r"\1 ownsticker"),
    # A choice made on resolution and used by the destruction after it: "Choose a color. Destroy
    # all enchantments of the chosen color" is "of the color of your choice".
    (
        r"\bchoose a (color|creature type) ?\. (destroy all [^.]*?)\bof (?:the chosen|that) (?:\1|type)\b",
        r"\2of the \1 of your choice",
    ),
    # The opponent is chosen as the instruction is carried out either way.
    (
        r"\bchoose one of your opponents ?\. that player gains control\b",
        "an opponent gains control",
    ),
    # "1 life for each counter" is life equal to the number of those counters.
    (
        r"\bgain 1 life for each ([\w+/-]+) counter on ~",
        r"gain life equal to the number of \1 counters on ~",
    ),
    # A creature "that has been dealt damage this turn" is one that was.
    (r"\bthat has been dealt damage this turn\b", "that was dealt damage this turn"),
    # A power of "1 or more" is one of 1 or greater.
    (r"(\bpower is (?:\d+|x)) or more\b", r"\1 or greater"),
    # A type a permanent is "no longer" is one it isn't.
    (r"\bare no longer (?=snow\b|legendary\b|basic\b)", "aren't "),
    # The permanents an instruction just tapped are the ones it named.
    (
        r"\b(tap all untapped (\w+) that player controls) and ~ deals +damage to the player ?,"
        r" where +is the number of \2 tapped this way\b",
        r"\1 . ~ deals damage equal to the number of the permanents tapped this way to that player",
    ),
    # Two things gained once for each card are each as many as there are cards.
    (
        r"\badd an amount of \{c\} equal to the number of (\w+) and (\w+) cards? in"
        r" (target opponent's) graveyard ?\. you gain 1 life for each \1 and \2 card in that"
        r" player's graveyard\b",
        r"for each \1 or \2 card in \3 graveyard , add {c} and you gain 1 life",
    ),
    # After "destroy all" of a land type, "those cards" are the lands destroyed this way, and
    # each one's controller is who pays and is dealt the damage.
    (
        r"(\bdestroy all (?:plains|islands|swamps|mountains|forests|lands) ?\. )for each of it"
        r" ?, (~ deals \d+ damage to )the card's controller unless the card's controller"
        r" pays\b",
        r"\1for each land destroyed this way , \2that land's controller unless they pay",
    ),
    # A player's hand holds only cards that player owns (CR 400.3), so their owners' libraries
    # are that player's library.
    (
        r"\bput all cards from target opponent's hand on top of their owners' libraries\b",
        "target opponent puts the cards from their hand on top of their library",
    ),
    (
        r"\b(search that player's library for that many cards) and put them into that player's"
        r" hand ?\. then that player shuffles\b",
        r"\1 . that player puts it into their hand , then shuffles",
    ),
]
PHRASES[:0] = card_phrases.SENTENCES
PHRASES += card_phrases.GENERAL_PHRASES + card_offers.PHRASES + card_phrases.PHRASES

# "2", "+1/+1", "-X/-X", "X" and "{2}".
AMOUNT: re.Pattern[str] = re.compile(
    r"\{[^}]*\}|x|[+-]?(?:\d+|x)(?:/[+-]?(?:\d+|x))?", re.IGNORECASE
)

# What a player is told to do, beside the keyword actions of the Comprehensive Rules (CR 701).
PLAIN_ACTIONS: tuple[str, ...] = (
    *("add", "deal", "draw", "look", "lose"),
    # Opening an Attraction and putting a sticker (CR 701.51, 123) are instructions too.
    *("open", "sticker"),
)
# Keyword actions that rules text mostly says in a condition or as a noun: "if you cast it",
# "a +1/+1 counter". Their place in a sentence is phrasing.
NOT_INSTRUCTIONS: frozenset[str] = frozenset(("cast", "counter"))
# The instructions whose number says how many.
COUNTED: frozenset[str] = frozenset("discard draw lose mill open scry surveil".split())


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
