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
    /// [Rules](super::choice_rules#choosesecretly).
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
    /// [Rules](super::choice_rules#chooseownedfrom).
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
    /// [Rules](super::choice_rules#createoneof).
    CreateOneOf { tokens: &'static [&'static CardDef] },
    /// [Rules](super::choice_rules#oneofby).
    OneOfBy {
        player: Players,
        effects: &'static [super::Effect],
        villainous: bool,
    },
    /// [Rules](super::choice_rules#modifyoneof).
    ModifyOneOf {
        objects: Objects,
        duration: Duration,
        options: &'static [&'static [Modification]],
    },
    /// [Rules](super::choice_rules#returneitherface).
    ReturnEitherFace(Objects),
    /// [Rules](super::choice_rules#returnoneof).
    ReturnOneOf { player: Players, among: Objects },
    /// [Rules](super::choice_rules#returnbypermanenttype).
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
    /// [Rules](super::choice_rules#separatepermanentsrandom).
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
    /// [Rules](super::choice_rules#choosewithmostlife).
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
    /// [Rules](super::choice_rules#separateobjects).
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
    /// [Rules](super::choice_rules#chooselandornonlandrevealuntil).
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
    /// [Rules](super::choice_rules#choosecolors).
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
    /// [Rules](super::choice_rules#keepingraveyardexilerest).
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
    /// [Rules](super::choice_rules#sacrificebyfilters).
    SacrificeByFilters {
        players: Players,
        filters: &'static [Filter],
    },
    /// [Rules](super::choice_rules#payitsmanacostorsacrifice).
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
    /// [Rules](super::choice_rules#dealdivideddamage).
    DealDividedDamage {
        from: Objects,
        among: Objects,
        chooser: Players,
        amount: Amount,
    },
    /// [Rules](super::choice_rules#dealdamagetocreatureorplayer).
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
    /// [Rules](super::choice_rules#eachplayerchoosesoneofeach).
    EachPlayerChoosesOneOfEach {
        players: Players,
        zone: Zone,
        among: &'static [Filter],
        prompt: Prompt,
    },
    /// [Rules](super::choice_rules#separateeachchosenbyopponent).
    SeparateEachChosenByOpponent { among: Filter },
    /// [Rules](super::choice_rules#namecardopponentguessesinhand).
    NameCardOpponentGuessesInHand { guesser: Players },
    /// [Rules](super::choice_rules#flipuntillossorstop).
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
    /// [Rules](super::choice_rules#bidlifebetween).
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
    /// [Rules](super::choice_rules#redistributelifetotals).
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
    /// [Rules](super::choice_rules#exchangechosencontrol).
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
    /// [Rules](super::choice_rules#eachmaychoosepermanent).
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
    /// [Rules](super::choice_rules#placesticker).
    PlaceSticker {
        player: Players,
        on: Objects,
        spec: &'static crate::StickerSpec,
        then: &'static [super::Effect],
    },
    /// "Choose a letter. [`then`]": the controller chooses one of A to Z, which `then` reads with
    /// [`crate::NameMetric::BeginsChosen`].
    ChooseLetter(&'static [super::Effect]),
    /// [Rules](super::choice_rules#withopponent).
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
    /// [Rules](super::choice_rules#eachtakesfromright).
    EachTakesFromRight { filter: Filter },
    /// [Rules](super::choice_rules#secretnumberskept).
    SecretNumbersKept { players: Players, least: u16 },
    /// [Rules](super::choice_rules#claimfromnext).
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
    /// [Rules](super::choice_rules#chooseacrossplayers).
    ChooseAcrossPlayers {
        players: Players,
        tap: &'static Filter,
        each: u8,
        among: &'static Filter,
    },
    /// "Choose a player who cast one or more [spells] this turn. [This] deals damage to that player
    /// equal to half the damage dealt by one of those spells this turn, rounded down": its controller
    /// chooses the player and then one of that player's spells, both as it resolves (see
    /// [CR 608.2d]), so nothing is a target. The filter is read of each spell as it is cast. A
    /// spell counts with the damage it dealt to every player and permanent, also once it has left the
    /// stack, and one that was countered or dealt none is there to choose with 0. A copy that wasn't
    /// cast is none of them (see CR 707.10). If no player cast one, nothing happens
    /// ([`build::deal_half_of_spells_damage`]). Backdraft.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [`build::deal_half_of_spells_damage`]: crate::build::deal_half_of_spells_damage
    DealHalfOfSpellsDamage { spells: &'static Filter },
}

mod types;
pub use types::{LeftRight, NumberRank, RevealCapped, RevealSelection};
