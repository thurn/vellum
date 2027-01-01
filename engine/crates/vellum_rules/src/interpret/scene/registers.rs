//! What a resolution keeps between its instructions ([`Registers`]).
//!
//! Implements: none. Holds what the instructions of an effect record for later ones.

use vellum_card::ChosenKind;
use vellum_kernel::chosen::ChosenValue;

use super::{Known, Outcome, Sacrificed, Scene};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::interpret::run::choices::vote::{Ballot, VoteChoice};
use crate::layout::{Layout, PerPlayer, Table, TargetRow};
use crate::state::{
    AbilityTarget, ObjectRef, State, TARGETS, Target, TargetPlace, TargetPlaces, placed,
};

/// The cards that each player's search found.
pub(crate) type Finds<L> = Vec<(Seat, Bitboard<<L as Layout>::Slot>)>;

/// What "that many" stands for as a resolution carries out an instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ThatMany {
    /// What the instructions before it counted, which may be of nothing.
    Counted,
    /// The card's X, the total all players paid to join forces
    /// ([`vellum_card::ChoiceEffect::JoinMana`]).
    JoinedTotal,
}

/// Who puts the cards that an instruction moves onto the battlefield.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Putter {
    /// The player performing the instruction.
    Performer,
    /// Each card's owner ([`vellum_card::Effect::OwnersPut`]).
    Owners,
}

/// What a resolution keeps between its instructions.
#[derive(Clone, Debug)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each says independently what an instruction did or is doing"
)]
pub(crate) struct Registers<L: Layout> {
    /// The targets that were legal as the resolution began, by their places in the entry's
    /// list (see [CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)): "If the spell or
    /// ability specifies targets, it checks whether the targets are still legal" as it
    /// begins to resolve, and "Illegal targets, if any, won't be affected by parts of a
    /// resolving spell's effect for which they're illegal."
    pub(crate) legal: TargetPlaces<L>,
    /// The controller of each legal target that is an ability, by its place, read as the
    /// resolution began. An ability is no object, and one countered has left the stack, so this
    /// is what answers "its controller" for it (see CR 608.2h).
    pub(crate) ability_controllers: Vec<(TargetPlace, Seat)>,
    /// The targets an instruction set out to move, and what was known of each, by its
    /// place, as it did. One that is no longer where it was has moved; one the instruction
    /// could not move is read where it is.
    pub(crate) noted: TargetPlaces<L>,
    pub(crate) known: L::TargetRow<Known<L>, TARGETS>,
    pub(crate) outcome: Outcome<L>,
    /// The instruction right after the one being carried out in a sequence, if it puts what that
    /// one yields onto the battlefield. A choice reads it, to offer only what could go there.
    pub(crate) entering: Option<&'static vellum_card::PutOnto>,
    /// The result of the last single die this resolution rolled, which
    /// [`vellum_card::Amount::DieResult`] reads after later instructions have replaced the
    /// outcome.
    pub(crate) die_result: Option<i64>,
    /// What [`vellum_card::Condition::DealtDamageToPlayer`] reads.
    pub(crate) player_damaged: bool,
    /// Whether the last [`vellum_card::Effect::Unless`] had its cost paid
    /// ([`vellum_card::Stop::UnlessPaid`]).
    pub(crate) paid_instead: bool,
    /// What [`vellum_card::Condition::SearchedLibraryThisWay`] reads: a search of this
    /// resolution looked through a library.
    pub(crate) searched_library: bool,
    /// The players the last instruction to deal damage dealt any to
    /// ([`vellum_card::Players::DamagedThisWay`]).
    pub(crate) damaged_players: PlayerSet,
    /// The power the source had before the last instruction to modify it, in a game with a card
    /// that asks ([`vellum_card::Condition::PowerBecameThisWay`]).
    pub(crate) power_before: Option<L::Pt>,
    /// The excess damage the last damage instruction dealt to each permanent, in a game with a
    /// card that reads it ([`vellum_card::Amount::ExcessDamage`]).
    pub(crate) excess: Vec<(L::Slot, L::Count)>,
    /// How many counters the last distribution among targets put on each permanent that got any, in
    /// a game with a card that reads it ([`vellum_card::KeywordEffect::DelayForCountersPut`]).
    pub(crate) counters_put: Vec<(ObjectRef<L>, L::Count)>,
    /// The player an [`vellum_card::Effect::ForEachPlayer`] is being done for.
    pub(crate) that_player: Option<Seat>,
    /// The card of a spell whose cost is being found, which is read as gone from its library,
    /// hand, graveyard or exile (see [CR 601.2a](https://yawgatog.com/resources/magic-rules/#R6012a)):
    /// "a player first moves that card (or that copy of a card) from where it is to the stack."
    /// A check of whether it could be cast asks while it is still there.
    pub(crate) leaving: Option<L::Slot>,
    /// The object an [`vellum_card::Effect::ForEachObject`] is being done for
    /// ([`vellum_card::Objects::Each`]).
    pub(crate) each: Option<L::Slot>,
    /// Whether that object is read as one token where it is a stack of them ([`vellum_card::Amount::OfEach`]).
    pub(crate) each_is_one: bool,
    /// Whether that object is an attacking creature that a modification applies to, whose
    /// defending player is [`vellum_card::Players::DefendingPlayer`] (see CR 508.5).
    pub(crate) each_attacks: bool,
    /// Who puts the cards that enter the battlefield.
    pub(crate) putter: Putter,
    /// The objects the last instruction to move any set out to move, by the player who
    /// controlled each as it did ([`vellum_card::Amount::ThoseOf`], [`vellum_card::Players::ControllerOf`] of
    /// [`vellum_card::Objects::Those`], CR 608.2h). Under an [`vellum_card::Effect::ForEachPlayer`], what
    /// each player's turn at the instruction moved, together.
    pub(crate) controlled: PerPlayer<L, Bitboard<L::Slot>>,
    /// How many tokens each stack that an instruction of this resolution set out to move stood
    /// for, which its slot no longer says once it has left the battlefield.
    pub(crate) stacks_left: Vec<(L::Slot, u64)>,
    /// What [`vellum_card::Effect::ChooseValue`] chose, until the resolution ends.
    pub(crate) chosen: Option<ChosenValue<L>>,
    /// The land type this resolution chose ([`ChosenKind::LandType`]), kept though a basic land type
    /// was chosen after it, so that "each land of the first chosen type becomes the second chosen
    /// type" reads both.
    pub(crate) land_type: Option<ChosenValue<L>>,
    /// The number this resolution chose last, kept though a name was chosen too.
    pub(crate) number: Option<u8>,
    /// The capital letter this resolution chose last ([`vellum_card::ChoiceEffect::ChooseLetter`]).
    pub(crate) letter: Option<u8>,
    /// The total power and toughness of the permanents that the last choice of one for each player
    /// chose, as they were then ([`vellum_card::CopyChange::GroupPowerToughness`]).
    pub(crate) group_pt: Option<(i64, i64)>,
    /// The source of damage that [`vellum_card::ChoiceEffect::ChooseSource`] chose, if any.
    pub(crate) damage_source: Option<ObjectRef<L>>,
    /// The cards each player revealed here ([`vellum_card::Objects::RevealedBy`]), as the objects
    /// they were: a card that moves to another zone becomes a new object (see CR 400.7).
    pub(crate) revealed: Vec<(Seat, ObjectRef<L>)>,
    /// The card names each player chose here ([`vellum_card::Objects::RevealedAsNamed`]),
    /// kept in a game with a card that reads what was revealed.
    pub(crate) named: Vec<(Seat, ChosenValue<L>)>,
    /// The cards the last [`vellum_card::Effect::LookAt`] showed, until the resolution ends
    /// ([`vellum_card::Taken::ChooseLooked`]), as the objects they were: a shuffle makes them new
    /// ones (see CR 701.20d).
    pub(crate) looked: Vec<ObjectRef<L>>,
    /// The objects the last random choice picked, as slots. The player who holds one did not
    /// choose it, so revealing it shows it to them too (see CR 701.20a).
    pub(crate) at_random: Bitboard<L::Slot>,
    /// What earlier votes of one [`vellum_card::ChoiceEffect::ForEachVote`] chose, so that the choice
    /// of a later vote tells each of them from the tokens it is identical to: choosing the same one
    /// again affects one object, and choosing another affects two.
    pub(crate) chosen_for_votes: Bitboard<L::Slot>,
    /// What the last instruction to sacrifice anything sacrificed, until the resolution ends:
    /// kept in a game with a card that reads it.
    pub(crate) sacrificed: Option<Box<Sacrificed<L>>>,
    /// Each card spliced onto a target spell that an instruction moved off the stack, with that
    /// target's place, kept in a game with a card that reads it
    /// ([`vellum_card::Filter::SameNameAsSplicedOnto`]).
    pub(crate) spliced: Vec<(TargetPlace, L::Card)>,
    /// The players the last instruction to sacrifice permanents of their choice found nothing for
    /// ([`vellum_card::Players::Unable`]).
    pub(crate) unable: PlayerSet,
    /// The players the last [`vellum_card::Effect::EachMayPay`] asked who did not pay
    /// ([`vellum_card::Players::Unpaid`]).
    pub(crate) unpaid: PlayerSet,
    /// The players who revealed the highest of the numbers chosen in secret
    /// ([`vellum_card::NumberRank::Highest`]).
    pub(crate) highest_number: PlayerSet,
    /// The players who revealed any but the lowest of them
    /// ([`vellum_card::NumberRank::NotLowest`]).
    pub(crate) not_lowest_number: PlayerSet,
    /// The players who chose the first of two words in secret
    /// ([`vellum_card::NumberRank::ChoseFirst`]).
    pub(crate) chose_first: PlayerSet,
    /// The players with each answer to the last [`vellum_card::ChoiceEffect::CollectOptions`], by the
    /// answer's place ([`vellum_card::NumberRank::Chose`]).
    pub(crate) collected: [PlayerSet; vellum_card::ChoiceEffect::MOST_COLLECTED],
    /// The players tied for the highest result of the last group of dice
    /// ([`vellum_card::Players::HighestRollers`]).
    pub(crate) highest_rollers: PlayerSet,
    /// What the last group of dice came to ([`vellum_card::ChoiceEffect::ResultTable`]).
    pub(crate) rolled: u32,
    /// The final results of the roll whose instructions are being carried out
    /// ([`vellum_card::Amount::DistinctDieResults`], [`vellum_card::Condition::RolledDoubles`]).
    pub(crate) die_group: DieGroup,
    /// The two results of the last group of dice, the highest first, where one player rolled it and
    /// it has exactly two ([`vellum_card::ChoiceEffect::AssignPair`]).
    pub(crate) rolled_pair: Option<[u8; 2]>,
    /// The cards the destroy instructions of this resolution have put into a graveyard
    /// ([`vellum_card::Objects::DestroyedBySpell`]), kept in a game with a card that reads them.
    pub(crate) destroyed: Bitboard<L::Slot>,
    /// The pre-move references of the permanents destroyed by this resolution, for reading their
    /// last-known battlefield characteristics (see CR 608.2h). Empty unless `ReadsDestroyed`.
    /// Each comes with how many permanents it stood for, as a stack of tokens is several.
    pub(crate) destroyed_refs: Vec<(ObjectRef<L>, u64)>,
    /// How many permanents the destroy instructions of this resolution destroyed, each token of a
    /// stack counted ([`vellum_card::Amount::DestroyedThisWay`]). Zero unless `ReadsDestroyed`.
    pub(crate) destroyed_count: i64,
    /// The counters this resolution has put on permanents
    /// ([`vellum_card::Amount::CountersPutThisWay`]).
    pub(crate) counters_put_this_way: i64,
    /// For each permanent the destroy instructions of this resolution destroyed, the player who
    /// controlled it as it left and how many it stood for, read by
    /// [`vellum_card::ChoiceEffect::RevealForDestroyed`]. Empty unless `ReadsDestroyed`.
    pub(crate) destroyed_by: Vec<(vellum_card::Seat, u64)>,
    /// The permanents whose abilities the last counter instruction countered
    /// ([`vellum_card::Objects::CounteredSources`]).
    pub(crate) countered_sources: Bitboard<L::Slot>,
    /// The permanents whose abilities it tried to counter
    /// ([`vellum_card::Objects::SourcesToCounter`]).
    pub(crate) sources_to_counter: Bitboard<L::Slot>,
    /// What the instructions to tap of this resolution tapped ([`vellum_card::Objects::Tapped`]), kept in a
    /// game with a card that reads it.
    pub(crate) tapped: Vec<ObjectRef<L>>,
    /// The tokens the instructions to create tokens of this resolution created
    /// ([`vellum_card::Objects::CreatedThisWay`]), kept in a game with a card that reads it.
    pub(crate) created: Vec<ObjectRef<L>>,
    /// What the last instruction to mill milled, as each card arrived ([`vellum_card::Objects::Milled`]),
    /// kept in a game with a card that reads it.
    pub(crate) milled: Vec<ObjectRef<L>>,
    /// What the last instruction to discard discarded, as each card arrived
    /// ([`vellum_card::Objects::Discarded`]), with the player who discarded it
    /// ([`vellum_card::Objects::DiscardedBy`]), kept in a game with a card that reads it.
    pub(crate) discarded: Vec<(Seat, ObjectRef<L>)>,
    /// What each exile instruction of this resolution exiled, with the player it was exiled for
    /// ([`vellum_card::Objects::MovedForPlayer`]), kept in a game with a card that reads it.
    pub(crate) moved_for: Vec<(Seat, ObjectRef<L>)>,
    /// Discards revealed into a library retain characteristics but cannot be selected there.
    pub(crate) revealed_discards: Vec<(Seat, super::Copiable<L>)>,
    /// What [`vellum_card::Effect::WithSavedCount`] found, while its body is carried out.
    pub(crate) saved_count: Option<i64>,
    /// How many votes each option got, while what a [`vellum_card::ChoiceEffect::Vote`] does with
    /// them is carried out ([`vellum_card::Amount::Votes`]).
    pub(crate) votes: [u8; vellum_card::ChoiceEffect::MOST_VOTE_OPTIONS],
    /// The completed ballot of the enclosing vote instruction, kept immutable through nested
    /// effects (`Objects::VoteLeaders`). Boxed so resolutions without votes carry a null pointer.
    pub(crate) ballot: Option<Box<Ballot<L>>>,
    /// What the instructions to exile of this resolution exiled
    /// ([`vellum_card::Objects::ExiledThisWay`]), kept in a game with a card that reads it.
    pub(crate) exiled: Vec<ObjectRef<L>>,
    /// The pre-move references of the permanents this resolution exiled, for
    /// [`vellum_card::Condition::ExiledMatching`] and [`vellum_card::Amount::PowerExiledMatching`],
    /// each with how many permanents it stood for. Empty unless `ReadsDestroyed`.
    pub(crate) exiled_permanents: Vec<(ObjectRef<L>, u64)>,
    /// What the library-to-graveyard instructions of this resolution put into a graveyard
    /// ([`vellum_card::Objects::PutIntoGraveyardThisWay`]), kept in a game with a card that reads it.
    pub(crate) put_into_graveyard: Vec<ObjectRef<L>>,
    /// How many counters the last payment of any number of them paid
    /// ([`vellum_card::PaidAmount::CountersPaid`]).
    pub(crate) counters_paid: L::Count,
    /// The X its payer chose for the last payment of a cost with {X} in it, which
    /// [`vellum_card::Amount::X`] reads from then on. None until such a payment.
    pub(crate) paid_x: Option<L::Count>,
    /// How many cards the last instruction to surveil left on top of a library
    /// ([`vellum_card::Amount::KeptOnTop`]).
    pub(crate) kept_on_top: L::Count,
    /// How many creatures were chosen before the one a
    /// [`vellum_card::ChoiceEffect::ModifyInChosenOrder`] is being done for
    /// ([`vellum_card::Amount::ChosenBefore`]).
    pub(crate) chosen_before: L::Count,
    /// What the last choice of "any number of" objects took, in the order the player chose them
    /// ([`vellum_card::Effect::ChooseCards`] with a [`vellum_card::PickLimit`]), for an instruction that acts on one
    /// after another. Empty until such a choice.
    pub(crate) picked: Vec<L::Slot>,
    /// The counters on the ability's source as an instruction took it out of exile, in a game with
    /// an ability that a card has there ([`vellum_card::KeywordEffect::GainInExile`]). Boxed, so
    /// that a resolution without one carries a null pointer.
    pub(crate) source_counters: Option<Box<vellum_kernel::counters::CountersHeld<L>>>,
    /// What each player in turn chose from a shared graveyard to move, until the move: each
    /// card then enters under the control of the player who chose it.
    pub(crate) shared_picks: Vec<(Seat, Bitboard<L::Slot>)>,
    /// While each player in turn searches for cards that all enter the battlefield together, whose
    /// search found which. Boxed, so that a resolution without one carries a null pointer.
    pub(crate) found_together: Option<Box<Finds<L>>>,
    /// What "that many" stands for in the instruction being carried out.
    pub(crate) that_many: ThatMany,
    /// How many hand cards and permanents each player owned in the last
    /// [`vellum_card::Effect::ShuffleTogether`] of this resolution
    /// ([`vellum_card::Amount::ShuffledFor`]).
    pub(crate) shuffled_for: PerPlayer<L, L::Count>,
    /// How many cards each player has discarded in this resolution
    /// ([`vellum_card::Amount::DiscardedThisWayBy`]), kept in a game with a card that reads it.
    pub(crate) discard_counts: PerPlayer<L, L::Count>,
    /// How much life each player has paid to the last [`vellum_card::PlayersEffect::PayLifeInTurns`]
    /// of this resolution ([`vellum_card::Amount::LifePaidThisWayBy`]). Boxed, so that a
    /// resolution without one carries a null pointer.
    pub(crate) life_paid: Option<Box<PerPlayer<L, L::Count>>>,
    /// The same of mana and [`vellum_card::PlayersEffect::PayManaInTurns`]
    /// ([`vellum_card::Amount::ManaPaidThisWayBy`]).
    pub(crate) mana_paid: Option<Box<PerPlayer<L, L::Count>>>,
    /// Whether [`vellum_card::Effect::RollAgain`] executed in the current die-roll row (see CR 706.3c).
    pub(crate) roll_again: bool,
}

/// What the results one roll retained say together (see CR 706.6: an ignored roll "is considered
/// to have never happened").
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DieGroup {
    /// How many results were retained.
    pub(crate) results: u32,
    /// How many different values are among them.
    pub(crate) distinct: u32,
}

impl DieGroup {
    /// The group of these final results, which modifiers may have put past the die's faces (see
    /// CR 706.2).
    pub(crate) fn of(mut results: Vec<i64>) -> DieGroup {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let retained = count(results.len());
        vellum_kernel::sorting::sort(&mut results);
        results.dedup();
        DieGroup {
            results: retained,
            distinct: count(results.len()),
        }
    }
}

impl<L: Layout> Default for Registers<L> {
    fn default() -> Self {
        Registers {
            legal: TargetPlaces::default(),
            ability_controllers: Vec::new(),
            noted: TargetPlaces::default(),
            known: L::TargetRow::empty(),
            outcome: Outcome::default(),
            entering: None,
            die_result: None,
            player_damaged: false,
            paid_instead: false,
            searched_library: false,
            damaged_players: PlayerSet::NOBODY,
            power_before: None,
            excess: Vec::new(),
            counters_put: Vec::new(),
            that_player: None,
            leaving: None,
            looked: Vec::new(),
            at_random: Bitboard::EMPTY,
            chosen_for_votes: Bitboard::EMPTY,
            each: None,
            each_is_one: false,
            each_attacks: false,
            putter: Putter::Performer,
            controlled: Table::filled(Bitboard::EMPTY),
            stacks_left: Vec::new(),
            chosen: None,
            land_type: None,
            number: None,
            letter: None,
            group_pt: None,
            damage_source: None,
            revealed: Vec::new(),
            named: Vec::new(),
            spliced: Vec::new(),
            sacrificed: None,
            unable: PlayerSet::NOBODY,
            unpaid: PlayerSet::NOBODY,
            highest_number: PlayerSet::NOBODY,
            not_lowest_number: PlayerSet::NOBODY,
            chose_first: PlayerSet::NOBODY,
            collected: [PlayerSet::NOBODY; vellum_card::ChoiceEffect::MOST_COLLECTED],
            highest_rollers: PlayerSet::NOBODY,
            rolled: 0,
            die_group: DieGroup::default(),
            rolled_pair: None,
            destroyed: Bitboard::EMPTY,
            destroyed_refs: Vec::new(),
            destroyed_count: 0,
            counters_put_this_way: 0,
            destroyed_by: Vec::new(),
            countered_sources: Bitboard::EMPTY,
            sources_to_counter: Bitboard::EMPTY,
            tapped: Vec::new(),
            created: Vec::new(),
            milled: Vec::new(),
            discarded: Vec::new(),
            moved_for: Vec::new(),
            revealed_discards: Vec::new(),
            saved_count: None,
            votes: [0; vellum_card::ChoiceEffect::MOST_VOTE_OPTIONS],
            ballot: None,
            exiled: Vec::new(),
            exiled_permanents: Vec::new(),
            put_into_graveyard: Vec::new(),
            counters_paid: L::Count::from(0_u8),
            paid_x: None,
            kept_on_top: L::Count::from(0_u8),
            chosen_before: L::Count::from(0_u8),
            picked: Vec::new(),
            source_counters: None,
            shared_picks: Vec::new(),
            found_together: None,
            that_many: ThatMany::Counted,
            shuffled_for: Table::filled(L::Count::from(0_u8)),
            discard_counts: Table::filled(L::Count::from(0_u8)),
            life_paid: None,
            mana_paid: None,
            roll_again: false,
        }
    }
}

impl<L: Layout> Scene<'_, L> {
    /// All object options tied for the highest positive total in the enclosing ballot, once each,
    /// resolved by stable identity (see CR 400.7).
    pub(super) fn vote_leaders(&self) -> Bitboard<L::Slot> {
        self.registers
            .ballot
            .as_deref()
            .map_or(Bitboard::EMPTY, |ballot| self.still_there(&ballot.leaders))
    }

    /// How many votes of the enclosing ballot went to the object or the player that the
    /// instruction is carried out for ([`vellum_card::Amount::VotesReceived`]). A ballot is for
    /// objects or for players, so only one of the two has votes.
    pub(super) fn votes_received(&self) -> i64 {
        let Some(ballot) = self.registers.ballot.as_deref() else {
            return 0;
        };
        let object = self.registers.each.map(|slot| self.s.object_ref(slot));
        let received = (ballot.votes.iter()).filter(|vote| match vote.choice {
            VoteChoice::Object(voted) => Some(voted) == object,
            VoteChoice::Player(voted) => Some(voted) == self.registers.that_player,
            VoteChoice::Option(_) => false,
        });
        i64::try_from(received.count()).unwrap_or(i64::MAX)
    }

    /// The players who received no vote of the enclosing ballot
    /// ([`vellum_card::NumberRank::NoVotes`]).
    pub(super) fn without_votes(&self) -> PlayerSet {
        let mut left = self.s.players();
        for vote in self
            .registers
            .ballot
            .iter()
            .flat_map(|ballot| &ballot.votes)
        {
            if let VoteChoice::Player(voted) = vote.choice {
                left = left.without(voted);
            }
        }
        left
    }
}

impl<L: Layout> Registers<L> {
    /// Count of hand cards and permanents `who` owned in the last `ShuffleTogether`.
    pub(crate) fn shuffled_for(&self, who: PlayerSet) -> i64 {
        total_of::<L>(&self.shuffled_for, who)
    }

    /// Count of cards `who` discarded in this resolution.
    pub(crate) fn discard_count(&self, who: PlayerSet) -> i64 {
        total_of::<L>(&self.discard_counts, who)
    }

    /// The life `who` paid in turns in this resolution.
    pub(crate) fn life_paid(&self, who: PlayerSet) -> i64 {
        (self.life_paid.as_ref()).map_or(0, |paid| total_of::<L>(paid, who))
    }

    /// The mana `who` paid in turns in this resolution.
    pub(crate) fn mana_paid(&self, who: PlayerSet) -> i64 {
        (self.mana_paid.as_ref()).map_or(0, |paid| total_of::<L>(paid, who))
    }

    /// Keeps cards among `destroyed` in a graveyard and pre-move refs that left (see CR 608.2h), and
    /// counts the latter: each of `refs` comes with how many permanents it stood for.
    pub(crate) fn keep_destroyed(
        &mut self,
        s: &crate::state::State<L>,
        destroyed: Bitboard<L::Slot>,
        refs: &[(ObjectRef<L>, u64)],
    ) {
        self.destroyed |= destroyed.filter(|slot| {
            let object = s.object(slot);
            object.zone() == crate::state::Zone::Graveyard && !object.is_token()
        });
        for &(object, tokens) in refs {
            if !s.is_current(object) {
                if let Some(row) = s.last_known(object) {
                    self.destroyed_by.push((row.derived.controller, tokens));
                }
                self.destroyed_refs.push((object, tokens));
                let tokens = i64::try_from(tokens).unwrap_or(i64::MAX);
                self.destroyed_count = self.destroyed_count.saturating_add(tokens);
            }
        }
    }
}

impl<L: Layout> crate::interpret::run::Run<'_, '_, L> {
    /// Adds to the counters this resolution has put on permanents.
    pub(crate) fn add_counters_this_way(&mut self, put: u64) {
        let so_far = &mut self.registers.counters_put_this_way;
        *so_far = so_far.saturating_add(i64::try_from(put).unwrap_or(i64::MAX));
    }
}

/// The sum of `counts` over the players of `who`.
fn total_of<L: Layout>(counts: &PerPlayer<L, L::Count>, who: PlayerSet) -> i64 {
    who.in_seat_order().fold(0i64, |acc, player| {
        acc.saturating_add(vellum_kernel::Number::to_i64(counts[player.index()]))
    })
}

impl<L: Layout> Registers<L> {
    /// Keeps `value` as what this resolution chose. A number is also kept apart, so that "a
    /// card name and a number" keeps both, and so is a land type.
    pub(crate) fn keep_chosen(&mut self, value: ChosenValue<L>) {
        if let ChosenValue::Number(number) = value {
            self.number = Some(number);
            if (self.chosen).is_some_and(|kept| kept.kind() == ChosenKind::CardName) {
                return;
            }
        }
        if value.kind() == ChosenKind::LandType {
            self.land_type = Some(value);
        }
        self.chosen = Some(value);
    }
}

/// [`Registers::ability_controllers`] for the `legal` ones of `targets`.
///
/// See CR 608.2h: "if it’s no longer in that zone ... the effect uses the object’s last known
/// information."
pub(crate) fn ability_controllers<L: Layout>(
    s: &State<L>,
    targets: &[Target<L>],
    legal: &TargetPlaces<L>,
) -> Vec<(TargetPlace, Seat)> {
    placed(targets)
        .filter(|&(place, _)| legal.contains(place))
        .filter_map(|(place, target)| {
            let Some(AbilityTarget::At(at)) = target.as_ability() else {
                return None;
            };
            Some((place, s.stack().get(at)?.controller()))
        })
        .collect()
}
