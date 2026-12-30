//! What [`Effect::Choice`](super::Effect::Choice) holds: the choices a player makes as an
//! instruction is reached that are neither one pick among objects
//! ([`Effect::Choose`](super::Effect::Choose)) nor a value every player learns.

use super::{Amount, Objects, Players};
use crate::characteristics::Subtype;
use crate::continuous::{ChosenKind, Duration, Modification};
use crate::definition::CardDef;
use crate::filter::Filter;
use crate::mana::ManaCost;
use crate::prompt::Prompt;
use crate::{Types, Zone, ZoneSet};

/// A choice made as an instruction is reached ([CR 608.2d]): "If an effect of a spell or ability
/// offers any choices other than choices already made as part of casting the spell, activating
/// the ability, or otherwise putting the spell or ability on the stack, the player announces
/// these while applying the effect."
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[derive(Clone, Copy, Debug)]
pub enum ChoiceEffect {
    /// "Secretly choose an opponent": privately bind a chosen opponent to this incarnation.
    RememberOpponentSecretly,
    /// "Then secretly choose Human, Merfolk, or Goblin": the ability's controller chooses one of
    /// `among`, and the source remembers the value and who chose it. No other player learns it
    /// until it is revealed as a cost ([`crate::CostAction::RevealChoice`]), and only the player
    /// who chose it can reveal it. A later secret choice of the same object replaces it. The two
    /// abilities are linked ([CR 607.2d]): "The second ability refers only to a choice made as a
    /// result of the first ability."
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    ChooseSecretly {
        kind: ChosenKind,
        among: &'static [Subtype],
    },
    /// "For each player, [do something to] up to one [permanent] that player controls": the
    /// ability's controller chooses, for each of `players` in turn order from the active player,
    /// up to one permanent that player controls and `among` accepts. These are no targets. The
    /// next instruction acts on every permanent chosen, at once, as
    /// [`Objects::Those`](super::Objects::Those).
    ChooseForEachPlayer {
        players: Players,
        among: Filter,
        prompt: Prompt,
    },
    /// "For each player, choose a creature that player controls": as
    /// [`ChoiceEffect::ChooseForEachPlayer`], but the controller must choose one of each player who
    /// controls one. The next instruction acts on them as [`Objects::Those`](super::Objects::Those),
    /// or on the others. The Eternal Wanderer.
    ChooseOneForEachPlayer {
        players: Players,
        among: Filter,
        prompt: Prompt,
    },
    /// "For each player, choose a [card `among` accepts] in that player's graveyard": as
    /// [`ChoiceEffect::ChooseOneForEachPlayer`], but of a card in each graveyard. Breach the
    /// Multiverse.
    ChooseCardInEachGraveyard {
        players: Players,
        among: Filter,
        prompt: Prompt,
    },
    /// "For each opponent, choose a [card `filter` accepts] that player owns exiled this way": the
    /// ability's controller chooses, for each of `owners` in turn order from the active player,
    /// one of the objects `from` that player owns and `filter` accepts, as the instruction is
    /// reached ([CR 608.2d]). A player who owns none is passed over. These are no targets. The
    /// next instruction acts on every card chosen as [`Objects::Those`](super::Objects::Those).
    /// Ensign Pavel Chekov.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ChooseOwnedFrom {
        from: Objects,
        owners: Players,
        filter: Filter,
    },
    /// "[Chooser] chooses one of `among`. You may pay `cost`. If you do, repeat this process
    /// except that they can't choose a card already chosen." The next instruction acts on the
    /// last card chosen, as [`Objects::Those`](super::Objects::Those). Shrouded Lore.
    ChooseUntilUnpaid {
        chooser: Players,
        among: Objects,
        cost: ManaCost,
    },
    /// "Create your choice of a [token], a [token], or a [token]": the ability's controller
    /// chooses one of `tokens` as the instruction is reached ([CR 608.2d]), and creates one.
    /// The card's text has no "choose one", so the ability is not modal ([CR 700.2]) and
    /// nothing is chosen as it is activated. Transmutation Font.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
    CreateOneOf { tokens: &'static [&'static CardDef] },
    /// "[Player] chooses [one] or [other]": [`super::Effect::OneOf`] with another player choosing
    /// which of `effects` is carried out, as the instruction is reached ([CR 608.2d]): "the player
    /// announces these while applying the effect. The player can’t choose an option that’s illegal
    /// or impossible". `player` is one player. The definition check allows an ability one such
    /// choice, with [`super::Effect::OneOf`]. Fatespinner.
    ///
    /// With `villainous` it is "[player] faces a villainous choice — [one], or [other]"
    /// ([CR 701.55a]), of two `effects`, and the player is offered even the one that can't be done
    /// ([CR 701.55b]): "While facing a villainous choice, a player may choose an option that is
    /// illegal or impossible." Damocles Base, Sword of Kang.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 701.55a]: https://yawgatog.com/resources/magic-rules/#R70155a
    /// [CR 701.55b]: https://yawgatog.com/resources/magic-rules/#R70155b
    OneOfBy {
        player: Players,
        effects: &'static [super::Effect],
        villainous: bool,
    },
    /// "[Objects] becomes your choice of a [one] or a [other]": the ability's controller
    /// chooses one of `options` as the instruction is reached ([CR 608.2d]), and it modifies
    /// `objects` for `duration`. The card's text has no "choose one", so the ability is not
    /// modal ([CR 700.2]) and nothing is chosen as it is cast. Each option holds all of the
    /// modifications, those they share too. Mercurial Transformation.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
    ModifyOneOf {
        objects: Objects,
        duration: Duration,
        options: &'static [&'static [Modification]],
    },
    /// "Return [cards] to the battlefield face up or face down", under their owners' control: the
    /// ability's controller chooses which way up as the instruction is reached ([CR 608.2d]), and
    /// the cards return that way at once, as [`super::Effect::ReturnToBattlefield`] or as
    /// [`super::KeywordEffect::ReturnFaceDown`]. With no card left to return nothing is asked. The
    /// outcome is the permanents returned. Deathmist Raptor.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ReturnEitherFace(Objects),
    /// "[Player] returns one of [cards] they own to the battlefield": `player` chooses one card of
    /// `among` that they own, as the instruction is reached ([CR 608.2d]), and it returns under
    /// their control. A card that can't be put there is not offered: an instant or sorcery card (see
    /// CR 400.4a), or an Aura with nothing it could enchant (see CR 303.4g). With no card to offer
    /// nothing happens. The outcome is the permanent. Dimensional Breach.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ReturnOneOf { player: Players, among: Objects },
    /// "Note a creature type that hasn't been noted for this Saga": the ability's controller
    /// chooses a creature type ([CR 205.3m]) that no instruction of this kind has noted for the
    /// ability's source, and the source remembers it for as long as it is the same object. Every
    /// player learns the type. The instructions after it may read it as "that type", as a delayed
    /// ability with [`crate::Trigger::of_the_chosen_type`] does. The check accepts it only in a
    /// triggered ability, which keeps the noted types when its source leaves first. Long List of
    /// the Ents.
    ///
    /// [CR 205.3m]: https://yawgatog.com/resources/magic-rules/#R2053m
    NoteUnnotedCreatureType,
    /// "Note one of its creature types that hasn't been noted for this artifact":
    /// [`ChoiceEffect::NoteUnnotedCreatureType`] among the creature types of the object, the spell
    /// that a cast trigger is about. Nothing is noted when each of its types was noted already, when
    /// it has none, or when the ability's source has left. Volo's Journal.
    NoteUnnotedTypeOf(Objects),
    /// A choice about counters ([`super::CounterChoice`]).
    Counters(super::CounterChoice),
    /// "Separate all [permanents `among` accepts] [`whose`] controls into two piles", and the
    /// choice of one: `separator` puts each into one of the piles, either of which may be empty
    /// (see CR 700.3a and CR 700.3d), and `chooser` chooses a pile. Either one is the player whose
    /// permanents they are where it is the same reference as `whose`. With several players, each
    /// player's permanents are separated in turn. The next instruction acts on the piles chosen, at
    /// once, as [`Objects::Those`](super::Objects::Those). Liliana of the Veil.
    SeparatePermanents {
        separator: Players,
        whose: Players,
        among: Filter,
        chooser: Players,
    },
    /// "Starting with you, each player separates all [permanents `among` accepts] they control
    /// into `piles` piles. Then each player chooses one of their piles at random and sacrifices
    /// those permanents": each player, in turn order from the ability's controller, puts each of
    /// their permanents into one of their piles, any of which may be empty (see CR 700.3a and CR
    /// 700.3d), and one who controls none is asked nothing. Then one pile of each player, every
    /// one as likely, is chosen, and all of those permanents are sacrificed at once. The outcome is
    /// the permanents that left the battlefield. Whims of the Fates.
    SeparatePermanentsRandom { piles: u8, among: Filter },
    /// "[Player] chooses creatures they control one at a time until each has been chosen", then
    /// something for each of them by its place in that order. The objects are read once, as the
    /// instruction is reached ([CR 608.2c], [CR 608.2d]); they are no targets. Once every one is
    /// chosen, `then` is carried out for each in turn, where it is
    /// [`Objects::Those`](super::Objects::Those) and [`Amount::ChosenBefore`] is how many were
    /// chosen before it. No player gets priority in between. The order is not kept: each
    /// resolution has its own. A single creature left is taken without asking. Starlight
    /// Spectacular.
    ///
    /// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ModifyInChosenOrder {
        player: Players,
        objects: Objects,
        then: &'static super::Effect,
    },
    /// Creatures divided into a "left" and a "right" pile, and attackers labelled with one of the
    /// two ([`super::LeftRight`]). Raging River.
    LeftRight(super::LeftRight),
    /// "For each [of the permanents], choose a player at random. Then each player gains control
    /// of each permanent for which they were chosen." Each permanent, and each token of a
    /// stack, has its own player, any player in the game, its controller included. The control
    /// changes happen together and last indefinitely. The outcome is every permanent a player
    /// was chosen for, so that "untap those permanents" follows as [`Objects::Those`].
    /// Scrambleverse.
    ControlAtRandom(Objects),
    /// "The mana value of [one of these objects]", where there may be several: the ability's
    /// controller chooses which as the instruction is reached (see CR 608.2d), and
    /// [`super::Amount::ManaValue`] of [`Objects::Those`](super::Objects::Those) then reads it.
    /// Only the mana value matters, so one object of each value is offered, and nobody is asked
    /// where they all have the same. With none there is no object, and the value is 0. Stinging
    /// Study.
    ChooseForManaValue(Objects),
    /// "Choose an opponent at random": one opponent of the ability's controller, each as likely, whom
    /// every player learns. The instructions after it name that opponent as [`Players::Chosen`].
    /// With `not_attacked_last_combat` it is one "that this creature didn't attack during your last
    /// combat": the latest combat phase of the controller's turns before the one now, whether or
    /// not the ability's source attacked in it. A creature attacked a player if it was declared as
    /// an attacker attacking them ([CR 508.6]), so an attack on their planeswalker doesn't count.
    /// It is no target. With no such opponent nobody is chosen and nothing was done, so a
    /// [`super::Condition::Did`] after it reads "if you can". Territorial Hellkite.
    ///
    /// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
    OpponentAtRandom { not_attacked_last_combat: bool },
    /// "Another one of your opponents chosen at random": an opponent of the ability's controller
    /// other than the player the resolving source currently enchants, each as likely (see
    /// [CR 609.3]). Sets [`Players::Chosen`]; with no other opponent, leaves it unset.
    /// Maddening Hex.
    ///
    /// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
    OtherOpponentAtRandom,
    /// "Choose a player at random": one player in the game, the ability's controller included,
    /// each as likely, whom every player learns. The instructions after it, and a reflexive
    /// ability they make, name that player as "that player". It is no target. Strax, Sontaran
    /// Nurse.
    PlayerAtRandom,
    /// "For each [permanent `among` accepts], choose a counter on it. You may put an additional
    /// counter of that kind on that permanent": as the instruction is reached the ability's
    /// controller picks which of those with counters get one, then a kind for each that has
    /// more than one ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)). The
    /// Caves of Androzani.
    AddOneCounterEach(Filter),
    /// "Choose an opponent with the most life among your opponents": the ability's controller
    /// chooses one of these players, as the instruction is reached ([CR 608.2d]), among those of
    /// them whose life total is the greatest of theirs. No other player's total matters, unlike
    /// with [`Players::MostLife`]. The one chosen is [`Players::Chosen`] afterwards, and one alone
    /// is chosen without asking. [`super::Objects::Those`] is still what the instruction before
    /// acted on. The Master, Gallifrey's End.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ChooseWithMostLife(Players),
    /// "Each player gains control of all nonland permanents other than [this] controlled by the next
    /// player in the chosen direction": to the left if `true`, else to the right. Who controls each
    /// permanent is read before any of them moves, and the changes last indefinitely. The outcome
    /// is the permanents that changed control. Aminatou, the Fateshifter.
    RotateNonlands(bool),
    /// "For each of those permanents, choose a different opponent. Each opponent gains control of
    /// the permanent for which they were chosen." The controller of the effect chooses an opponent
    /// for each permanent in turn, never one chosen before, and then the control changes happen
    /// together and last indefinitely (see CR 611.2a). A permanent beyond the number of opponents
    /// stays where it is. The outcome is the permanents an opponent was chosen for. Dack Fayden,
    /// Helping Hand.
    DistributeControlToOpponents(Objects),
    /// "An opponent separates those cards into two piles. Put all cards from the pile of your
    /// choice [somewhere] and the rest [elsewhere]": `separator` puts each of `objects`, cards in
    /// a zone every player sees, into one of the piles, either of which may be empty (see CR
    /// 700.3a and CR 700.3d). `chooser` picks one pile to move to `chosen_zone`, under their
    /// control if `chosen_under_chooser`, and the rest move to `other_zone` under their owners'
    /// control. With no card nothing is asked. The outcome is the cards of the pile chosen.
    /// Boneyard Parley.
    SeparateObjects {
        objects: Objects,
        separator: Players,
        chooser: Players,
        chosen_zone: Zone,
        chosen_under_chooser: bool,
        other_zone: Zone,
    },
    /// "Choose land or nonland. An opponent guesses whether the top card of your library is the
    /// chosen kind. Reveal that card." The ability's controller chooses a kind as the instruction
    /// is reached ([CR 608.2d]), then one opponent of their choice answers whether the top card of
    /// the controller's library is of that kind, and the card is revealed ([CR 701.20a]). The
    /// instruction did something when the opponent guessed right, so a [`super::Condition::Did`]
    /// after it reads "if they guessed right". With an empty library no guess is right. Gollum,
    /// Scheming Guide.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    ChooseLandOrNonlandOpponentGuesses,
    /// "[Player] guesses whether the card's mana value is greater than `over`": `player` guesses
    /// whether the card privately chosen by the preceding instruction has mana value greater than
    /// `over` ([CR 202.3d], [CR 202.3e], [CR 709.4b], [CR 608.2d]). The card is not revealed. The
    /// outcome carries the chosen card when `player` guessed wrong and nothing when they guessed
    /// right, so a following `if_then(Condition::Did, ...)` reads "if the player guessed wrong"
    /// and acts on that card as [`super::Objects::Those`]. Master of Predicaments.
    ///
    /// [CR 202.3d]: https://yawgatog.com/resources/magic-rules/#R2023d
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 709.4b]: https://yawgatog.com/resources/magic-rules/#R7094b
    GuessChosenManaValue { player: Players, over: u8 },
    /// "[Player] guesses whether that card's mana value is greater than [over]", where `over` is
    /// counted as the instruction is reached ([CR 608.2h]), as "the number of artifacts you control"
    /// is. It is [`ChoiceEffect::GuessChosenManaValue`] in every other way. With no card chosen nobody
    /// guesses and it did nothing. The Seventh Doctor.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    GuessAbove {
        player: Players,
        over: &'static super::Amount,
    },
    /// "Secretly choose a number between `first` and `last` that hasn't been chosen. If you do, an
    /// opponent guesses which number you chose, then you reveal the number you chose." It is the
    /// first instruction of a triggered ability. The controller chooses, then which opponent guesses
    /// where there are several, and no other player learns the number before the guess is made
    /// ([CR 608.2d]). The guess is among the same numbers, so the last one left is guessed right. The source remembers each revealed
    /// number as it remembers a mode ([`crate::ModeCount::ONE_UNCHOSEN`]), until it is a new object
    /// ([CR 400.7]). With every number chosen before, it does nothing.
    ///
    /// The instruction did something when the guess was wrong, [`super::Amount::ThatMany`] is the
    /// number guessed (0 where nobody guessed), and [`Players::ClashOpponent`] is who guessed.
    /// [`super::build::if_guessed`] reads all three. The Toymaker's Trap.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    GuessUnused { first: u8, last: u8 },
    /// "Choose land or nonland. Reveal cards from the top of your library until you reveal a card
    /// of the chosen kind. Put that card into your hand and the rest on the bottom of your library
    /// in a random order." The ability's controller chooses the kind as the instruction is reached
    /// ([CR 608.2d]). With no card of that kind the whole library is revealed and goes back.
    /// Abundant Harvest.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ChooseLandOrNonlandRevealUntil,
    /// [`ChoiceEffect::ChooseLandOrNonlandRevealUntil`] with the rest put on the bottom "in any
    /// order", which the controller chooses. Abundance.
    ChooseLandOrNonlandRevealUntilAnyOrder,
    /// "Each player chooses a creature type. Each player returns all [cards `among` accepts] of a
    /// type chosen this way from their graveyard": each player in turn order from the active
    /// player chooses a creature type ([CR 608.2d], [CR 101.4]), one that another has chosen if
    /// they like. The next instruction acts on every card in every graveyard that `among` accepts
    /// and that has a chosen type, at once, as [`Objects::Those`](super::Objects::Those).
    /// Patriarch's Bidding.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    EachPlayerChoosesCreatureType { among: Filter },
    /// "Each player chooses a creature type. Destroy all [permanents `among` accepts] that
    /// aren't of a type chosen this way": each player chooses as for
    /// [`ChoiceEffect::EachPlayerChoosesCreatureType`], and the next instruction acts on every
    /// permanent on the battlefield that `among` accepts and that has none of the chosen types,
    /// at once, as [`Objects::Those`](super::Objects::Those). Harsh Mercy.
    EachPlayerChoosesCreatureTypeSparing { among: Filter },
    /// "Each player secretly chooses a number. Then those numbers are revealed. Each player with the
    /// highest number loses that much life." Each player in turn order from the active player
    /// chooses ([CR 101.4]), and no player learns another's number until every one is chosen. The
    /// players with the highest number then lose the life at once. The instruction did something
    /// when its controller was one of them, so a [`super::Condition::Did`] after it reads "if you
    /// are one of those players". The rules let a player choose any number, zero included. Those
    /// offered end at the highest life total of a player, a bound that only a player who can't lose
    /// life or the game would want to pass: that much already costs anyone all of their life.
    /// Menacing Ogre.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    EachPlayerSecretlyChoosesNumber,
    /// "Each player secretly chooses a number 0 or greater, then all players reveal those numbers
    /// simultaneously and determine the highest and lowest numbers revealed this way." Each player
    /// chooses in turn order from the active player ([CR 101.4]), as for
    /// [`ChoiceEffect::EachPlayerSecretlyChoosesNumber`]. The instructions after it read the highest
    /// number as "that much" ([`Amount::ThatMany`]) and name players by the number they chose
    /// ([`Players::WithNumber`]). The numbers offered end at one more than the highest life total of
    /// a player, and at 20 or more: that is higher than a number that already costs anyone all of
    /// their life. It is the first instruction of its ability. Wheel of Misfortune.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    EachPlayerRevealsSecretNumber,
    /// "Choose a card name that hasn't been chosen from among [names]. Create a copy of the card
    /// with the chosen name. You may cast the copy." The ability's controller chooses one of
    /// these card names as the instruction is reached ([CR 608.2d]), of those not chosen for this
    /// ability of its source before. The source remembers each for as long as it is the same
    /// object, and with none left nothing happens. The copy is created outside the game
    /// ([CR 707.13]): "the player uses the Oracle card reference to determine the characteristics
    /// of the copy and creates the copy outside of the game." The controller may cast it for its
    /// costs at once, and it ceases to exist if they don't ([CR 704.5e]). The check accepts the
    /// instruction only in an activated ability. Garth One-Eye.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 704.5e]: https://yawgatog.com/resources/magic-rules/#R7045e
    /// [CR 707.13]: https://yawgatog.com/resources/magic-rules/#R70713
    ChooseUnchosenCardCopy(&'static [&'static str]),
    /// "Choose a number between 1 and 5. Flip that many coins", and what is done for each flip
    /// won and lost ([`super::CoinFlips`]). Yusri, Fortune's Flame.
    FlipCoinsRange(&'static super::CoinFlips),
    /// "The color or colors of your choice": the ability's controller chooses one or more of the
    /// five colors ([CR 105.1]) as the instruction is reached ([CR 608.2d]), and a
    /// [`Modification::Chosen`] of a color after it in the same resolution reads them all.
    /// Scuttlemutt.
    ///
    /// [CR 105.1]: https://yawgatog.com/resources/magic-rules/#R1051
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ChooseColors,
    /// "Flip a coin until you lose a flip" (see CR 705.2). The outcome is the flips won.
    /// Mirror March.
    FlipUntilLoss,
    /// "Flip a coin for each [permanent]" of `among`, with no winner of any flip (see CR 705.2).
    /// The next instruction acts on those whose coin came up tails, at once, as
    /// [`Objects::Those`](super::Objects::Those). Rakdos, the Showstopper.
    FlipCoinForEach { among: Objects },
    /// "Each [player] flips a coin": only heads or tails matters, so no player wins or loses a
    /// flip (see CR 705.2). The players whose coin came up tails are [`Players::Unpaid`] for
    /// the rest of the effect, as in "each player whose coin comes up tails sacrifices a
    /// creature of their choice". Goblin Assassin.
    FlipCoinEachPlayer { players: Players },
    /// "Flip a coin for each opponent you have. For each flip you win, ... For each flip you lose,
    /// ... that player": every coin is flipped before anything is done. Then `won` runs once with
    /// the number of flips won as [`Amount::ThatMany`](super::Amount::ThatMany), and `lost` once,
    /// where the opponents whose flips were lost are [`Players::Unpaid`]. Mutalith Vortex Beast.
    FlipForOpponents {
        won: &'static super::Effect,
        lost: &'static super::Effect,
    },
    /// Roll as one group for each player and run the continuation. [Rules](super::dice#rollgroup).
    RollGroup(super::GroupRoll),
    /// The results table of the last such roll of the resolution. [Rules](super::dice#resulttable).
    ResultTable(&'static [super::DieResult]),
    /// "Choose one result", of the two a player just rolled. [Rules](super::dice#assignpair).
    AssignPair {
        first: &'static super::Effect,
        other: &'static super::Effect,
    },
    /// "Flip two coins. If both coins come up heads, [do this]. If both coins come up tails, [do
    /// that]", with no winner of either flip (see CR 705.2), so nothing triggers on one. Nothing
    /// is done when the coins differ. Two-Headed Giant.
    FlipPair {
        both_heads: &'static super::Effect,
        both_tails: &'static super::Effect,
    },
    /// "Each opponent chooses two cards in their graveyard and exiles the rest": each of
    /// `players`, in turn order from the active player ([CR 101.4]), chooses `keep` cards in
    /// their own graveyard, and then every other card in those graveyards is exiled at once. A
    /// player with `keep` cards or fewer keeps them all and is asked nothing. These are no
    /// targets. Watchers of the Dead.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    KeepInGraveyardExileRest { players: Players, keep: u8 },
    /// "Exile a permanent you control or a card from your hand or graveyard": `player` chooses
    /// one object as the instruction is reached ([CR 608.2d]), among the permanents they control
    /// and the cards in their own hand and graveyard, as far as `zones` lists those zones, and
    /// it is exiled. The ability's own source is one of them. It is no target. With nothing to
    /// choose, nothing happens ([CR 609.3]). Under [`super::Stop::Times`] each pass chooses from
    /// what is left. Lich's Mastery.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
    ExileOneOfOwn { player: Players, zones: ZoneSet },
    /// "For this turn copy the model onto your lands of the chosen subtype and give them haste" (see CR 608.2d, CR 613.1a, CR 707.2).
    CopyLandsOfChosenType { model: Objects },
    /// Pick at most one matching card from the union of these zones and put it onto the battlefield tapped.
    PutTappedFromEither {
        player: Players,
        filter: Filter,
        zones: ZoneSet,
    },
    /// "For each permanent destroyed this way, its controller reveals cards from the top of their
    /// library until [a `matching` card] is revealed and exiles that card. Those players put the
    /// exiled cards onto the battlefield, then shuffle." It follows the instruction that destroys
    /// and consumes what was destroyed, tokens included: each destroyed permanent contributes one
    /// reveal sequence from the top of the library of the player who controlled it as it left.
    /// An indestructible permanent or an illegal target contributes nothing. In turn order
    /// ([CR 101.4]), each player exiles one distinct matching card for each of their permanents,
    /// continuing past the cards already revealed. All of them enter at once, and then each player who revealed shuffles. Indomitable Creativity.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    RevealForDestroyed { matching: Filter },
    /// A choice that moves cards and then acts on what moved.
    Linked(super::LinkedChoice),
    /// "Each opponent sacrifices an artifact creature and a nonartifact creature of their
    /// choice": each of `players`, in turn order ([CR 101.4]), chooses one distinct permanent
    /// they control for each of `filters` that one is left for, and then every chosen permanent
    /// is sacrificed in one event ([CR 701.21a]). A player with nothing for one filter still
    /// sacrifices for the others. Perilous Predicament.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    SacrificeByFilters {
        players: Players,
        filters: &'static [Filter],
    },
    /// "Each player sacrifices the one of these they control unless they pay its mana cost": in turn
    /// order, each of `players` who controls a permanent `among` accepts chooses one of them if
    /// there are several, then pays its mana cost or doesn't, and once everybody has decided, the
    /// permanents not paid for are sacrificed at once ([CR 101.4]). The cost has its colors, and an
    /// {X} in it is 0. One with no mana cost can't be paid for ([CR 118.6]), and {0} can. Tariff.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
    PayItsManaCostOrSacrifice { players: Players, among: Filter },
    /// "For each player, you choose from among the permanents that player controls an artifact
    /// and a creature. Then each player sacrifices all other nonland permanents they control":
    /// the controller of the effect keeps one of each player's permanents `choose_from` accepts
    /// per type in `types`, and the unchosen permanents `among` accepts are sacrificed. Tragic
    /// Arrogance.
    ChooseByTypeSacrificeRest {
        players: Players,
        choose_from: Filter,
        among: Filter,
        types: &'static [Types],
    },
    /// "Choose an order for artifacts, creatures, and lands. Each player sacrifices one
    /// permanent of their choice of the first type, sacrifices two of their choice of the second
    /// type, then sacrifices three of their choice of the third type": the ability's controller
    /// orders the card types of `filters`, each a [`Filter::Types`] of one type, as the instruction is reached ([CR 608.2d]), choosing each but the last.
    /// Then for the nth type, each of `players` chooses n permanents of it in turn order and all
    /// are sacrificed at once ([CR 101.4]), before the next type. Rite of Ruin.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    SacrificeInChosenOrder {
        players: Players,
        filters: &'static [Filter],
    },
    /// "That creature deals damage equal to its power divided as its controller chooses among
    /// any number of those Wolves": `from` deals `amount` damage, divided among the permanents
    /// of `among`, as `chooser` says when the instruction is followed (see [CR 608.2d]). Nothing
    /// is targeted, so this is no division made as the ability is put on the stack. Each of
    /// `among` may be given none, and all of the damage is dealt at once. With one permanent
    /// there, or no damage, nobody is asked. Master of the Wild Hunt.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    DealDividedDamage {
        from: Objects,
        among: Objects,
        chooser: Players,
        amount: Amount,
    },
    /// "This deals [amount] damage to a creature or player" without targeting: as the instruction
    /// resolves, its controller chooses any creature on the battlefield or any player
    /// (see [CR 608.2d]), and the resolving source deals that much damage to them
    /// (see [CR 120.3]). Comet, Stellar Pup.
    ///
    /// [CR 120.3]: https://yawgatog.com/resources/magic-rules/#R1203
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    DealDamageToCreatureOrPlayer { amount: Amount },
    /// "Choose a source you control": the ability's controller chooses one of the sources of damage
    /// that the filter accepts, among those [CR 609.7a] lists: a permanent, a spell on the stack, or an
    /// object that something on the stack or an effect waiting to apply refers to, even one that
    /// has left. The rest of the effect knows it as "that source": [`crate::Rewrite::MultiplyNext`] by
    /// [`Objects::Those`], and [`crate::Effect::PreventDamage`] from [`Filter::OneOf`] of
    /// [`Objects::Those`]. With no such source, those do nothing. Desperate Gambit chooses it before
    /// its coin is flipped.
    ///
    /// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
    ChooseSource(&'static Filter),
    /// "You may reveal X [filter] cards in your hand": the ability's controller chooses any
    /// number of matching cards in their hand (zero included) as the instruction is reached
    /// ([CR 608.2d], [CR 701.20a]), and reveals them all. The outcome is the revealed cards, so
    /// [`Amount::ThatMany`] counts them and [`Condition::Did`](super::Condition::Did) is true
    /// when at least one card was revealed. Nightshade Assassin.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    MayRevealAnyNumberFromHand { filter: Filter },
    /// "Target player reveals their hand and the top card of their library. You choose a card
    /// revealed this way. That player puts the chosen card on the bottom of their library":
    /// `player` reveals their hand and the top card of their library ([CR 701.20a], [CR 401.2]),
    /// then the ability's controller chooses one card from that combined pool ([CR 608.2d]) and
    /// `player` puts it on the bottom of their library. Psychotic Episode.
    ///
    /// [CR 401.2]: https://yawgatog.com/resources/magic-rules/#R4012
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    RevealHandAndTopChooseBottom { player: Players },
    /// "Each player chooses a number of lands they control equal to the number of lands controlled
    /// by the player who controls the fewest, then sacrifices the rest. Players sacrifice
    /// creatures and discard cards the same way": in turn order ([CR 101.4]), each player keeps
    /// lands equal to the minimum and all others are sacrificed at once ([CR 701.21a]); then the
    /// same for creatures; then each player chooses cards in hand to discard down to the minimum
    /// and all are discarded at once ([CR 701.9a]). Restore Balance.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 701.9a]: https://yawgatog.com/resources/magic-rules/#R7019a
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    BalanceToFewest,
    /// "Add mana equal to [permanent]'s mana cost": the ability's controller adds the mana that each
    /// symbol of the mana cost of the one permanent named represents, or of what it was as it left the
    /// battlefield. A generic symbol {N} adds N colorless mana, a snow symbol one colorless mana, a
    /// Phyrexian symbol one of its color, and {X} none. For each hybrid symbol the player chooses a
    /// half ([CR 106.8]) as the instruction is reached ([CR 608.2d]). A permanent with no mana cost
    /// adds none. The outcome is the mana added. Elemental Resonance.
    ///
    /// [CR 106.8]: https://yawgatog.com/resources/magic-rules/#R1068
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    AddManaCostOf(Objects),
    /// "You and target opponent each flip a coin. [This] deals `damage` damage to each player
    /// whose coin comes up tails. Repeat this process until [all] players' coins come up heads
    /// on the same flip": you and `with` flip. Only the face matters, so no player wins or loses
    /// a flip ([CR 705.2]). The damage of one pass is dealt at the same time. Mana Clash.
    ///
    /// [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
    FlipUntilAllHeads { with: Players, damage: u8 },
    /// "[Player] reveals cards from the top of their library until a [filter] card or X cards are
    /// revealed, whichever comes first", then moves them as [`super::Revealed`] says:
    /// [`super::build::reveal_until_at_most`]. Thought Dissector.
    RevealUntilCapped(RevealCapped),
    /// Reveal until N matches or library exhaustion, retaining all revealed cards as one set.
    /// Aurora Awakener, Kindred Summons, Sanar, Innovative First-Year.
    RevealUntilMatches {
        count: &'static Amount,
        filter: &'static Filter,
        take: RevealSelection,
        shuffle_rest: bool,
    },
    /// "Each player exiles the top card of their library. The player who exiled the card with the
    /// greatest mana value takes an extra turn after this one. If two or more players' cards are
    /// tied for greatest, the tied players repeat this process until the tie is broken." A player
    /// with no card to exile drops out, and with none left no one takes a turn. Nobody is asked
    /// anything. Timesifter.
    GreatestExiledTakesExtraTurn,
    /// "Starting with you, each player chooses one of the exiled cards and puts it onto the
    /// battlefield [tapped] under their control. Repeat this process until all cards exiled this
    /// way have been chosen." The cards are [`Objects::ExiledThisWay`](super::Objects). A card
    /// that can't enter is chosen all the same. Thieves' Auction.
    DraftExiled { tapped: bool },
    /// "Choose a land of each basic land type": the ability's controller chooses one permanent
    /// for each filter of `among` that some permanent passes, as the instruction is reached
    /// ([CR 608.2d]). One permanent may be chosen for several filters, as a land with two basic
    /// land types may ([CR 305.6]). The outcome is every permanent chosen, for the next
    /// instruction to act on at once. Sundering Titan.
    ///
    /// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ChooseOneOfEach {
        among: &'static [Filter],
        prompt: Prompt,
    },
    /// "Choose a card name. [Guesser] guesses whether a card with that name is in your hand. You
    /// may reveal your hand. If you do and your opponent guessed wrong, draw a card." The
    /// controller names a card ([CR 201.4]), `guesser` answers yes or no without seeing the hand,
    /// and the controller then chooses whether to reveal it ([CR 701.20a]). The outcome is the
    /// cards drawn. Liar's Pendulum.
    ///
    /// [CR 201.4]: https://yawgatog.com/resources/magic-rules/#R2014
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    NameCardOpponentGuessesInHand { guesser: Players },
    /// "Flip a coin until you lose a flip or choose to stop flipping. If you lose a flip, this has
    /// no effect. If you win one or more flips, [do this]. If you win two or more, [this]. If you
    /// win three or more, [this]." The controller chooses after each flip won whether to go on
    /// ([CR 705.2]). After a lost flip nothing is done. Otherwise each of `rewards` is done whose
    /// place, counted from one, is at most the flips won. Fiery Gambit.
    ///
    /// [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
    FlipUntilLossOrStop {
        rewards: [&'static super::Effect; 3],
    },
    /// "Each player may bid life. You start the bidding with a bid of any number. In turn
    /// order, each player may top the high bid. The bidding ends if the high bid stands": the
    /// ability's controller bids any number, zero included, and then each player in turn order
    /// tops the high bid or passes, until the turn comes back to the high bidder. The next
    /// instructions read the high bidder as the chosen player ([`Players::Chosen`]) and the
    /// high bid as "that much" ([`Amount::ThatMany`]). Pain's Reward.
    BidLife,
    /// "Starting with you, each player votes for [one] or [other]", and what is done (`Effect::vote`).
    Vote {
        options: &'static [&'static str],
        then: &'static super::Effect,
    },
    /// "For each money vote, [effect]", within a vote: `then` once for each vote for the option at
    /// this place, whose voter is [`super::Players::ThatPlayer`] ([`super::Effect::for_each_vote`]).
    ForEachVote {
        option: u8,
        then: &'static super::Effect,
    },
    /// [`ChoiceEffect::Vote`] where every vote is revealed at once ([`super::Effect::secret_vote`]).
    SecretVote {
        options: &'static [&'static str],
        then: &'static super::Effect,
    },
    /// "Starting with you, each player votes for a [one of `among`]" (`Effect::vote_for_one`).
    VoteForOne { among: Objects },
    /// Vote publicly on matching cards in your graveyard and execute then with the tally (`Effect::vote_for_cards`).
    VoteForCards {
        among: Filter,
        then: &'static super::Effect,
    },
    /// Secretly vote for up to one creature, then reveal (`Effect::secret_creature_vote`, CR 701.38a).
    SecretCreatureVote,
    /// Secretly vote for another player, then reveal (`Effect::secret_player_vote`).
    SecretPlayerVote {
        opponent: &'static super::Effect,
        you: &'static super::Effect,
    },
    /// Secretly vote for any player, then reveal (`Effect::secret_vote_for_players`).
    SecretVoteForPlayers { then: &'static super::Effect },
    /// Secretly vote for one matching creature, then reveal (`Effect::secret_vote_for_creatures`).
    SecretVoteForCreatures {
        among: Filter,
        then: &'static super::Effect,
    },
    /// "Each opponent secretly chooses [one word] or [the other], then the choices are revealed",
    /// and what is done with them ([`super::Effect::secret_binary`]). Prisoner's Dilemma.
    SecretBinary {
        options: [&'static str; 2],
        unanimous: [&'static super::Effect; 2],
        mixed_first: &'static super::Effect,
    },
    /// "Redistribute any number of players' life totals": as the instruction is reached
    /// ([CR 608.2d]), the ability's controller chooses for each player whose life total that
    /// player gets, each total going to one player, and then every total changes at once. A
    /// player who keeps their own is not one of the players redistributed among. Reverse the
    /// Sands.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    RedistributeLifeTotals,
    /// "[Player] reveals their hand. That player exiles a card from it, then you exile a card
    /// from it. Repeat this process until all cards in that hand have been exiled. That player
    /// returns the cards they exiled this way to their hand and puts the rest into their
    /// graveyard." `player` is one player. Struggle for Sanity.
    AlternateExileFromHand { player: Players },
    /// "Each player chooses a number of permanents they control equal to [count], then
    /// sacrifices the rest" ([`build::keep_amount_and_sacrifice_rest`]). `count` is read once,
    /// before anyone chooses. A player with that many or fewer keeps them all and isn't asked.
    /// The outcome is that of the sacrifice. Balancing Act.
    ///
    /// [`build::keep_amount_and_sacrifice_rest`]: crate::build::keep_amount_and_sacrifice_rest
    KeepAmountSacrificeRest {
        players: Players,
        among: Filter,
        count: Amount,
    },
    /// "Choose [count] cards in your hand and discard the rest"
    /// ([`build::keep_in_hand_and_discard_rest`]): in turn order each of `players` chooses the
    /// cards to keep, and then all the others are discarded at once. `count` is read once. The
    /// outcome is that of the discard. Breakthrough, Balancing Act.
    ///
    /// [`build::keep_in_hand_and_discard_rest`]: crate::build::keep_in_hand_and_discard_rest
    KeepInHandDiscardRest { player: Players, count: Amount },
    /// "Choose any number of creatures target player controls. Choose the same number of
    /// creatures another target player controls. Those players exchange control of those
    /// creatures" ([`build::exchange_chosen_control`]). `between` names the two players, and
    /// the ability's controller makes both choices as it resolves (see CR 608.2d). With fewer
    /// than two players left to it, nothing happens. Cultural Exchange.
    ///
    /// [`build::exchange_chosen_control`]: crate::build::exchange_chosen_control
    ExchangeChosenControl { between: Players, among: Filter },
    /// "For each [object of `of`], its controller creates a token that's a copy of that
    /// creature" ([`build::create_copies_for_controllers`]). All the tokens enter as one event.
    /// The outcome is the tokens. Parallel Evolution.
    ///
    /// [`build::create_copies_for_controllers`]: crate::build::create_copies_for_controllers
    CreateCopiesForControllers { of: Objects },
    /// "Create a token that's a copy of one of them" ([`crate::build::create_copy_of_one`]).
    /// Twilight Diviner.
    CreateCopyOfOne { among: Objects },
    /// "An opponent takes one pile out of consideration": exile the top `down` cards of your
    /// library in a face-down pile, then exile the top `up` cards of your library in a face-up
    /// pile. An opponent chooses one of those piles. Put that pile into your graveyard. Look at the
    /// cards in the other pile, then perform `then`. Neither side gets hidden previews before the
    /// choice (see [CR 608.2c], [CR 608.2d]). Abstract Performance.
    ///
    /// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ExilePiles {
        down: u8,
        up: u8,
        then: &'static super::Effect,
    },
    /// "You may have [`objects`] become a copy of [`matching`] card from among those cards
    /// [`duration`]" ([`crate::build::may_copy_card_that_left`]). Spirit of Resilience.
    MayCopyCardThatLeft {
        objects: Objects,
        matching: Filter,
        duration: Duration,
    },
    /// Exile from each specified library through a running mana value threshold.
    ExileThroughValue { players: Players, threshold: u8 },
    /// Offer a free cast immediately under this ceiling, otherwise put the card into hand.
    CastWithinOrHand {
        card: Objects,
        ceiling: &'static Amount,
    },
    /// "Starting with the next opponent in turn order, each opponent chooses a [matching] card in
    /// your graveyard that hasn't been chosen." The outcome is every card chosen (CR 101.4,
    /// 608.2d). Rejoin the Fight.
    DistinctByOpponents(&'static Filter),
    /// "Each [player] chooses a [among] they control." Each player chooses in turn order against
    /// the same game, and the outcome is every permanent chosen (CR 101.4, 608.2d). Summon:
    /// Valefor.
    EachChoosesOwn { players: Players, among: Filter },
    /// "Starting with you, each player may choose a [matching] permanent" for the following
    /// effect ([CR 101.4], [CR 608.2d]). Players choose in turn order against the same game, may
    /// decline, and may choose a permanent already chosen by another player. The outcome is the
    /// union of all chosen permanents. Druid of Purification.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    EachMayChoosePermanent(Filter),
    /// "Starting with you, each player chooses up to [keep] permanents they control. All permanents
    /// other than [except] that weren't chosen this way phase out."
    /// ([`build::phase_out_unchosen`]). A player may choose none ([CR 107.1c]), and each sees the
    /// choices made before theirs ([CR 101.4]). An attachment goes with what it is attached to even
    /// if it was chosen (see CR 702.26g). The outcome is the permanents that phased out directly.
    /// Disciple of Caelus Nin.
    ///
    /// [`build::phase_out_unchosen`]: crate::build::phase_out_unchosen
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    /// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
    PhaseOutUnchosen { keep: u8, except: Objects },
    /// "Choose a color of a permanent [player] controls. Add one mana of that color." (CR 608.2d).
    /// Offers the union of colors among that player's permanents, with no colorless option; adds
    /// nothing if they control none. Meteor Crater.
    ChoosePermanentColorForMana(Players),
    /// "You may exile a [first] you control and an [second] you control": two different
    /// permanents that you control, one passing each filter, exiled together, or neither
    /// ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)). Nothing is asked
    /// unless there is such a pair. "If you do" reads the outcome. Fugitive of the Judoon.
    ExilePair(Filter, Filter),
    /// "[Players] each discard a card or sacrifice a permanent." Each chooses in turn order
    /// against the same game, then all chosen discards and sacrifices happen together (CR 101.4).
    /// The outcome is every card put into a graveyard this way. Eumidian Wastewaker.
    DiscardOrSacrifice { players: Players, with_you: bool },
    /// Sacrifice one of the combat damage sources and reveal through a creature sharing a type with it.
    SacrificeFromHitThenReveal,
    /// "Each player chooses a party from among creatures they control, then sacrifices the rest"
    /// ([`crate::build::choose_party_and_sacrifice_rest`]): up to one each of [`Filter::PARTY`],
    /// no creature for two (see CR 700.8d). The outcome is that of the sacrifice. Stick Together.
    ChooseParty(Players),
    /// The resolving controller chooses one creature for each player. Each player keeps that creature and those sharing a type with it.
    KeepSharingWithChosen,
    /// "Look at the top card of your library. If it's a [`first`] card, you may put it onto the
    /// battlefield. If it's a [`second`] card, you may reveal it and put it into your hand.
    /// Otherwise, you may put it into your graveyard." The card stays private until revealed
    /// ([CR 701.20a]). If it left the library under the first offer ([CR 400.7]), neither later
    /// offer applies. Declining the first offer leaves it eligible for the second. Bison Whistle.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    LookThenOffer { first: Filter, second: Filter },
    /// Offer the countered card without mana cost only if the counter put it into exile.
    CastCounteredInExile,
    /// Each opponent may accept the same token creation, then repeat it for you per acceptance ([CR 608.2c]).
    TemptWithTokens {
        token: &'static CardDef,
        count: Amount,
    },
    /// Opponents secretly bid >= 0; chosen highest takes damage, may free-cast from `among`, you put uncast one in hand.
    OpponentsBidForExiled { among: Objects },
    /// [`super::JointChoice`].
    Joint(super::JointChoice),
    /// "Starting with you, each player may pay any amount of mana" ([`super::Effect::join_mana`]).
    JoinMana { then: &'static super::Effect },
    /// "[Players] each secretly choose 1, 2, or 3" ([`super::Effect::secret_numbers`]).
    SecretNumbers { players: Players, max: u8 },
    /// Each chooser privately picks a permanent, then reveal the set ([`super::Effect::secret_selections`]).
    SecretSelections { choosers: Players, among: Objects },
    /// Each player privately picks a creature they control and one they don't ([`super::Effect::secret_creature_pair`]).
    SecretCreaturePair,
    /// "Each opponent chooses money, friends, or secrets", "for each player, choose friend or foe"
    /// ([`super::Effect::collect_options`]). Master of Ceremonies.
    CollectOptions {
        players: Players,
        chooser: Players,
        options: &'static [&'static str],
        effects: &'static [super::Effect],
    },
    /// "For each of those tokens, you may put an Aura card from your hand and/or graveyard onto
    /// the battlefield attached to it": may place one matching attachment onto each of
    /// `recipients`, chosen for one recipient after another among your `filter` cards in the zones
    /// of `from` that could be attached to it. A card is chosen once, and all of them then enter
    /// at once ([CR 608.2f](https://yawgatog.com/resources/magic-rules/#R6082f)). Liberated
    /// Livestock.
    AttachToEach {
        recipients: Objects,
        from: ZoneSet,
        filter: Filter,
    },
}

mod types;
pub use types::{LeftRight, NumberRank, RevealCapped, RevealSelection};
