"""Phrases that Oracle text and the renderer use for one another, such as who reveals a card,
who controls more permanents than whom and how many opponents a player has. `card_words.PHRASES`
holds them with its own, and applies these after them: its own have already made "that card" and
"it's" into "it", and "two or more opponents" into "at least two every-opponent"."""

from __future__ import annotations

import re

# The word that stands for all of a player's opponents, however a text names them.
EVERY_OPPONENT = "every-opponent"

# The last of the phrases of one wording for another, which `card_words.PHRASES` applies after
# its own and before the two lists of what Oracle text and the renderer each say.
GENERAL_PHRASES: list[tuple[str, str]] = [
    # The turn cannot change while a spell is being cast or a trigger of that turn resolves.
    (r"\bif it(?:'s| is) your turn\b", "during your turn"),
    # A permanent put into a graveyard from the battlefield dies (CR 700.4).
    (r"\b(?:is|are) put into a(?: player's)? graveyard from the battlefield\b", "dies"),
    # Only an object on the battlefield is a permanent (CR 110.1), so Oracle text may leave that
    # zone out (Aetherworks Marvel).
    (
        r"\b(permanent(?: you control| an opponent controls)?) is put into a graveyard\b"
        r"(?! from\b)",
        r"\1 dies",
    ),
    # A counted amount of one chosen color is said either way.
    (
        r"\bchoose a color\. add an amount of mana of that color equal to\b",
        # No x here: `spoken` has already dropped it from the side that says "where x is".
        "add mana of any one color, where",
    ),
    # "Them" after a mill is the cards milled this way.
    (r"\bfrom among the (?:cards milled this way|milled cards)\b", "from among them"),
    # A card chosen in a graveyard and then returned is that card returned from there. A card
    # goes to the battlefield from a graveyard under its owner's control unless said otherwise.
    (
        r"\bchoose (an? (?:[\w+/-]+ )*?card(?: [^.]*?)?) in (your|their) graveyard ?\. "
        r"return it(?: to the battlefield)? under (?:its|their) owner(?:'s|s'|s)? control\b",
        r"return \1 from \2 graveyard to the battlefield",
    ),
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
    # A player without teammates is a team of one (CR 102.3), so "your team" is "you" and
    # "one of your opponents" is "an opponent". These come before the rule that reads "your
    # opponents" as every one of them.
    (r"\byour team controls\b", "you control"),
    (r"\byour team gained life\b", "you gained life"),
    (r"\bone of your opponents\b", "an opponent"),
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
    # A vote between two options has one branch for the first winning, so the other's "or the
    # vote is tied" is every other case (CR 701.38). The renderer names every vote's ability
    # word "council's dilemma".
    (r"\bif [\w' -]+? gets more votes or the vote is tied ?,", "otherwise ,"),
    (r"\bwill of the council\b", "council's dilemma"),
]

# Whole sentences, read before every other phrase has reworded a part of them.
SENTENCES: list[tuple[str, str]] = [
    # A creature that was asked to block or be blocked "by a creature" has one other creature
    # to name, "that creature".
    (
        r"(\bblocks or becomes blocked by a creature ?, )the other creature\b",
        r"\1that creature",
    ),
    # "This effect doesn't affect combat damage dealt by red creatures": the paid spell
    # prevents what the other creatures would deal.
    (
        r"(\bprevent all combat damage that would be dealt this turn ?\. if [^.]*? was paid ?, )"
        r"prevent all combat damage that would be dealt by (?:all )?non(\w+) creatures this turn "
        r"instead\b",
        r"\1this effect doesn't affect combat damage that would be dealt by \2 creatures",
    ),
    # A count of the permanents destroyed, after one was, asks whether it was.
    (
        r"(\bdestroy ~(?: unless you pay(?: \{[^}]*\})+)? ?\. )if the number of permanents destroyed this way is at least 1\b",
        r"\1if ~ is destroyed this way",
    ),
    # "You destroy four lands you control, then target opponent destroys four" is each player
    # choosing theirs, which the renderer says with the destruction after each choice. A land
    # with indestructible cannot be chosen to be destroyed.
    (
        r"\bchoose (\w+) cards from among lands without indestructible you control ?\. destroy "
        r"them ?\. target opponent chooses (\w+) lands without indestructible they control ?\. "
        r"destroy them\b",
        r"you destroy \1 lands you control , then target opponent destroys \2 lands they control",
    ),
    # Every player discards before any player chooses, and then the chosen cards go back.
    (
        r"\beach player discards their hand ?\. each player chooses up to (\w+)\s+from among "
        r"their graveyard ?\. return them to their owners' hands\b",
        r"each player discards their hand , then returns up to \1 cards from their graveyard to "
        r"their hand",
    ),
    # Discarding one of the cards just drawn.
    (
        r"(\bdraw \w+ cards) ?\. choose a card from among them ?\. the owner of that card "
        r"discards it\b",
        r"\1 , then discard one of them",
    ),
    # A card chosen on resolution in the dead creature's owner's graveyard, and returned.
    (
        r"\bchoose a creature card in its owner's graveyard ?\. return it to the battlefield "
        r"under its owner's control\b",
        "return a creature card from its owner's graveyard to the battlefield under the control "
        "of that creature's owner",
    ),
    # Four of the top eight cards exiled at random, and the other four put back.
    (
        r"\bchoose four objects at random from among the top eight cards of your library ?\. "
        r"exile them ?\. look at the top four cards of your library ?, then put them back in any "
        r"order\b",
        "exile four of them at random , then put the rest on top of your library in any order",
    ),
    # Counters divided as targets were announced, and as many removed from each creature as
    # were put on it.
    (
        r"\bchoose one ?, two ?, or three target creatures ?\. for each of them ?, (distribute "
        r"three \+1/\+1 counters among one ?, two ?, or three target creatures) ?\. remove that "
        r"many \+1/\+1 counters from them at\b",
        r"\1 . for each +1/+1 counter you put on a creature this way , remove a +1/+1 counter "
        r"from that creature at",
    ),
    # Each player searches once, for as many cards as they lost lands, and then shuffles.
    (
        r"\bif the number of them each player controlled is at least 1 ?, each player may search "
        r"their library for a basic land card for each of those permanents they controlled ?, "
        r"put them onto the battlefield ?, then shuffle\b",
        "for each land destroyed this way , its controller may search their library for a basic "
        "land card and put it onto the battlefield . then each player who searched their "
        "library this way shuffles",
    ),
    # A permission that ends as your next upkeep begins, then a card still in exile moved.
    (
        r"\byou may play it until your next upkeep ?\. put that card into its owner's graveyard "
        r"at the beginning of your next upkeep\b",
        "until the beginning of your next upkeep , you may play that card . at the beginning of "
        "your next upkeep , if you haven't played it , put it into its owner's graveyard",
    ),
    # The cards of the chosen color in a hand just revealed are those revealed this way.
    (
        r"\bchoose a color ?\. that player reveals their hand ?\. ~ deals damage equal to the "
        r"number of cards of the chosen color in that player's hand to that player\b",
        "choose a color , then that player reveals their hand and ~ deals damage to the player "
        "equal to the number of cards of that color revealed this way",
    ),
    # A creature of yours that dies is one put into your graveyard from the battlefield.
    (
        r"\bwhenever a creature you own dies\b",
        "whenever a creature is put into your graveyard from the battlefield",
    ),
]

PHRASES: list[tuple[str, str]] = [
    # An imperative after another instruction still names the controller (Chronatog).
    (r"\b(until end of turn ?\. ?)you skip (your next turn)\b", r"\1skip \2"),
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
    # A card that was put into your graveyard, or returned from it, is a card you own, so its
    # owner's hand is yours (CR 400.3).
    (
        r"(\bwhen(?:ever)? ~ is put into your graveyard from the battlefield ?, [^.]*?"
        r"\breturn (?:it|~) to )its owner(?:'s)? hand\b",
        r"\1your hand",
    ),
    (
        r"(\breturn target creature card from your graveyard to the battlefield ?\. "
        r"(?:that creature|it) gains haste ?\. return (?:it|~) to )its owner(?:'s)? hand\b",
        r"\1your hand",
    ),
    # The cards counted are the ones that were drawn, which is what "that many" after the draw
    # says.
    (
        r"(\bdraw cards equal to [^.]*?, then discard )that many cards\b",
        r"\1a card for each card drawn this way",
    ),
    # Any number includes none, so "may" adds nothing before discarding any number of cards.
    (
        r"\beach player may discard any number of cards\b",
        "each player discards any number of cards",
    ),
    # An instruction with no subject is addressed to you (CR 109.5).
    (r"\byou gain control of all\b", "gain control of all"),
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
    # A search for cards with a stated quality may always find fewer (CR 701.23b), so "for a
    # number of basic land cards" is the renderer's "for up to a number of basic land cards".
    (r"\bfor up to (?=a number of basic land cards\b)", "for "),
    # After "choose a color", "that color" is the color just chosen.
    (r"\bthe chosen color\b", "that color"),
    (
        r"\bwith the greatest (power|toughness|mana value) among creatures on the battlefield\b",
        r"with the greatest \1",
    ),
    # "Its controller may have it deal damage ... to another target creature": "it" is the
    # enchanted creature, which the renderer names to say what the target can't be.
    (
        r"(\bhave (?:it|that creature) deal damage [^.]*? to )target creature other than "
        r"enchanted creature\b",
        r"\1another target creature",
    ),
    # A +1/+1 counter doesn't expire, so "until end of turn" after a "whenever you cast" ability
    # that puts one can only say how long the ability lasts.
    (
        r"(\bwhenever you cast an? [\w ]+? spell) ?, (put an? [+-]1/[+-]1 counter on ~) "
        r"until end of turn\b",
        r"\1 this turn , \2",
    ),
    # After "becomes blocked by" a creature, "destroy the other creature" is that creature.
    (r"(\bblocked by [^.]*?, destroy )the other creature\b", r"\1it"),
    (r"\bpermanent other than a basic land\b", "permanent that is not a basic land"),
    # "The targeted creature leaves" the battlefield is that creature.
    (r"\bthe targeted creature leaves\b", "it leaves"),
    # "Unless any opponent pays" and "unless an opponent pays" are one payment: the first one
    # stops it.
    (r"\bunless any opponent pays\b", "unless an opponent pays"),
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
