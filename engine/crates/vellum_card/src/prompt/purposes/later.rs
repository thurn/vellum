//! The second part of the list of purposes, which `purposes.rs` begins.

/// Declares the purposes given to it and, after them, the ones listed here. A new entry goes at
/// the end, because a purpose's place in the list is hashed.
macro_rules! with_later_purposes {
    ($($earlier:tt)*) => {
        purposes! {
            $($earlier)*
            /// The chapter a Saga with read ahead starts on, chosen as it enters
            /// ([CR 702.155b](https://yawgatog.com/resources/magic-rules/#R702155b),
            /// [CR 715.3b](https://yawgatog.com/resources/magic-rules/#R7153b)). The prompt is
            /// about the Saga, and an answer is a number from 1 to its final chapter number.
            ReadAhead = "read-ahead" => Mode,
            /// Whether to put a counter on a permanent or remove one from it
            /// ([`crate::CounterChoice::PutOrRemoveCounter`]), chosen as the ability resolves (see
            /// CR 608.2d): yes puts it and no removes it. The question is about the permanent, and
            /// [`Prompt::most`] is the place of the counter's kind in [`crate::CounterKind::ALL`].
            PutOrRemoveCounter = "put-or-remove-counter" => YesNo,
            /// A planeswalker type, chosen as a permanent enters ([CR 205.3j]): "Planeswalkers have
            /// their own unique set of subtypes; these subtypes are called planeswalker types."
            /// Asked as [`Purpose::CreatureType`] is.
            ///
            /// [CR 205.3j]: https://yawgatog.com/resources/magic-rules/#R2053j
            PlaneswalkerType = "planeswalker-type" => Catalog,
            /// How many times to pay an optional repeated mana cost as an effect resolves
            /// ([`crate::Effect::MayPayUpTo`],
            /// [CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)). [`Prompt::cost`]
            /// is one payment's mana cost and [`Prompt::count`] is the cap `most`. An answer is a
            /// number from 0 to the most the player can afford (at most `most`).
            PayUpTo = "pay-up-to" => Number,
            /// Cards from a reveal, up to one of each card type among the noncreature spells the
            /// player cast this turn ([`crate::Taken::OneOfEachCastNoncreatureType`]). A card
            /// counts only for those types: an artifact creature is an artifact here, never a
            /// creature.
            TakeByCastType = "take-by-cast-type" => Pick,
            /// Which kind of card an opponent is to guess about
            /// ([`crate::ChoiceEffect::ChooseLandOrNonlandOpponentGuesses`]), chosen as the ability
            /// resolves (see CR 608.2d): yes is land and no is nonland.
            ChooseLandOrNonland = "choose-land-or-nonland" => YesNo,
            /// An opponent's guess whether the top card of the asker's library is of the chosen
            /// kind ([`crate::ChoiceEffect::ChooseLandOrNonlandOpponentGuesses`]). [`Prompt::most`]
            /// is 1 when the kind is land and 0 when it is nonland.
            GuessTopCardKind = "guess-top-card-kind" => YesNo,
            /// An optional removal of counters from an ability's source, as the cost an effect
            /// offers (see CR 118.12), whether a may clause or an unless clause offers it. The
            /// prompt's count is how many, and its most is the kind of counter as an index into
            /// [`CounterKind::ALL`].
            RemoveCounters = "remove-counters" => YesNo,
            /// Colorless or a color, for "protection from colorless or from the color of your
            /// choice" ([`crate::Protection::ColorlessOrChosenColor`]). The five colors are offered
            /// as [`Purpose::Color`] offers them, and colorless after them.
            ColorOrColorless = "color-or-colorless" => Catalog,
            /// Which card to copy, of those an instruction names
            /// ([`crate::ChoiceEffect::ChooseUnchosenCardCopy`]), chosen as the ability resolves
            /// (see CR 608.2d). Each option is the number the game table gives the card's
            /// definition, in the card's order. It is no [`Purpose::CardName`], which numbers names
            /// by their place in the game table and so has no number for a name past the 254th.
            CardToCopy = "card-to-copy" => Mode,
            /// Which permanent one counter goes on, for an instruction that puts one of each kind
            /// on permanents its player chooses ([`crate::CounterChoice::PutEachKindAmong`]). The
            /// prompt's count is the kind of counter's place in [`crate::CounterKind::ALL`]
            /// ([`super::Prompt::put_counter_on`]), and the prompt is about what was already picked
            /// for the kinds before.
            PutCounterOn = "put-counter-on" => Pick,
            /// The tapped permanents an "Untap N tapped ... you control" cost untaps
            /// ([`crate::CostPart::untap_n`], CR 601.2h), as many as [`Prompt::most`] says are
            /// left. Halo Fountain asks it.
            UntapCost = "untap-cost" => Pick,
            /// Find cards that do not share a power with any previous pick.
            SearchDifferentPowers = "search-different-powers" => Pick,
            /// Which of two piles exiled face down (see CR 406.3): first ([`Part::First`]) which
            /// one the player turns face up, then ([`Part::Second`]) which one an opponent chooses,
            /// answered as [`Purpose::ChoosePile`] is: 0 is the pile the question is about, and 1
            /// the other cards of the prompt's count that are exiled with what is resolving.
            ExiledPiles = "exiled-piles" => Mode,
            /// Choose where to throw a card on the selected player's mat.
            Throw = "throw" => Throw,
            /// The cards opponents own in exile that a cost puts into their owners' graveyards
            /// ([`crate::CostPart::process`], see CR 601.2h), as many as [`Prompt::most`] says are
            /// left. A card that lies face down and that the player may not look at stands for the
            /// pile it is in (see CR 406.4).
            Process = "process" => Pick,
            /// Whether to reveal this turn's first draw for a permanent's linked ability.
            RevealFirstDraw = "reveal-first-draw" => YesNo,
            /// Riot's choice, asked before the permanent enters ([CR 702.136a]): "You may have this
            /// permanent enter with an additional +1/+1 counter on it. If you don't, it gains
            /// haste." Yes takes the counter and no takes haste. The question is about the entering
            /// permanent.
            ///
            /// [CR 702.136a]: https://yawgatog.com/resources/magic-rules/#R702136a
            Riot = "riot" => YesNo,
            /// Of several spells or abilities copied at the same time, the one whose copy goes on
            /// the stack next, under the copies made after it (see CR 405.3). Asked while two or
            /// more are left to copy.
            CopyOrder = "copy-order" => Pick,
            /// The order in which the copies of one spell go on the stack, where each copy has a
            /// target of its own (see CR 405.3). The candidates are the permanents that still need
            /// their copy. The first taken is the target of the copy that goes on the stack first
            /// and so resolves last.
            CopyTargetOrder = "copy-target-order" => Order,
            /// The creature its controller encodes a resolving spell card with cipher on, or none
            /// ([CR 702.99a]): "you may exile this card encoded on a creature you control". The
            /// question is about the spell.
            ///
            /// [CR 702.99a]: https://yawgatog.com/resources/magic-rules/#R70299a
            EncodeCreature = "encode-creature" => Pick,
            /// Whether, and how, to cast a copy of a card encoded on the creature that dealt combat
            /// damage (see CR 702.99a), as [`Purpose::CastOffer`] asks of any other card.
            CastEncodedCopy = "cast-encoded-copy" => Mode,
            /// A player's guess whether a privately chosen card's mana value is greater than
            /// [`Prompt::count`] ([`crate::ChoiceEffect::GuessChosenManaValue`], see CR 608.2d).
            /// Option 0 is greater than `count` and option 1 is `count` or less.
            GuessManaValue = "guess-mana-value" => Mode,
            /// Artifacts or a color, as an effect that gives "protection from artifacts or from the
            /// color of your choice" asks ([`crate::Protection::ArtifactOrChosenColor`]). The five
            /// colors are offered as [`Purpose::Color`] offers them, and artifacts after them.
            ArtifactOrColor = "artifact-or-color" => Catalog,
            /// Whether to prevent some of the damage a source would deal to a player, as the effect
            /// of a permanent lets its controller ("you may prevent X of that damage", see
            /// CR 615.1). The prompt's count is how much, and it names the player
            /// ([`Prompt::prevents_damage_to`]). The question is about the source, or about nothing
            /// once that has left.
            ///
            /// [`Prompt::prevents_damage_to`]: super::Prompt::prevents_damage_to
            MayPrevent = "may-prevent" => YesNo,
            /// Cards in the hand to reveal as a permanent enters, for an ability other than amplify
            /// ([`EntryAction::RevealFromHand`](crate::EntryAction::RevealFromHand)): "As this
            /// enters, you may reveal any number of other artifact cards from your hand." One pick
            /// at a time, each card picked leaving the list, the end offered first. A resolving
            /// [hand reveal](crate::ChoiceEffect::MayRevealAnyNumberFromHand) also names the filter
            /// so the player can select all the cards together before submitting.
            RevealAsEnters = "reveal-as-enters" => Pick,
            /// Keep exactly [`Prompt::count`] permanents before the rest are sacrificed. One pick
            /// at a time, with [`Prompt::most`] still to pick. A player with no more than that many
            /// isn't asked.
            KeepExactly = "keep-exactly" => Pick,
            /// Whether an attacking creature's combat damage is divided among the defending player
            /// and creatures they control ([`crate::Assigns::DividedAmongDefendingAndCreatures`]):
            /// yes goes on to ask for each creature's share, no assigns it as usual (see CR 510.1).
            /// Asked in each combat damage step in which the creature assigns damage. The prompt is
            /// about the creature.
            AssignDivided = "assign-divided" => YesNo,
            /// The creature type a text-changing effect replaces, as [`Purpose::ReplaceWord`] asks
            /// of a color word or a basic land type (see CR 612.1).
            ReplaceCreatureType = "replace-creature-type" => Catalog,
            /// The creature type that replaces the chosen one.
            NewCreatureType = "new-creature-type" => Catalog,
            /// Which of the coins a player flipped for one flip they keep, where the coins differ
            /// ([`crate::Rewrite::FlipTwoIgnoreOne`]). Yes keeps one that won the flip, or that
            /// came up heads where [`Prompt::most`] is 1 because no player wins or loses that flip
            /// (see CR 705.2). No keeps the other.
            KeepFlip = "keep-flip" => YesNo,
            /// How much extra mana to pay for counters on the permanent as it enters.
            PayMoreForCounters = "pay-more-for-counters" => Number,
            /// The Jace planeswalker token that gets the loyalty counters of empower Jace, asked of
            /// a player who controls several (see CR 701.71a).
            EmpowerJace = "empower-jace" => Pick,
            /// An opponent's guess whether a card with the named name is in the asker's hand
            /// ([`crate::ChoiceEffect::NameCardOpponentGuessesInHand`]). [`Prompt::most`] is the
            /// name's number.
            GuessCardInHand = "guess-card-in-hand" => YesNo,
            /// Whether to reveal your hand after that guess. [`Prompt::most`] is 1 when the guess
            /// was wrong, so revealing draws a card.
            MayRevealHand = "may-reveal-hand" => YesNo,
            /// Whether to flip another coin, having won [`Prompt::most`] flips
            /// ([`crate::ChoiceEffect::FlipUntilLossOrStop`]). [`Prompt::count`] is the most wins
            /// that earn anything.
            FlipAgain = "flip-again" => YesNo,
            /// A bid of life: any number from the count up is a bid, and a lower one passes.
            BidLife = "bid-life" => Number,
            /// Which option of a vote to vote for ([`crate::ChoiceEffect::Vote`],
            /// [CR 701.38a](https://yawgatog.com/resources/magic-rules/#R70138a)). An answer is the
            /// option's place among those the card lists, and every option is offered.
            Vote = "vote" => Mode,
            /// Alpha, beta or gamma ([`crate::Sector::ALL`]): the sector a creature is assigned to,
            /// which the prompt is about (see CR 704.5u), or about nothing the one an effect acts
            /// on.
            Sector = "sector" => Mode,
            /// A source of damage
            /// ([CR 609.7a](https://yawgatog.com/resources/magic-rules/#R6097a)): "a permanent; a
            /// spell on the stack (including a permanent spell)".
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
            /// Whether to vote an additional time, where another player chooses how each player
            /// votes ([`crate::Governed::ChooseVotes`]) and so is asked for the vote itself.
            MayVoteAgain = "may-vote-again" => YesNo,
            /// Creatures to sacrifice for an optional payment an effect offers as it resolves
            /// (CR 118.12), any number with total power [`Prompt::count`] or greater, or none. One
            /// pick at a time. The end is offered first of all, which declines, and once they have
            /// the power.
            SacrificeByPower = "sacrifice-by-power" => Pick,
            /// Whether to be dealt all the damage that an event would deal to a creature, as an
            /// effect lets a player ([`crate::Rewrite::MayBeDealtToYou`]). The prompt's count is
            /// how much, and the question is about the creature.
            MayTakeDamage = "may-take-damage" => YesNo,
            /// Which creatures go into the next pile that chance assigns to an attacking creature
            /// ([`crate::Governed::BlocksByRandomPiles`]), answered as [`Purpose::SeparateRevealed`]
            /// is. There is one question per pile. An empty pile ends the choices.
            BlockerPile = "blocker-pile" => Split,
            /// How many counters to remove from among the caster's permanents as an additional cost,
            /// each of which lowers the spell's cost
            /// ([`crate::CastingOption::RemoveCountersForReduction`]). [`Prompt::count`] is the most
            /// they can remove and [`Prompt::counter_kind`](super::Prompt::counter_kind) the kind.
            /// The options are the numbers that leave the spell payable, which need not start at 0.
            RemoveCountersForReduction = "remove-counters-for-reduction" => Number,
            /// Which other player may help to pay for the spell being cast, for assist (see CR
            /// 702.132a). An offered end chooses nobody. The question is about the spell.
            AssistHelper = "assist-helper" => Pick,
            /// How much of the spell's generic mana the player chosen for assist pays, from 0 (see
            /// CR 702.132a). The question is about the spell.
            AssistPay = "assist-pay" => Number,
            /// How many times to pay an additional cost that no keyword names and that may be paid
            /// any number of times ([`crate::CastingOption::Repeated`]). The prompt's cost is that
            /// cost, and `most` is the greatest number of times it can be paid.
            RepeatedCost = "repeated-cost" => Number,
            /// A card to put onto the battlefield attached to the permanent this pick is about
            /// ([`crate::ChoiceEffect::AttachToEach`]). Done skips this permanent.
            ChooseAttachment = "choose-attachment" => Pick,
            /// "Choose a land type.", basic or not ([CR 205.3i]).
            ///
            /// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
            LandType = "land-type" => Catalog,
            /// The sticker sheets a limited player plays a game with, up to three of those they
            /// opened (see CR 123.2). One pick at a time, the end offered first.
            ChooseSheets = "choose-sheets" => Pick,
            /// Which of the dice just rolled to pay to reroll ([`crate::Rewrite::PaidRerollOnce`], see
            /// CR 706.2b). One die at a time, by the number it shows, with the end offered first: it
            /// pays nothing while [`Prompt::count`](super::Prompt::count), the dice taken so far, is
            /// 0. The question is about the permanent that offers it, and
            /// [`Prompt::cost`](super::Prompt::cost) is what all the dice taken cost together.
            RerollDice = "reroll-dice" => Mode,
            /// The object to put a sticker on (see CR 123.3).
            StickerObject = "sticker-object" => Pick,
            /// Which sticker of the player's sheets goes on the object the question is about.
            /// Each option is one unused slot ([`Purpose::sticker_option`]), after the one that
            /// declines ([`Purpose::NO_STICKER`]).
            ChooseSticker = "choose-sticker" => Mode,
            /// Where a name sticker's word goes in the name of the object the question is about
            /// (see CR 123.6a). Each option is one full resulting name.
            NamePosition = "name-position" => Mode,
            /// Which of the cards an object becomes keeps its stickers, as their owner chooses
            /// when it leaves as more than one card.
            KeepStickers = "keep-stickers" => Pick,
            /// A letter of the alphabet, A to Z.
            ChooseLetter = "choose-letter" => Mode,
            /// Left or right, chosen as an ability resolves ([`crate::ChosenKind::Direction`]): Mystic
            /// Barrier's "choose left or right".
            Direction = "direction" => Catalog,
            /// The one roll that an effect has its controller ignore of the dice a player rolled at
            /// one time ([`crate::Rewrite::ExtraDieChooseIgnored`], see CR 706.6). Each die is an
            /// option of its own, two that show the same number included, and one must be taken.
            /// The prompt names who rolled ([`Prompt::die_roller`](super::Prompt::die_roller)).
            IgnoreDie = "ignore-die" => Mode,
            /// The permanent with which the player who rolled goes on to change a result
            /// ([`crate::Rewrite::AdjustDie`], [`crate::Rewrite::ExchangeDieWithBasePt`]), where
            /// several can be used, or the end (see CR 706.2b).
            DieModifier = "die-modifier" => Pick,
            /// The die whose result to pay to change, or the end, which pays nothing
            /// ([`crate::Rewrite::AdjustDie`], see CR 706.2a). The question is about the permanent
            /// that offers it, and the prompt says what it takes
            /// ([`Prompt::adjusts_die_for`](super::Prompt::adjusts_die_for)). An option is a result as it stands, raised by
            /// [`Prompt::most`](super::Prompt::most) so that a result below 0 is a number too.
            AdjustDie = "adjust-die" => Mode,
            /// Whether to increase the result, for option 1, or decrease it, for option 0, once
            /// the die is chosen ([`crate::Rewrite::AdjustDie`]). The payment follows the answer.
            /// [`Prompt::count`](super::Prompt::count) is the result as it stands, raised by
            /// [`Prompt::most`](super::Prompt::most) as in [`Purpose::AdjustDie`].
            DieDirection = "die-direction" => Mode,
            /// Whether to skip the step that would begin ([`crate::Replaced::BeginStep`]). The prompt's
            /// count is the life that skipping it gains, and the question is about the permanent that
            /// lets the player.
            SkipStep = "skip-step" => YesNo,
            /// Whether to use up an effect that lets mana of any type be spent on the mana cost of
            /// one spell ([`crate::Governed::SpendAnyTypeForOneSpell`]), for the spell being cast,
            /// which the question is about.
            SpendAnyType = "spend-any-type" => YesNo,
            /// Which results stored on a permanent to reroll, or the end, after any number
            /// ([`crate::ChoiceEffect::RerollStoredResults`], see CR 706.8b). One pick at a time, in the
            /// order of their places. The question is about the permanent, and an option is the place
            /// of a result among those stored on it, from 0, so two dice that show the same number
            /// are two options.
            RerollStoredDice = "reroll-stored-dice" => Mode,
            /// Whether to mill [`Prompt::count`](super::Prompt::count) cards so that an effect does
            /// not happen, as it resolves ([CR 118.12a]): "[Do something] unless [a player does
            /// something else]".
            ///
            /// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
            UnlessMills = "unless-mills" => YesNo,
            /// Untapped permanents to tap, any number of them, as "each player may tap any number
            /// of untapped white creatures they control".
            TapAnyNumber = "tap-any-number" => Pick,
            /// The creature an unblocked attacker assigns all of its combat damage to
            /// ([`crate::Assigns::ToOneDefendingCreature`]), or none, which assigns it as usual.
            /// Asked in each combat damage step in which the creature assigns damage. The prompt is
            /// about the attacker.
            AssignToDefender = "assign-to-defender" => Pick,
            /// The die whose result to exchange with the base power or toughness of the permanent the
            /// question is about, or the end, which exchanges nothing
            /// ([`crate::Rewrite::ExchangeDieWithBasePt`]). An option is a result, raised by
            /// [`Prompt::most`](super::Prompt::most) as in [`Purpose::AdjustDie`].
            ExchangeDie = "exchange-die" => Mode,
            /// Whether the chosen result is exchanged with the base power, for option 0, or the base
            /// toughness, for option 1, of the permanent the question is about. The prompt says both
            /// numbers ([`Prompt::exchanged_base_stats`](super::Prompt::exchanged_base_stats)).
            ExchangeBaseStat = "exchange-base-stat" => Mode,
            /// How much of some damage a shield or a redirection of a limited amount applies to, where
            /// more damage is dealt at one time than it can apply to (see CR 615.7). The prompt says
            /// how much that damage is and whose ([`Prompt::damage_share_of`](super::Prompt::damage_share_of)).
            /// The question is about its source, or about the permanent it would be dealt to.
            DamageShare = "damage-share" => Number,
            /// The permanent whose permission a card is played from a graveyard or cast from the top of
            /// a library under, where several that differ let its player play it (see CR 601.3), or the end, which uses what lets them play
            /// it without one of those permanents. The prompt is about the card.
            PlayPermission = "play-permission" => Pick,
            /// The permanent whose once-a-turn offer of another cost the spell being cast uses up
            /// ([`crate::Governed::CastFreeOnceEachTurn`]), where several have one unused. The
            /// question is about the spell.
            OfferToUse = "offer-to-use" => Pick,
        }
    };
}
