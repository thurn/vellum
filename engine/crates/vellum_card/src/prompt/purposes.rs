//! The list of purposes, one entry per question a prompt can be for.
//!
//! A new entry goes at the end. The derived `Hash` of a [`Purpose`](super::Purpose) is its place
//! in this list, and a game state with a question pending hashes it, so an entry added in the
//! middle changes the hashes that the champion benchmark pins.

use super::Shape;

purposes! {
    /// What to do with priority
    /// ([CR 117.1](https://yawgatog.com/resources/magic-rules/#R1171)): "The player with
    /// priority may cast spells, activate abilities, and take special actions." One pick: a
    /// card to play or use, or the pass.
    Priority = "priority" => Pick,
    /// The targets of a spell or ability
    /// ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)): "The player
    /// announces their choice of an appropriate object or player for each target the spell
    /// requires." A variable number of them is a [`Part::Count`] first.
    Target = "target" => Pick,
    /// An object a resolving spell or ability has its player choose, for nothing a purpose
    /// below names ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an
    /// effect of a spell or ability offers any choices ..., the player announces these while
    /// applying the effect."
    Choose = "choose" => Pick,
    /// Cards to discard
    /// ([CR 701.9b](https://yawgatog.com/resources/magic-rules/#R7019b)): "By default,
    /// effects that cause a player to discard a card allow the affected player to choose
    /// which card to discard." With a [`Part::Instead`], one card of the object set is
    /// discarded in place of them all. With a nonzero [`Prompt::count`], the player may
    /// discard up to that many cards.
    Discard = "discard" => Pick,
    /// Cards to discard in the cleanup step
    /// ([CR 514.1](https://yawgatog.com/resources/magic-rules/#R5141)): "if the active
    /// player's hand contains more cards than their maximum hand size (normally seven), they
    /// discard enough cards to reduce their hand size to that number."
    Cleanup = "cleanup" => Pick,
    /// Cards from the hand to put on the bottom of the library after a mulligan
    /// ([CR 103.5](https://yawgatog.com/resources/magic-rules/#R1035)): the player "puts a
    /// number of those cards equal to the number of times that player has taken a mulligan on
    /// the bottom of their library in any order."
    PutOnBottom = "put-on-bottom" => Pick,
    /// The legendary permanent to keep
    /// ([CR 704.5j](https://yawgatog.com/resources/magic-rules/#R7045j)): "If two or more
    /// legendary permanents with the same name are controlled by the same player, that player
    /// chooses one of them, and the rest are put into their owners' graveyards."
    LegendRule = "legend-rule" => Pick,
    /// A card among cards being looked at, the top of a library or a hand, to move to the
    /// first of [`Prompt::places`]. It opens with a [`Part::Whether`] when taking none is
    /// allowed.
    Look = "look" => Pick,
    /// The cards a search finds
    /// ([CR 701.23a](https://yawgatog.com/resources/magic-rules/#R70123a)): "To search for a
    /// card in a zone, look at all cards in that zone (even if it's a hidden zone) and find a
    /// card that matches the given description." Finding none is allowed
    /// ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)): "that player
    /// isn't required to find some or all of those cards".
    Search = "search" => Pick,
    /// Permanents to untap.
    Untap = "untap" => Pick,
    /// The card to manifest of the two looked at
    /// ([CR 701.62a](https://yawgatog.com/resources/magic-rules/#R70162a)): "Look at the top
    /// two cards of your library. Manifest one of them, then put the cards you looked at that
    /// were not manifested this way into your graveyard."
    ManifestDread = "manifest-dread" => Pick,
    /// Cards to exile to pay a cost, from a hand or a graveyard
    /// ([CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h)): "The player pays
    /// the total cost."
    ExileCost = "exile-cost" => Pick,
    /// The blockers an attacker assigns lethal damage to
    /// ([CR 510.1c](https://yawgatog.com/resources/magic-rules/#R5101c)): "If two or more
    /// creatures are blocking it, it assigns its combat damage to those creatures divided as
    /// its controller chooses among them."
    CombatDamage = "combat-damage" => Pick,
    /// The order a player's waiting triggered abilities go on the stack
    /// ([CR 603.3b](https://yawgatog.com/resources/magic-rules/#R6033b)): "each player, in
    /// APNAP order, puts each triggered ability they control ... on the stack in any order
    /// they choose." The first taken goes on the stack first and so resolves last
    /// ([CR 405.2](https://yawgatog.com/resources/magic-rules/#R4052)): "Each time an object
    /// is put on the stack, it's put on top of all objects already there".
    TriggerOrder = "trigger-order" => Order,
    /// A scry ([CR 701.22a](https://yawgatog.com/resources/magic-rules/#R70122a)): "look at
    /// the top N cards of your library, then put any number of them on the bottom of your
    /// library in any order and the rest on top of your library in any order."
    Scry = "scry" => Split,
    /// Cards being looked at dealt out between two places, as "put two of them into your hand
    /// and the rest on the bottom of your library in any order"
    /// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two
    /// or more cards in a specific position in a library at the same time, the owner of those
    /// cards may arrange them in any order."
    Arrange = "arrange" => Split,
    /// Cards from the hand put on top or on the bottom of the library in an order,
    /// the rest staying.
    PutBack = "put-back" => Split,
    /// Whether to do what a "may" allows, where no purpose below names it (CR 608.2d).
    May = "may" => YesNo,
    /// Whether to carry out a process again, as "you may repeat this process any number of
    /// times" ([`crate::Stop::PlayerChooses`]).
    Repeat = "repeat" => YesNo,
    /// Whether to search a library at all. Declining differs from finding nothing only by
    /// the shuffle ([CR 701.24a](https://yawgatog.com/resources/magic-rules/#R70124a)): "To
    /// shuffle a library ..., randomize the cards within it so that no player knows their
    /// order." The library is not looked at until the answer is yes, so this cannot open the
    /// search's own prompt.
    MaySearch = "may-search" => YesNo,
    /// Whether to move the card the question is about to the first of [`Prompt::places`], as
    /// "you may exile that card from your graveyard".
    Move = "move" => YesNo,
    /// Whether the top card of a library goes to its bottom, a fateseal of one
    /// ([CR 701.29a](https://yawgatog.com/resources/magic-rules/#R70129a)): "To 'fateseal N'
    /// means to look at the top N cards of an opponent's library, then put any number of them
    /// on the bottom of that library in any order and the rest on top of that library in any
    /// order."
    Fateseal = "fateseal" => YesNo,
    /// Whether a card goes on the top (yes) or the bottom of its owner's library.
    TopOrBottom = "top-or-bottom" => YesNo,
    /// Whether a mutating creature spell goes over (yes) or under the creature it targets
    /// ([CR 702.140c]): "As a mutating creature spell resolves, if its target is legal, it
    /// doesn't enter the battlefield. Rather, it merges with the target creature and becomes
    /// one object represented by more than one card or token (see rule 731, "Merging with
    /// Permanents"). The spell's controller chooses whether the spell is put on top of the
    /// creature or on the bottom."
    ///
    /// [CR 702.140c]: https://yawgatog.com/resources/magic-rules/#R702140c
    Mutate = "mutate" => YesNo,
    /// Whether to reveal a card with miracle as it is drawn, the first card its owner drew
    /// this turn ([CR 702.94a]): "You may reveal this card from your hand as you draw it if
    /// it's the first card you've drawn this turn." The question is about that card.
    ///
    /// [CR 702.94a]: https://yawgatog.com/resources/magic-rules/#R70294a
    Miracle = "miracle" => YesNo,
    /// Whether the card an explore revealed goes to the graveyard
    /// ([CR 701.44a](https://yawgatog.com/resources/magic-rules/#R70144a)): the controller
    /// "may put the revealed card into their graveyard."
    Explore = "explore" => YesNo,
    /// Whether to pay [`Prompt::cost`] so that an effect does not happen
    /// ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a)): "[Do something] unless
    /// [a player does something else]".
    UnlessPays = "unless-pays" => YesNo,
    /// Whether to pay [`Prompt::count`] life so that the permanent the question is about
    /// does not enter tapped.
    PayLife = "pay-life" => YesNo,
    /// Whether to pay [`Prompt::count`] life so that an effect does not happen, as it
    /// resolves ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a)): "[Do
    /// something] unless [a player does something else]". Cumulative upkeep paid in life asks
    /// it with the total for every age counter.
    UnlessPaysLife = "unless-pays-life" => YesNo,
    /// The value of X ([CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b)): "If
    /// the spell has a variable cost that will be paid as it's being cast (such as an {X} in
    /// its mana cost; see rule 107.3), the player announces the value of that variable."
    X = "x" => Number,
    /// Who takes the first turn
    /// ([CR 103.1](https://yawgatog.com/resources/magic-rules/#R1031)): "the players
    /// determine which one of them will choose who takes the first turn".
    PlayOrDraw = "play-or-draw" => Mode,
    /// Keep the hand or take a mulligan
    /// ([CR 103.5](https://yawgatog.com/resources/magic-rules/#R1035)): "First, the starting
    /// player declares whether they will take a mulligan."
    Mulligan = "mulligan" => Mode,
    /// Whether, and how, to cast a card a resolved spell or ability lets its player cast
    /// ([CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013)): "A player can begin to
    /// cast a spell only if a rule or effect allows that player to cast it".
    CastOffer = "cast-offer" => Mode,
    /// Which of a card's ways of being played or used to take, at a priority. No decision
    /// asks it: a session opens it over a [`Purpose::Priority`] when the card picked offers
    /// more than one.
    Act = "act" => Mode,
    /// A color ([CR 105.4](https://yawgatog.com/resources/magic-rules/#R1054)): "If a player
    /// is asked to choose a color, they must choose one of the five colors." Asked as
    /// "protection from the color of your choice" begins.
    Color = "color" => Catalog,
    /// A creature type ([CR 205.3m](https://yawgatog.com/resources/magic-rules/#R2053m)):
    /// "Creatures and kindreds share their lists of subtypes; these subtypes are called
    /// creature types." No card asks it yet.
    CreatureType = "creature-type" => Catalog,
    /// A card name ([CR 201.4](https://yawgatog.com/resources/magic-rules/#R2014)): "If an
    /// effect instructs a player to choose a card name, the player must choose the name of a
    /// card in the Oracle card reference." No card asks it yet.
    CardName = "card-name" => Catalog,
    /// A card name among those of cards of a kind, as Cabal Therapy's "Choose a nonland card
    /// name" (see CR 201.4). Its own purpose so that the rollout policy can name a card the
    /// player has seen in an opponent's hand.
    CardNameOfKind = "card-name-of-kind" => Catalog,
    /// The word a text-changing effect replaces, a color word or a basic land type
    /// ([CR 612.1](https://yawgatog.com/resources/magic-rules/#R6121)): "Some continuous
    /// effects change an object’s text." Chosen as the effect begins (CR 608.2d).
    ReplaceWord = "replace-word" => Catalog,
    /// The word a text-changing effect replaces the chosen word with: another of its kind.
    NewWord = "new-word" => Catalog,
    /// Damage divided among targets (CR 601.2d).
    DivideDamage = "divide-damage" => Divide,
    /// Counters distributed among targets (CR 601.2d). No card asks it yet.
    DistributeCounters = "distribute-counters" => Divide,
    /// A mana cost paid by tapping sources or spending floating mana
    /// ([CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g)): "the player then has a
    /// chance to activate mana abilities".
    Mana = "mana" => Pay,
    /// A crew cost ([CR 702.122a](https://yawgatog.com/resources/magic-rules/#R702122a)):
    /// "Tap any number of other untapped creatures you control with total power N or greater".
    Crew = "crew" => Pay,
    /// A waterbend cost ([CR 701.67a](https://yawgatog.com/resources/magic-rules/#R70167a)):
    /// "For each generic mana in that cost, you may tap an untapped artifact or creature you
    /// control rather than pay that mana."
    Waterbend = "waterbend" => Pay,
    /// Convoke's creatures ([CR 702.51a](https://yawgatog.com/resources/magic-rules/#R70251a)):
    /// "you may tap an untapped creature of that color you control rather than pay that
    /// mana."
    Convoke = "convoke" => Pay,
    /// Improvise's artifacts
    /// ([CR 702.126a](https://yawgatog.com/resources/magic-rules/#R702126a)): "you may tap an
    /// untapped artifact you control rather than pay that mana."
    Improvise = "improvise" => Pay,
    /// Delve's cards ([CR 702.66a](https://yawgatog.com/resources/magic-rules/#R70266a)):
    /// "For each generic mana in this spell's total cost, you may exile a card from your
    /// graveyard rather than pay that mana."
    Delve = "delve" => Pick,
    /// The attackers and what each attacks
    /// ([CR 508.1a](https://yawgatog.com/resources/magic-rules/#R5081a)): "The active player
    /// chooses which creatures that they control, if any, will attack."
    /// ([CR 508.1b](https://yawgatog.com/resources/magic-rules/#R5081b)): the player
    /// "announces which player, planeswalker, or battle each of the chosen creatures is
    /// attacking." A creature put onto the battlefield attacking is an aim alone
    /// ([CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084)): "its controller
    /// chooses which defending player, planeswalker a defending player controls, or battle a
    /// defending player protects it's attacking".
    Attack = "attack" => Declare,
    /// The blockers and the attacker each blocks
    /// ([CR 509.1a](https://yawgatog.com/resources/magic-rules/#R5091a)): "The defending
    /// player chooses which creatures they control, if any, will block. ... For each of the
    /// chosen creatures, the defending player chooses one creature for it to block".
    Block = "block" => Declare,
    /// Of the permanents a player controls that entered the battlefield together, the one
    /// with the earliest timestamp of those left
    /// ([CR 613.7m](https://yawgatog.com/resources/magic-rules/#R6137m)): "Objects controlled
    /// by the active player ... have an earlier relative timestamp in the order of that
    /// player's choice". Asked only where the order could change the layer results.
    EnterOrder = "enter-order" => Pick,
    /// Of the cards of a merged or melded permanent put into its owner's graveyard or library
    /// together, the one to put lowest of those left
    /// ([CR 731.3a](https://yawgatog.com/resources/magic-rules/#R7313a)): "that player may
    /// arrange the new objects in any order." The last left goes on top.
    PileOrder = "pile-order" => Pick,
    /// The replacement effect to apply to an event, among several, or none of those that are
    /// optional ([CR 616.1]): "the affected object's controller (or its owner if it has no
    /// controller) or the affected player chooses one to apply". The candidates are the
    /// cards whose effects they are, as a dredge card for a draw
    /// ([CR 702.52a](https://yawgatog.com/resources/magic-rules/#R70252a)); declining is
    /// the event as it would happen otherwise.
    ///
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    Replace = "replace" => Pick,
    /// A card to bring into the game from its owner's sideboard, or pass.
    Wish = "wish" => Catalog,
    /// A card with a companion ability to reveal from outside the game as its owner's
    /// companion before the game begins, or none (see CR 103.2b).
    Companion = "companion" => Catalog,
    /// An optional payment of counters already on the player (CR 118.12).
    PayCounters = "pay-counters" => YesNo,
    /// One of the spell's modes ([CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b)).
    Modes = "modes" => Mode,
    /// Cards from a reveal, up to one of each card type.
    TakeByType = "take-by-type" => Pick,
    /// Cards looked at from a library, dealt between the graveyard and the library's top
    /// (see CR 701.25a).
    Surveil = "surveil" => Split,
    /// Permanents to return to their owners' hands to pay a cost (see CR 601.2h).
    ReturnToHandCost = "return-to-hand-cost" => Pick,
    /// The color or type of mana to add (see CR 106.1). If a resolving effect lets the player
    /// make a combination, count is the total and most is the number of choices still to make.
    ManaColor = "mana-color" => Catalog,
    /// Whether to take an optional draw of [`Prompt::count`] cards (see CR 608.2d).
    MayDraw = "may-draw" => YesNo,
    /// Permanents a resolving effect has their controller choose to sacrifice (see CR 701.21a).
    Sacrifice = "sacrifice" => Pick,
    /// A target of a spell or ability being changed (see CR 115.7), or a copy's target (see
    /// CR 707.10c). Where the target may be kept, the first option keeps it.
    Retarget = "retarget" => Pick,
    /// Other cards to exile to pay a cost (see CR 601.2h).
    ExileOtherCost = "exile-other-cost" => Pick,
    /// Whether to shuffle a library as an optional effect (see CR 608.2d).
    MayShuffle = "may-shuffle" => YesNo,
    /// The cards of a player's opening hand to take actions with before the first turn, in
    /// the order taken, or none
    /// ([CR 103.6](https://yawgatog.com/resources/magic-rules/#R1036)): "Once the mulligan
    /// process (see rule 103.5) is complete, the starting player may take any such actions in
    /// any order. Then each other player in turn order may do the same."
    OpeningHand = "opening-hand" => Pick,
    /// The room a player's venture marker moves to, where the room it is on has more than
    /// one arrow pointing away from it
    /// ([CR 701.49b](https://yawgatog.com/resources/magic-rules/#R70149b)): "If there are
    /// multiple arrows pointing away from the room the player's venture marker is in, they
    /// choose one of them to follow." Each option is a room, by its place among its
    /// dungeon's rooms.
    Room = "room" => Mode,
    /// How many of a cost's Phyrexian symbols to pay with 2 life each rather than with mana of
    /// their color ([CR 107.4f](https://yawgatog.com/resources/magic-rules/#R1074f)): "A
    /// Phyrexian mana symbol represents a cost that can be paid either with one mana of its
    /// color or by paying 2 life." The prompt's cost is the cost, and most is how many of its
    /// symbols are Phyrexian. An answer is a number from 0 up. Where a rule lets the player pay
    /// so for every symbol of a color ([`crate::Governed::LifeForMana`]), the count is that
    /// color's [`crate::ManaColor`] index plus one, and most is how many symbols have the color. The
    /// symbols that a replicate given by a rule repeats ([`crate::Governed::GrantReplicate`]) are
    /// asked about in the same way, with what the replicate payments cost as the cost.
    PhyrexianCost = "phyrexian-cost" => Number,
    /// An optional payment of mana that an effect offers as it resolves (CR 118.12), as
    /// "you may pay {1}{C}. If you do, ...". The prompt's cost is the mana.
    MayPay = "may-pay" => YesNo,
    /// How many of a player's own counters of one kind to pay, as "you may pay any amount of
    /// {E}" asks as it resolves ([CR 107.14]): "To pay {E}, a player removes one energy
    /// counter from themselves." Zero is a choice too ([CR 107.1c]): "that player may choose
    /// any positive number or zero." The prompt's count is the most the player can pay, the
    /// counters they have, and its most is the kind of counter as an index into
    /// [`CounterKind::ALL`]. An answer is a number from 0 to the count.
    ///
    /// [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
    /// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
    PayAnyCounters = "pay-any-counters" => Number,
    /// How many times to pay a spell's replicate cost as an additional cost as it is cast
    /// ([CR 702.56a](https://yawgatog.com/resources/magic-rules/#R70256a)): "As an additional
    /// cost to cast this spell, you may pay [cost] any number of times". The prompt's cost is
    /// the replicate cost, and `most` is the greatest number of times it can be paid.
    Replicate = "replicate" => Number,
    /// The dungeon a player enters on a generic venture.
    Dungeon = "dungeon" => Mode,
    /// The permanent to copy as an object enters the battlefield.
    EnterAsCopy = "enter-as-copy" => Pick,
    /// One permanent to keep before sacrificing the rest. [`Prompt::count`] contains
    /// the bit set of types eligible for this category, and [`Prompt::most`] is one.
    KeepByType = "keep-by-type" => Pick,
    /// The next permanent or player to proliferate onto, or the end of the choice
    /// ([CR 701.34a]): "To proliferate means to choose any number of permanents and/or players
    /// that have a counter, then give each one additional counter of each kind that permanent
    /// or player already has." Each pick leaves the list; the end is always offered.
    ///
    /// [CR 701.34a]: https://yawgatog.com/resources/magic-rules/#R70134a
    Proliferate = "proliferate" => Pick,
    /// Whether to put a commander into the command zone, as its owner may when it was put into
    /// a graveyard or exile ([CR 903.9a]) or instead of its going to a hand or library
    /// ([CR 903.9b]). The question is about the commander.
    ///
    /// [CR 903.9a]: https://yawgatog.com/resources/magic-rules/#R9039a
    /// [CR 903.9b]: https://yawgatog.com/resources/magic-rules/#R9039b
    CommandZone = "command-zone" => YesNo,
    /// How many times to pay a spell's multikicker cost as it is cast
    /// ([CR 702.33c](https://yawgatog.com/resources/magic-rules/#R70233c)): "You may pay an
    /// additional [cost] any number of times as you cast this spell." The prompt's cost is the
    /// multikicker cost, and `most` is the greatest number of times it can be paid. The
    /// options are the numbers offered, from 0, or from 1 where the spell can be paid for only
    /// once it is kicked.
    Multikicker = "multikicker" => Number,
    /// Which of learn's actions to take ([CR 701.48a]): "You may discard a card. If you do,
    /// draw a card. If you didn't discard a card, you may reveal a Lesson card you own from
    /// outside the game and put it into your hand." Each option is a number:
    /// [`Purpose::LEARN_LESSON`], offered only while the player owns a Lesson card outside the
    /// game; [`Purpose::LEARN_REDRAW`], offered only while they have a card in hand; and
    /// [`Purpose::LEARN_NOTHING`], always offered. A player who can take neither action is not
    /// asked.
    ///
    /// [CR 701.48a]: https://yawgatog.com/resources/magic-rules/#R70148a
    Learn = "learn" => Mode,
    /// Fabricate's choice ([CR 702.123a]): yes puts the +1/+1 counters on the creature, no
    /// creates the Servo tokens. The question is about the creature, and [`Prompt::most`]
    /// holds N.
    ///
    /// [CR 702.123a]: https://yawgatog.com/resources/magic-rules/#R702123a
    Fabricate = "fabricate" => YesNo,
    /// Endure's choice ([CR 701.63a]): yes puts the +1/+1 counters on the permanent, no creates
    /// the Spirit token. The controller of the permanent answers, the question is about the
    /// permanent, and [`Prompt::most`] holds N.
    ///
    /// [CR 701.63a]: https://yawgatog.com/resources/magic-rules/#R70163a
    Endure = "endure" => YesNo,
    /// The next card to splice onto the spell being cast, or the end of the choice, option 0
    /// ([CR 702.47a](https://yawgatog.com/resources/magic-rules/#R70247a)): "You may reveal
    /// this card from your hand as you cast a [quality] spell." Each card picked is revealed
    /// and leaves the list; the prompt's cost is the splice costs already added.
    Splice = "splice" => Pick,
    /// Whether to cast a card exiled by its madness for its madness cost
    /// ([CR 702.35a](https://yawgatog.com/resources/magic-rules/#R70235a)): "its owner may
    /// cast it by paying [cost] rather than paying its mana cost. If that player doesn't, they
    /// put this card into their graveyard." The question is about the card.
    Madness = "madness" => YesNo,
    /// Whether to have a creature fight another, as Kraul Harpooner's "you may have this
    /// creature fight that creature".
    Fight = "fight" => YesNo,
    /// A target of a spell or ability that must change to another legal target
    /// ([CR 115.7a](https://yawgatog.com/resources/magic-rules/#R1157a)): "each target can be
    /// changed only to another legal target." No option keeps it. Where an effect changes
    /// one of several targets to a given object, the same purpose asks which one changes, with
    /// a count of how many could.
    ChangeTarget = "change-target" => Pick,
    /// Which creature to pair with by soulbond (CR 702.95a), or none, option 0. A count of 1
    /// says the one offered is the creature that just entered.
    Pair = "pair" => Pick,
    /// The creature to blight (CR 701.68a): to put the counters on, all on that one.
    Blight = "blight" => Pick,
    /// The permanents a cost takes counters from, one counter for each pick and the same
    /// permanent as often as it has one ("Remove two +1/+1 counters from among artifacts you
    /// control", see CR 601.2h).
    RemoveCountersAmong = "remove-counters-among" => Pick,
    /// Which alternative of a cost's "[A] or [B]" to pay; an answer is its index.
    CostChoice = "cost-choice" => Mode,
    /// The creature that becomes the player's Ring-bearer as the Ring tempts them
    /// ([CR 701.54a](https://yawgatog.com/resources/magic-rules/#R70154a)): "Each time the Ring
    /// tempts you, choose a creature you control." Asked even of a player with one creature,
    /// as Arena asks it.
    RingBearer = "ring-bearer" => Pick,
    /// A saddle cost ([CR 702.171a](https://yawgatog.com/resources/magic-rules/#R702171a)):
    /// "Tap any number of other untapped creatures you control with total power N or
    /// greater". Asked as crew's is.
    Saddle = "saddle" => Pay,
    /// A station cost ([CR 702.184a](https://yawgatog.com/resources/magic-rules/#R702184a)):
    /// "Tap another untapped creature you control". One pick, the creature.
    Station = "station" => Pick,
    /// The Equipment to attach (see CR 701.3a), asked before what to attach it to where it
    /// may be declined: "Attach an Equipment." Gilgamesh, Master-at-Arms and Zack Fair.
    AttachWhich = "attach-which" => Pick,
    /// What to attach the Equipment already picked to, or the Aura that granted the ability, the
    /// one object the prompt is about: "Attach Dark Knight's Greatsword to a Samurai."
    AttachTo = "attach-to" => Pick,
    /// Whether to exert an attacker as it is declared ([CR 701.43d]), an optional cost to
    /// attack: yes keeps it from untapping during its controller's next untap step and
    /// triggers its linked "when you do" ability. The question is about the attacker.
    ///
    /// [CR 701.43d]: https://yawgatog.com/resources/magic-rules/#R70143d
    Exert = "exert" => YesNo,
    /// Whether a permanent enters with an additional counter of the kind [`Prompt::most`]
    /// indexes into [`CounterKind::ALL`](crate::CounterKind::ALL), as unleash asks before it
    /// enters (see CR 614.12a). The question is about the entering permanent. Riot asks
    /// [`Purpose::Riot`], since declining its counter gives haste.
    EntryCounter = "entry-counter" => YesNo,
    /// Whether to move a counter of the kind [`Prompt::most`] indexes from one permanent onto
    /// another, as graft's trigger asks ([CR 702.58a]): "you may move a +1/+1 counter from this
    /// permanent onto that creature." The question is about the permanent that would get it.
    ///
    /// [CR 702.58a]: https://yawgatog.com/resources/magic-rules/#R70258a
    Graft = "graft" => YesNo,
    /// A player a permanent chooses as it enters, or a resolution chooses, as Stuffy Doll's
    /// "As this creature enters, choose a player." and Nyxathid's "choose an opponent". One
    /// pick among the players offered (see CR 102.1): "A player is one of the people in the
    /// game."
    ChoosePlayer = "choose-player" => Pick,
    /// A basic land type
    /// ([CR 205.3i](https://yawgatog.com/resources/magic-rules/#R2053i)): "Of that list,
    /// Forest, Island, Mountain, Plains, and Swamp are the basic land types." Convincing
    /// Mirage's "As this Aura enters, choose a basic land type."
    BasicLandType = "basic-land-type" => Catalog,
    /// A card type ([CR 205.2a](https://yawgatog.com/resources/magic-rules/#R2052a)): "The
    /// card types are artifact, battle, conspiracy, creature, dungeon, enchantment, instant,
    /// kindred, land, phenomenon, plane, planeswalker, scheme, sorcery, and vanguard."
    /// Fertile Imagination's "Choose a card type."
    CardType = "card-type" => Catalog,
    /// Odd or even, chosen as a spell resolves: Mutinous Massacre's "Choose odd or even."
    Parity = "parity" => Catalog,
    /// Which kind of counter to remove next from the object the prompt is about, or from the
    /// player its count names ([`crate::Prompt::counters_of_player`]), where an
    /// effect or a cost removes counters of any kind and it has more than one kind, or the
    /// removal is "up to" a number (see CR 608.2d and see CR 601.2h): Heartless Act's "Remove
    /// up to three counters from target creature" and Loch Mare's "Remove two counters from
    /// this creature". Each option is a kind's index into
    /// [`CounterKind::ALL`](crate::CounterKind::ALL) as a number option, in that order, and
    /// an "up to" removal offers Done last.
    RemoveCounterKind = "remove-counter-kind" => Mode,
    /// Which kind of counter to put, of those an instruction offers, as "put a flying,
    /// lifelink, or +1/+1 counter on it" (CR 608.2d). Each option is a kind's index into
    /// [`CounterKind::ALL`](crate::CounterKind::ALL) as a number option, in the card's order.
    AddCounterKind = "add-counter-kind" => Mode,
    /// Which token to create, of those an instruction offers, as "create your choice of a Blood
    /// token, a Clue token, or a Food token" (CR 608.2d). Each option is the number the game
    /// table gives the token's definition, in the card's order. Where a replacement of token
    /// creation offers tokens instead ([`crate::Rewrite::MayCreateInstead`]), the first option is
    /// 0, which keeps the tokens the effect would create, and [`Prompt::most`] is the game index
    /// of the card they are.
    CreateTokenKind = "create-token-kind" => Mode,
    /// How many times to pay a creature spell's squad cost as it is cast
    /// ([CR 702.157a](https://yawgatog.com/resources/magic-rules/#R702157a)): "As an additional
    /// cost to cast this spell, you may pay [cost] any number of times". The prompt's cost is
    /// the squad cost, and `most` is the greatest number of times it can be paid. Zero is
    /// option 0.
    Squad = "squad" => Number,
    /// The creature a harmonize cost taps ([CR 702.180b]): "You choose which creature to tap
    /// as you choose to pay a spell’s harmonize cost (see rule 601.2b), and then tap that
    /// creature as you pay the total cost." One pick of up to one untapped creature, by
    /// greatest power first, or none, which ends the pick. Channeled Dragonfire and Mammoth
    /// Bellow ask it.
    ///
    /// [CR 702.180b]: https://yawgatog.com/resources/magic-rules/#R702180b
    TapCost = "tap-cost" => Pick,
    /// The permanents a "Tap X untapped ... you control" cost taps, X already announced
    /// (see [CR 107.3a](https://yawgatog.com/resources/magic-rules/#R1073a)): exactly
    /// [`Prompt::count`] of them, with no way to decline. Secluded Starforge asks it.
    TapX = "tap-x" => Pick,
    /// The keyword an effect gives, of those it offers, chosen as it resolves (CR 608.2d). Each
    /// option is the bit of one keyword in `Keywords`.
    ChooseKeyword = "choose-keyword" => Mode,
    /// Permanents to sacrifice for an optional payment an effect offers as it resolves
    /// (CR 118.12), all of them or none.
    MaySacrifice = "may-sacrifice" => Pick,
    /// Whether a blocked creature assigns its combat damage as though it weren't blocked
    /// ([`crate::Assigns::AsThoughUnblocked`]): yes assigns all of it to the player,
    /// planeswalker or battle it attacks (see CR 510.1b), no divides it among its blockers as
    /// usual (see CR 510.1c). Asked of its controller in each combat damage step in which it
    /// assigns damage; Rhox and Thorn Elemental say it. The prompt is about the creature.
    AssignAsUnblocked = "assign-as-unblocked" => YesNo,
    /// Which of their tapped permanents the active player keeps tapped in their untap step,
    /// any number of those whose own ability says "You may choose not to untap this artifact
    /// during your untap step." ([CR 502.3]): "the active player determines which permanents
    /// they control will untap." One pick for each permanent kept, then the end; the end
    /// untaps the rest.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    KeepTapped = "keep-tapped" => Pick,
    /// Cards in the hand to reveal for a permanent's amplify as it enters ([CR 702.38a]): "As
    /// this object enters, reveal any number of cards from your hand that share a creature type
    /// with it." One pick at a time, each card picked leaving the list, the end offered first.
    /// The candidates identify the hand to show, and [`Prompt::count`] is N, the counters
    /// each card adds.
    ///
    /// [CR 702.38a]: https://yawgatog.com/resources/magic-rules/#R70238a
    Amplify = "amplify" => Pick,
    /// Whether to pay tribute, asked of the opponent chosen as a creature with tribute enters
    /// ([CR 702.104a]): "That player may put an additional N +1/+1 counters on it as it
    /// enters." Yes puts them on it. The question is about the entering creature, and
    /// [`Prompt::count`] is N.
    ///
    /// [CR 702.104a]: https://yawgatog.com/resources/magic-rules/#R702104a
    Tribute = "tribute" => YesNo,
    /// Which eligible untapped nonattacking creature to tap for an attacker's enlist cost, or
    /// none ([CR 702.154a]): "As this creature attacks, you may tap up to one untapped creature
    /// you control that you didn't choose to attack with and that either has haste or has been
    /// under your control continuously since this turn began." The question is about the
    /// attacker.
    ///
    /// [CR 702.154a]: https://yawgatog.com/resources/magic-rules/#R702154a
    Enlist = "enlist" => Pick,
    /// Keep any number of creatures with total power up to the prompt count.
    KeepByPower = "keep-by-power" => Pick,
    /// Keep up to [`Prompt::count`] permanents before the rest are sacrificed or phase out. One pick at a
    /// time, and the end is always offered.
    KeepUpTo = "keep-up-to" => Pick,
    /// Find up to one card from each of the filter's two alternatives.
    SearchPair = "search-pair" => Pick,
    /// Find cards that do not share a name with any previous pick.
    SearchDifferentNames = "search-different-names" => Pick,
    /// What an Aura enchants as it enters the battlefield other than by resolving as an Aura
    /// spell ([CR 303.4f]): "that player chooses what it will enchant as the Aura enters the
    /// battlefield." The question is about the Aura, and the candidates are the objects and
    /// players it may enchant.
    ///
    /// [CR 303.4f]: https://yawgatog.com/resources/magic-rules/#R3034f
    Enchant = "enchant" => Pick,
    /// Whether to exchange life totals with another player as an optional effect (see
    /// CR 701.12c). The prompt's count is the deciding player's life total, and its most the
    /// other player's, each 0 for a total below it.
    MayExchangeLife = "may-exchange-life" => YesNo,
    /// Which zones to search for "search your library and/or graveyard" (see CR 608.2d):
    /// [`Purpose::SEARCH_LIBRARY`], [`Purpose::SEARCH_GRAVEYARD`] or [`Purpose::SEARCH_BOTH`]. For
    /// "search your graveyard, hand and/or library", whose player sees the hand and the graveyard
    /// anyway, the one question is whether to search the library too:
    /// [`Purpose::SEARCH_HAND_GRAVEYARD`] or [`Purpose::SEARCH_ALL`].
    SearchZone = "search-zone" => Mode,
    /// One card of the revealed ones taken in turns: into your hand, or, with a place of
    /// [`Place::Bottom`](super::Place::Bottom), put by your opponent on the bottom of your
    /// library.
    DigAlternate = "dig-alternate" => Pick,
    /// What to attach the resolving ability's own permanent to, chosen as it resolves and not
    /// targeted: "transform this enchantment, then attach it to a creature you control"
    /// (Sidequest: Play Blitzball). For an Equipment attaching to one of several new
    /// creatures, the count is the number of legal hosts and the question names the Equipment.
    Attach = "attach" => Pick,
    /// Whether to have the asking card deal damage to a permanent as an optional effect (see
    /// CR 608.2d). The prompt's count is the damage, and the question is about the permanent.
    MayDamage = "may-damage" => YesNo,
    /// Which Equipment to attach, as "you may attach any number of Equipment you control to target
    /// creature you control" (see CR 701.3a).
    AttachEach = "attach-each" => Pick,
    /// Which permanents to remove a counter from, one from each, as "you may remove a lore counter
    /// from each of any number of Sagas you control". The prompt's count is the kind of counter's
    /// place in [`crate::CounterKind::ALL`] ([`super::Prompt::remove_counter_each`]), or no kind's
    /// where each loses all its counters ([`super::Prompt::remove_all_counters_each`]).
    RemoveCounterEach = "remove-counter-each" => Pick,
    /// How many counters of one kind, from none to a stated number, to put on a permanent, as
    /// "put up to three lore counters on it" (see CR 608.2d). The prompt's count is the most
    /// and its kind of counter is [`Prompt::counter_kind`](super::Prompt::counter_kind); the
    /// question is about the permanent.
    PutCounters = "put-counters" => Number,
    /// Whether to discard a card at random so that an effect does not happen
    /// ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a)): ward's "Discard a
    /// card at random." Alpharael, Stonechosen asks it.
    UnlessDiscardsAtRandom = "unless-discards-at-random" => YesNo,
    /// A permanent to sacrifice or a card to discard so that a player does not lose life
    /// ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a)): "[A player may do
    /// something else]. If [that player doesn't], [do something]." [`Prompt::most`] is the
    /// picks left and [`Prompt::count`] the life each pick not made costs, as a loss of life or
    /// as damage, or 0 where declining does something else.
    SacrificeOrDiscard = "sacrifice-or-discard" => Pick,
    /// Which of the cards looked at go into the face-down pile, as "separate them into a
    /// face-down pile and a face-up pile" (see CR 700.3a). One pick for each card, with an end:
    /// the cards not picked are the face-up pile. The prompt's count is the cards looked at.
    Separate = "separate" => Split,
    /// Which of two piles, as "an opponent chooses one of those piles": 0 is the face-down pile,
    /// whose cards the question is about, and 1 the face-up pile, the other cards of the
    /// prompt's count at the top of the library.
    ChoosePile = "choose-pile" => Mode,
    /// The object a cost beholds ([CR 701.4a]): "Reveal a [quality] card from your hand or choose
    /// a [quality] permanent you control on the battlefield." One pick among both, with no way to
    /// decline. A card picked is shown to every player. Osseous Exhale asks it.
    ///
    /// [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a
    Behold = "behold" => Pick,
    /// Which anchor word a permanent chooses as it enters ([CR 614.12c]): "“[Anchor word] —
    /// [ability]” means “As long as [anchor word] was chosen as this permanent entered the
    /// battlefield, this permanent has [ability].”" One option for each word of the entering
    /// face ([`crate::Face::anchors`]), by the game's number for it, about the permanent.
    /// Hollowmurk Siege's "choose Sultai or Abzan".
    ///
    /// [CR 614.12c]: https://yawgatog.com/resources/magic-rules/#R61412c
    Anchor = "anchor" => Mode,
    /// Whether and how to forage as an effect resolves
    /// ([CR 701.61a](https://yawgatog.com/resources/magic-rules/#R70161a), CR 118.12). An answer
    /// is the index of a way of [`CostPart::FORAGE`](crate::CostPart::FORAGE) that can be paid,
    /// or done to not forage.
    Forage = "forage" => Mode,
    /// The first object that pays for forage
    /// ([CR 701.61a](https://yawgatog.com/resources/magic-rules/#R70161a)) as part of the cost
    /// of a mana ability: a card in the player's graveyard, of which two more follow, or a Food,
    /// which is sacrificed.
    ForageCost = "forage-cost" => Pick,
    /// One pick of a "for each color" ([`crate::Effect::ForEachColor`]), of an object of one
    /// color: "Choose a white Dragon." [`Prompt::count`] is the place of the color among
    /// white, blue, black, red and green, and the prompt is about what was already picked for
    /// the colors before.
    ChooseOfColor = "choose-of-color" => Pick,
    /// How much life to pay as an effect resolves
    /// ([CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)). The prompt's count is
    /// the most the player may pay, their life total. An answer is a number from 0 to it.
    PayAnyLife = "pay-any-life" => Number,
    /// Which way to pay "you may discard a card or sacrifice a land" or "you may discard a card
    /// or pay {2}" as an effect resolves (see CR 118.12): the place of one of the costs of its
    /// [`CostPart::OneOf`](crate::CostPart::OneOf), each offered only where it can be paid, or
    /// done to pay none.
    MayPayEither = "may-pay-either" => Mode,
    /// Which of the cards revealed go into the first of two face-up piles, as "reveal the top five
    /// cards of your library and separate them into two piles" (see CR 700.3a), answered as
    /// [`Purpose::Separate`] is, or which permanents do
    /// ([`crate::ChoiceEffect::SeparatePermanents`]). Three piles take two such questions, the
    /// second about what the first left out ([`crate::ChoiceEffect::SeparatePermanentsRandom`]).
    SeparateRevealed = "separate-revealed" => Split,
    /// Which of two face-up piles, answered as [`Purpose::ChoosePile`] is: 0 is the first pile,
    /// whose cards the question is about, and 1 the second, the other cards of the prompt's count
    /// at the top of the library, or the player's other permanents that were separated
    /// ([`crate::prompt::Prompt::pile_of_permanents`]).
    ChooseRevealedPile = "choose-revealed-pile" => Mode,
    /// The form a permanent becomes as it enters ([`crate::Rewrite::EntersAsForm`]): Corrupted
    /// Shapeshifter's "it becomes your choice of a 3/3 creature with flying, a 2/5 creature with
    /// vigilance, or a 0/12 creature with defender". The prompt is about the object whose face
    /// lists the forms, the permanent or the one it enters as a copy of, and each option is the
    /// index of one of that face's exceptions as a number option.
    Form = "form" => Mode,
    /// Cards in the hand to reveal for the cost of a mana ability that adds mana for each, as
    /// "Reveal any number of cards with {X} in their mana cost in your hand. Add {C}{C} for each
    /// card revealed this way." asks. One pick at a time, each card picked leaving the list, the
    /// end offered first. [`Prompt::count`] is how much mana each card adds.
    RevealForMana = "reveal-for-mana" => Pick,
    /// Which door an effect unlocks or locks ([`crate::Effect::Doors`]), chosen as it resolves
    /// (see CR 709.5f, CR 709.5g). One option for each door and what is done to it, about the
    /// Rooms they are doors of.
    Door = "door" => Mode,
    /// Which of the instructions of "[do this] or [do that]" to follow
    /// ([`crate::Effect::OneOf`]), chosen as it resolves (see CR 608.2d). An answer is the
    /// place of the instruction among those written, and only the possible ones are offered.
    /// "Face up or face down" ([`crate::ChoiceEffect::ReturnEitherFace`]) is asked the same way, and
    /// so is one of two words in secret ([`crate::ChoiceEffect::SecretBinary`]). For one of a few
    /// numbers in secret ([`crate::ChoiceEffect::SecretNumbers`]) an answer is the number itself.
    /// One of several words for each player ([`crate::ChoiceEffect::CollectOptions`]) is asked so
    /// too, and where one player answers for all of them [`Prompt::count`] is one more than the seat
    /// of the player the answer is for.
    OneOf = "one-of" => Mode,
    /// A number chosen in a range as an effect resolves ([CR 608.2d]) or as a permanent enters
    /// ([CR 614.12a]), such as "choose a number between 0 and 10".
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    ChooseNumber = "choose-number" => Number,
    /// The chapter a Saga with read ahead starts on, chosen as it enters
    /// ([CR 702.155b](https://yawgatog.com/resources/magic-rules/#R702155b),
    /// [CR 715.3b](https://yawgatog.com/resources/magic-rules/#R7153b)). The prompt is about the
    /// Saga, and an answer is a number from 1 to its final chapter number.
    ReadAhead = "read-ahead" => Mode,
    /// Whether to put a counter on a permanent or remove one from it
    /// ([`crate::CounterChoice::PutOrRemoveCounter`]), chosen as the ability resolves
    /// (see CR 608.2d): yes puts it and no removes it. The question is about the permanent, and
    /// [`Prompt::most`] is the place of the counter's kind in [`crate::CounterKind::ALL`].
    PutOrRemoveCounter = "put-or-remove-counter" => YesNo,
    /// A planeswalker type, chosen as a permanent enters ([CR 205.3j]): "Planeswalkers have their
    /// own unique set of subtypes; these subtypes are called planeswalker types." Asked as
    /// [`Purpose::CreatureType`] is.
    ///
    /// [CR 205.3j]: https://yawgatog.com/resources/magic-rules/#R2053j
    PlaneswalkerType = "planeswalker-type" => Catalog,
    /// How many times to pay an optional repeated mana cost as an effect resolves
    /// ([`crate::Effect::MayPayUpTo`], [CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)).
    /// [`Prompt::cost`] is one payment's mana cost and [`Prompt::count`] is the cap `most`. An
    /// answer is a number from 0 to the most the player can afford (at most `most`).
    PayUpTo = "pay-up-to" => Number,
    /// Cards from a reveal, up to one of each card type among the noncreature spells the player
    /// cast this turn ([`crate::Taken::OneOfEachCastNoncreatureType`]). A card counts only for
    /// those types: an artifact creature is an artifact here, never a creature.
    TakeByCastType = "take-by-cast-type" => Pick,
    /// Which kind of card an opponent is to guess about
    /// ([`crate::ChoiceEffect::ChooseLandOrNonlandOpponentGuesses`]), chosen as the ability
    /// resolves (see CR 608.2d): yes is land and no is nonland.
    ChooseLandOrNonland = "choose-land-or-nonland" => YesNo,
    /// An opponent's guess whether the top card of the asker's library is of the chosen kind
    /// ([`crate::ChoiceEffect::ChooseLandOrNonlandOpponentGuesses`]). [`Prompt::most`] is 1 when
    /// the kind is land and 0 when it is nonland.
    GuessTopCardKind = "guess-top-card-kind" => YesNo,
    /// An optional removal of counters from an ability's source, as the cost an effect offers
    /// (see CR 118.12), whether a may clause or an unless clause offers it. The prompt's count
    /// is how many, and its most is the kind of counter as an index into [`CounterKind::ALL`].
    RemoveCounters = "remove-counters" => YesNo,
    /// Colorless or a color, for "protection from colorless or from the color of your choice"
    /// ([`crate::Protection::ColorlessOrChosenColor`]). The five colors are offered as
    /// [`Purpose::Color`] offers them, and colorless after them.
    ColorOrColorless = "color-or-colorless" => Catalog,
    /// Which card to copy, of those an instruction names
    /// ([`crate::ChoiceEffect::ChooseUnchosenCardCopy`]), chosen as the ability resolves (see
    /// CR 608.2d). Each option is the number the game table gives the card's definition, in the
    /// card's order. It is no [`Purpose::CardName`], which numbers names by their place in the
    /// game table and so has no number for a name past the 254th.
    CardToCopy = "card-to-copy" => Mode,
    /// Which permanent one counter goes on, for an instruction that puts one of each kind on
    /// permanents its player chooses ([`crate::CounterChoice::PutEachKindAmong`]). The prompt's
    /// count is the kind of counter's place in [`crate::CounterKind::ALL`]
    /// ([`super::Prompt::put_counter_on`]), and the prompt is about what was already picked for the
    /// kinds before.
    PutCounterOn = "put-counter-on" => Pick,
    /// The tapped permanents an "Untap N tapped ... you control" cost untaps
    /// ([`crate::CostPart::untap_n`], CR 601.2h), as many as [`Prompt::most`] says are left. Halo
    /// Fountain asks it.
    UntapCost = "untap-cost" => Pick,
    /// Find cards that do not share a power with any previous pick.
    SearchDifferentPowers = "search-different-powers" => Pick,
    /// Which of two piles exiled face down (see CR 406.3): first ([`Part::First`]) which one the
    /// player turns face up, then ([`Part::Second`]) which one an opponent chooses, answered as
    /// [`Purpose::ChoosePile`] is: 0 is the pile the question is about, and 1 the other cards of
    /// the prompt's count that are exiled with what is resolving.
    ExiledPiles = "exiled-piles" => Mode,
    /// Choose where to throw a card on the selected player's mat.
    Throw = "throw" => Throw,
    /// The cards opponents own in exile that a cost puts into their owners' graveyards
    /// ([`crate::CostPart::process`], see CR 601.2h), as many as [`Prompt::most`] says are left. A card
    /// that lies face down and that the player may not look at stands for the pile it is in (see
    /// CR 406.4).
    Process = "process" => Pick,
    /// Whether to reveal this turn's first draw for a permanent's linked ability.
    RevealFirstDraw = "reveal-first-draw" => YesNo,
    /// Riot's choice, asked before the permanent enters ([CR 702.136a]): "You may have this
    /// permanent enter with an additional +1/+1 counter on it. If you don't, it gains haste."
    /// Yes takes the counter and no takes haste. The question is about the entering permanent.
    ///
    /// [CR 702.136a]: https://yawgatog.com/resources/magic-rules/#R702136a
    Riot = "riot" => YesNo,
    /// Of several spells or abilities copied at the same time, the one whose copy goes on the stack
    /// next, under the copies made after it (see CR 405.3). Asked while two or more are left to
    /// copy.
    CopyOrder = "copy-order" => Pick,
    /// The order in which the copies of one spell go on the stack, where each copy has a target of
    /// its own (see CR 405.3). The candidates are the permanents that still need their copy. The
    /// first taken is the target of the copy that goes on the stack first and so resolves last.
    CopyTargetOrder = "copy-target-order" => Order,
    /// The creature its controller encodes a resolving spell card with cipher on, or none
    /// ([CR 702.99a]): "you may exile this card encoded on a creature you control". The question is
    /// about the spell.
    ///
    /// [CR 702.99a]: https://yawgatog.com/resources/magic-rules/#R70299a
    EncodeCreature = "encode-creature" => Pick,
    /// Whether, and how, to cast a copy of a card encoded on the creature that dealt combat damage
    /// (see CR 702.99a), as [`Purpose::CastOffer`] asks of any other card.
    CastEncodedCopy = "cast-encoded-copy" => Mode,
    /// A player's guess whether a privately chosen card's mana value is greater than
    /// [`Prompt::count`] ([`crate::ChoiceEffect::GuessChosenManaValue`], see CR 608.2d). Option 0
    /// is greater than `count` and option 1 is `count` or less.
    GuessManaValue = "guess-mana-value" => Mode,
    /// Artifacts or a color, as an effect that gives "protection from artifacts or from the
    /// color of your choice" asks ([`crate::Protection::ArtifactOrChosenColor`]). The five
    /// colors are offered as [`Purpose::Color`] offers them, and artifacts after them.
    ArtifactOrColor = "artifact-or-color" => Catalog,
    /// Whether to prevent some of the damage a source would deal to a player, as the effect of a
    /// permanent lets its controller ("you may prevent X of that damage", see CR 615.1). The
    /// prompt's count is how much, and it names the player ([`Prompt::prevents_damage_to`]). The
    /// question is about the source, or about nothing once that has left.
    ///
    /// [`Prompt::prevents_damage_to`]: super::Prompt::prevents_damage_to
    MayPrevent = "may-prevent" => YesNo,
    /// Cards in the hand to reveal as a permanent enters, for an ability other than amplify
    /// ([`EntryAction::RevealFromHand`](crate::EntryAction::RevealFromHand)): "As this enters, you
    /// may reveal any number of other artifact cards from your hand." One pick at a time, each card
    /// picked leaving the list, the end offered first. A resolving
    /// [hand reveal](crate::ChoiceEffect::MayRevealAnyNumberFromHand) also names the filter
    /// so the player can select all the cards together before submitting.
    RevealAsEnters = "reveal-as-enters" => Pick,
    /// Keep exactly [`Prompt::count`] permanents before the rest are sacrificed. One pick at a
    /// time, with [`Prompt::most`] still to pick. A player with no more than that many isn't asked.
    KeepExactly = "keep-exactly" => Pick,
    /// Whether an attacking creature's combat damage is divided among the defending player and
    /// creatures they control ([`crate::Assigns::DividedAmongDefendingAndCreatures`]): yes goes on
    /// to ask for each creature's share, no assigns it as usual (see CR 510.1). Asked in each
    /// combat damage step in which the creature assigns damage. The prompt is about the creature.
    AssignDivided = "assign-divided" => YesNo,
    /// The creature type a text-changing effect replaces, as [`Purpose::ReplaceWord`] asks of a
    /// color word or a basic land type (see CR 612.1).
    ReplaceCreatureType = "replace-creature-type" => Catalog,
    /// The creature type that replaces the chosen one.
    NewCreatureType = "new-creature-type" => Catalog,
    /// Which of the coins a player flipped for one flip they keep, where the coins differ
    /// ([`crate::Rewrite::FlipTwoIgnoreOne`]). Yes keeps one that won the flip, or that came up heads
    /// where [`Prompt::most`] is 1 because no player wins or loses that flip (see CR 705.2). No
    /// keeps the other.
    KeepFlip = "keep-flip" => YesNo,
    /// How much extra mana to pay for counters on the permanent as it enters.
    PayMoreForCounters = "pay-more-for-counters" => Number,
    /// The Jace planeswalker token that gets the loyalty counters of empower Jace, asked of a
    /// player who controls several (see CR 701.71a).
    EmpowerJace = "empower-jace" => Pick,
    /// An opponent's guess whether a card with the named name is in the asker's hand
    /// ([`crate::ChoiceEffect::NameCardOpponentGuessesInHand`]). [`Prompt::most`] is the name's
    /// number.
    GuessCardInHand = "guess-card-in-hand" => YesNo,
    /// Whether to reveal your hand after that guess. [`Prompt::most`] is 1 when the guess was
    /// wrong, so revealing draws a card.
    MayRevealHand = "may-reveal-hand" => YesNo,
    /// Whether to flip another coin, having won [`Prompt::most`] flips
    /// ([`crate::ChoiceEffect::FlipUntilLossOrStop`]). [`Prompt::count`] is the most wins that
    /// earn anything.
    FlipAgain = "flip-again" => YesNo,
    /// A bid of life: any number from the count up is a bid, and a lower one passes.
    BidLife = "bid-life" => Number,
    /// Which option of a vote to vote for ([`crate::ChoiceEffect::Vote`],
    /// [CR 701.38a](https://yawgatog.com/resources/magic-rules/#R70138a)). An answer is the
    /// option's place among those the card lists, and every option is offered.
    Vote = "vote" => Mode,
    /// Alpha, beta or gamma ([`crate::Sector::ALL`]): the sector a creature is assigned to, which
    /// the prompt is about (see CR 704.5u), or about nothing the one an effect acts on.
    Sector = "sector" => Mode,
    /// A source of damage ([CR 609.7a](https://yawgatog.com/resources/magic-rules/#R6097a)):
    /// "a permanent; a spell on the stack (including a permanent spell)".
    DamageSource = "damage-source" => Pick,
    /// "Choose a nonbasic land type." ([CR 205.3e], [CR 205.3i]).
    ///
    /// [CR 205.3e]: https://yawgatog.com/resources/magic-rules/#R2053e
    /// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
    NonbasicLandType = "nonbasic-land-type" => Catalog,
    /// The next object to change a time counter on, or the end
    /// ([`crate::CounterChoice::TimeTravel`]). Each pick leaves the list, and
    /// [`Purpose::PutOrRemoveCounter`] follows for each once the picks end.
    TimeTravel = "time-travel" => Pick,
    /// Whether to vote an additional time, where another player chooses how each player votes
    /// ([`crate::Governed::ChooseVotes`]) and so is asked for the vote itself.
    MayVoteAgain = "may-vote-again" => YesNo,
}
