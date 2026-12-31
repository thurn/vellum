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

/// The permanent types ([CR 110.4]), as [`ChoiceEffect::ReturnByPermanentType`] asks about
/// them one after another.
///
/// [CR 110.4]: https://yawgatog.com/resources/magic-rules/#R1104
pub static PERMANENT_TYPE_FILTERS: [Filter; 6] = [
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::BATTLE),
    Filter::Types(Types::CREATURE),
    Filter::Types(Types::ENCHANTMENT),
    Filter::Types(Types::LAND),
    Filter::Types(Types::PLANESWALKER),
];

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
    /// [Rules](super::choice_rules#oneofby).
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
    /// [`super::FaceDownEffect::ReturnFaceDown`]. With no card left to return nothing is asked. The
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
    /// "For each permanent type, return up to one card of that type from your graveyard to the
    /// battlefield": `player` chooses for one type after another, as the instruction is followed
    /// ([CR 608.2d]), and every chosen card enters at once. A card of two types fills the first
    /// it is chosen for and enters once. The outcome is every permanent put there, so the next
    /// instruction counts the cards returned. Revival Experiment.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ReturnByPermanentType { player: Players },
    /// "Return any number of [cards] with total power [most] or less to the battlefield": the
    /// controller chooses as the instruction is followed ([CR 608.2d]), and the chosen cards
    /// enter at once. Power is signed, so a card of negative power makes room for another, and
    /// only the total of the whole choice is bounded. Moorland Rescuer.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    ReturnWithinPower { among: Objects, most: Amount },
    /// [Rules](super::choice_rules#noteunnotedcreaturetype).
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
        consequence: Option<crate::prompt::PileConsequence>,
    },
    /// "Starting with you, each player separates all [permanents `among` accepts] they control
    /// into `piles` piles. Then each player chooses one of their piles at random and sacrifices
    /// those permanents": each player, in turn order from the ability's controller, puts each of
    /// their permanents into one of their piles, any of which may be empty (see CR 700.3a and CR
    /// 700.3d), and one who controls none is asked nothing. Then one pile of each player, every
    /// one as likely, is chosen, and all of those permanents are sacrificed at once. The outcome is
    /// the permanents that left the battlefield. Whims of the Fates.
    SeparatePermanentsRandom { piles: u8, among: Filter },
    /// [Rules](super::choice_rules#modifyinchosenorder).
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
    /// [Rules](super::choice_rules#opponentatrandom).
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
    /// [Rules](super::choice_rules#chooselandornonlandopponentguesses).
    ChooseLandOrNonlandOpponentGuesses,
    /// [Rules](super::choice_rules#guesschosenmanavalue).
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
    /// [Rules](super::choice_rules#guessunused).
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
    /// [Rules](super::choice_rules#eachplayerchoosescreaturetype).
    EachPlayerChoosesCreatureType { among: Filter },
    /// "Each player chooses a creature type. Destroy all [permanents `among` accepts] that
    /// aren't of a type chosen this way": each player chooses as for
    /// [`ChoiceEffect::EachPlayerChoosesCreatureType`], and the next instruction acts on every
    /// permanent on the battlefield that `among` accepts and that has none of the chosen types,
    /// at once, as [`Objects::Those`](super::Objects::Those). Harsh Mercy.
    EachPlayerChoosesCreatureTypeSparing { among: Filter },
    /// [Rules](super::choice_rules#eachplayersecretlychoosesnumber).
    EachPlayerSecretlyChoosesNumber,
    /// [Rules](super::choice_rules#eachplayerrevealssecretnumber).
    EachPlayerRevealsSecretNumber,
    /// [Rules](super::choice_rules#chooseunchosencardcopy).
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
    /// "Roll to visit your Attractions". [Rules](super::dice#rolltovisit).
    RollToVisit(Players),
    /// "Claim the prize!", and the prize. [Rules](super::dice#claimprize).
    ClaimPrize(&'static super::Effect),
    /// Roll dice and store each result on a permanent. [Rules](super::dice#storerollresults).
    StoreRollResults {
        object: Objects,
        sides: u8,
        count: u8,
    },
    /// Reroll any number of a permanent's stored results. [Rules](super::dice#rerollstoredresults).
    RerollStoredResults(Objects),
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
    /// [Rules](super::choice_rules#exileoneofown).
    ExileOneOfOwn { player: Players, zones: ZoneSet },
    /// "For this turn copy the model onto your lands of the chosen subtype and give them haste" (see CR 608.2d, CR 613.1a, CR 707.2).
    CopyLandsOfChosenType { model: Objects },
    /// Pick at most one matching card from the union of these zones and put it onto the battlefield tapped.
    PutTappedFromEither {
        player: Players,
        filter: Filter,
        zones: ZoneSet,
    },
    /// [Rules](super::choice_rules#revealfordestroyed).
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
    /// "Sacrifice it unless you pay its mana cost reduced by {less}": the controller of the effect
    /// pays the mana cost of each permanent `of` names with `less` of its generic mana gone, or
    /// sacrifices it. Only generic mana is reduced (see CR 118.7a), an {X} is 0, and one with no
    /// mana cost can't be paid for (see CR 118.6). Flash.
    PayItsReducedManaCostOrSacrifice { of: Objects, less: u8 },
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
    /// [Rules](super::choice_rules#sacrificeinchosenorder).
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
    /// [Rules](super::choice_rules#choosesource).
    ChooseSource(&'static Filter),
    /// [Rules](super::choice_rules#mayrevealanynumberfromhand).
    MayRevealAnyNumberFromHand { filter: Filter },
    /// [Rules](super::choice_rules#revealhandandtopchoosebottom).
    RevealHandAndTopChooseBottom { player: Players },
    /// [Rules](super::choice_rules#balancetofewest).
    BalanceToFewest,
    /// [Rules](super::choice_rules#addmanacostof).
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
    /// [Rules](super::choice_rules#chooseoneofeach).
    ChooseOneOfEach {
        among: &'static [Filter],
        prompt: Prompt,
    },
    /// "Each player chooses one object they have in that zone for each of these filters": each
    /// of `players`, in turn order from the active player, chooses for each filter of `among`
    /// one of their own objects in `zone` that passes it, the permanents they control or the
    /// cards in their hand (see CR 101.4 and CR 608.2d). One object may be chosen for several
    /// filters (see CR 305.6 and CR 105.3's colors). Nothing moves until all have chosen: the
    /// outcome is everything chosen, for the next instruction to act on at once. Global Ruin,
    /// Planar Overlay and Noxious Vapors.
    EachPlayerChoosesOneOfEach {
        players: Players,
        zone: Zone,
        among: &'static [Filter],
        prompt: Prompt,
    },
    /// "Each player separates the matching permanents they control into two piles. For each
    /// player, one of their piles is chosen by one of their opponents of their choice", then
    /// "destroy all of them in the chosen piles. Tap all of them in the other piles". Every
    /// player makes their piles first, in turn order from the active player, and either pile may
    /// be empty (see CR 700.3a and CR 700.3d). Then each in turn picks an opponent, who chooses
    /// one of the two. The chosen permanents are destroyed at once and then the others tapped, so
    /// a chosen permanent that can't be destroyed is not tapped either. The outcome is the
    /// permanents destroyed. Bend or Break.
    SeparateEachChosenByOpponent { among: Filter },
    /// [Rules](super::choice_rules#namecardopponentguessesinhand).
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
    /// "You and target spell's controller bid life. You start the bidding with a bid of 1. In
    /// turn order, each player may top the high bid. The bidding ends if the high bid stands":
    /// the ability's controller bids `opening`, which is no choice, and then the players of
    /// `bidders` answer in turn order, each topping the high bid or passing, until the turn comes
    /// back to the high bidder. With no other bidder, as where the targeted spell is the
    /// controller's own, the controller's bid stands. The high bidder and the high bid are read
    /// as after [`ChoiceEffect::BidLife`]. Mages' Contest, Illicit Auction.
    BidLifeBetween { bidders: Players, opening: u8 },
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
    /// [Rules](super::choice_rules#exilepiles).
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
    /// "Starting with the next opponent in turn order, each opponent chooses a different [filter]
    /// card from among them": [`ChoiceEffect::DistinctByOpponents`] of the cards `among` names.
    /// The outcome is every card chosen (CR 101.4, 608.2d). Manifold Insights.
    DistinctByOpponentsAmong {
        among: Objects,
        filter: &'static Filter,
    },
    /// "Choose a [filter] permanent you don't control, then each other player chooses a [filter]
    /// permanent they don't control that hasn't been chosen this way." The controller of the effect
    /// chooses first, then the others in turn order from the active player, and a player with
    /// nothing left is skipped. The outcome is every permanent chosen (CR 101.4, 608.2d). Fortunate
    /// Few.
    EachChoosesUnchosenOfOthers(Filter),
    /// "Each player chooses a creature type and [any number of] cards of that type from their
    /// graveyard": each player in turn order from the active player chooses a type and then any
    /// number of their own cards that have it. The outcome is every card chosen, for the next
    /// instruction to move at once (CR 101.4, 608.2d). Grave Sifter.
    EachChoosesCreatureTypeThenCards,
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
    /// [Rules](super::choice_rules#phaseoutunchosen).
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
    /// [Rules](super::choice_rules#lookthenoffer).
    LookThenOffer { first: Filter, second: Filter },
    /// Offer the countered card without mana cost only if the counter put it into exile.
    CastCounteredInExile,
    /// Each opponent may accept the same token creation, then repeat it for you per acceptance ([CR 608.2c]).
    ///
    /// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
    TemptWithTokens {
        token: &'static CardDef,
        count: Amount,
    },
    /// Opponents secretly bid >= 0; chosen highest takes damage, may free-cast from `among`, you put uncast one in hand.
    OpponentsBidForExiled { among: Objects },
    /// [`super::JointChoice`].
    Joint(super::JointChoice),
    /// "You may put a sticker on a nonland permanent you own" ([CR 123.3]): "that player chooses a
    /// sticker that is not currently on any objects they own from among the stickers they have
    /// access to and puts it on that object." `player` may choose one of the objects `on` names that
    /// they own (see CR 123.3b), then a sticker that `spec` allows and whose ticket cost they can
    /// pay, and pays it, as many times as `spec` says. Nothing is targeted. A player with no sheets
    /// or nothing legal to place is asked nothing.
    ///
    /// Then `then` runs, with the stickered objects as the ones acted on and the number of stickers
    /// placed as "that many": none and zero if nothing was placed.
    ///
    /// [CR 123.3]: https://yawgatog.com/resources/magic-rules/#R1233
    PlaceSticker {
        player: Players,
        on: Objects,
        spec: &'static crate::StickerSpec,
        then: &'static [super::Effect],
    },
    /// "Choose an opponent. [`then`]", for this sequence only: the ability's controller chooses
    /// one of `eligible` as the instruction is reached ([CR 608.2d]), and `then` names that
    /// player as [`Players::Chosen`]. A later instruction of this kind asks again, and the
    /// choice made before it is forgotten when `then` ends. With nobody eligible, `then` is not
    /// carried out. Boreas Charger, Infernal Offering.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    WithOpponent {
        eligible: Players,
        then: &'static super::Effect,
    },
    /// "Each opponent may create [a token]. For each opponent who does, you create [a token]":
    /// as [`ChoiceEffect::TemptWithTokens`], but your tokens are all created at once, so there
    /// is one event of creating them ([CR 608.2c]). Tempting Contract.
    ///
    /// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
    OfferTokensTogether {
        token: &'static CardDef,
        count: Amount,
    },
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
    /// "[Player] [does `otherwise`] unless they sacrifice [count] [permanents] of their choice":
    /// the player says whether they sacrifice, and may say so only while they control that many
    /// that can be sacrificed ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183):
    /// "A player can’t pay a cost without having the necessary resources to pay it fully.").
    /// Otherwise `otherwise` is carried out. Archfiend of Spite.
    UnlessSacrifices {
        player: Players,
        count: super::Amount,
        filter: Filter,
        otherwise: &'static super::Effect,
    },
    /// "[`otherwise`] each of [objects] unless its controller has you draw a card": the controllers answer in turn order starting with the active player,
    /// then all the cards are drawn at once, then `otherwise` acts on every object whose
    /// controller declined, at once, as [`Objects::Those`](super::Objects::Those). Decoy Gambit.
    ControllersMayHaveYouDraw {
        objects: Objects,
        otherwise: &'static super::Effect,
    },
    /// "Each player gains control of a [filter] permanent of your choice controlled by the player
    /// to their right" ([`build::each_takes_from_right`]). The ability's controller makes every
    /// choice as it resolves, then all the permanents change control at once and indefinitely.
    /// "Right" is about the seats, not the turn order. A player whose neighbour has no such
    /// permanent gains nothing. The outcome is the permanents that changed control. Inniaz, the
    /// Gale Force.
    ///
    /// [`build::each_takes_from_right`]: crate::build::each_takes_from_right
    EachTakesFromRight { filter: Filter },
    /// "Each player hides at least one item, then all players reveal them simultaneously. Each
    /// player loses life equal to the number of items they revealed. The player who revealed the
    /// fewest items then loses half their life, rounded up." Each of `players` chooses a number
    /// of at least `least` in secret, in turn order from the active player ([CR 101.4]), and no
    /// one learns a number until all are chosen. The numbers are then revealed together, each of
    /// them loses that much life at once, and then each of them tied for the fewest loses half
    /// their life, rounded up. `players` is each player. Goblin Game.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    SecretNumbersKept { players: Players, least: u16 },
    /// "Each player chooses one of these controlled by the next player in that direction, then
    /// each gains control of the one they chose" ([`build::claim_from_next`]): to the left if
    /// `left`, else to the right, with the choices made in that direction from you. The outcome
    /// is the permanents that changed control. Order of Succession.
    ///
    /// [`build::claim_from_next`]: crate::build::claim_from_next
    ClaimFromNext { left: bool, among: Filter },
    /// "Each player chooses one of each of these types among permanents those players control"
    /// ([`build::each_chooses_by_type`]). `of` is read for each chooser, who is "that player" in
    /// it. The outcome is every permanent chosen. Grenzo's Rebuttal.
    ///
    /// [`build::each_chooses_by_type`]: crate::build::each_chooses_by_type
    EachChoosesByType {
        types: &'static [crate::Types],
        of: &'static Players,
    },
    /// "Each player may tap any number of untapped white creatures they control. For each
    /// creature tapped this way, that player chooses up to two Plains." Each of `players` in turn
    /// order taps any number of their untapped permanents that `tap` accepts, and then chooses
    /// up to `each` permanents for each one tapped, among every player's permanents that `among`
    /// accepts. Each choice is known to those after. The outcome is every permanent chosen by
    /// anyone, as [`Objects::Those`] to the next instruction. Raiding Party.
    ChooseAcrossPlayers {
        players: Players,
        tap: &'static Filter,
        each: u8,
        among: &'static Filter,
    },
}

mod types;
pub use types::{LeftRight, NumberRank, RevealCapped, RevealSelection};
