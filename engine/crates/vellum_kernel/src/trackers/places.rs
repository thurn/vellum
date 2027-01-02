//! Where the Trackers store keeps each count: the places a game's table assigns.
//!
//! A count ([`Count`]) of a span ([`Span::ThisTurn`] or [`Span::LastTurn`]) is kept only in a
//! game with a card that reads it, at a place the table numbers once as the game is made. The
//! first five kinds keep the place of their own index when the game's cards have their
//! capability, so a game that reads only those keeps the layout and the hash it always had;
//! every other count read takes the lowest place left. [`crate::Small`] has room for five
//! places ([`SMALL_PLACES`]): a write to any later place is [`crate::fixed::Full`], and the
//! game goes on in [`crate::Large`], which has a place for every pair ([`TALLY_PLACES`]).
//!
//! A rule change about the nth spell of a turn that its filter accepts ("the first creature
//! spell with flying you cast during each of your turns") has a place too, for how many such
//! spells each player cast this turn ([`Tallies::matching`]).
//!
//! Implements: none. Numbers the places of the per-turn counts that card abilities query.

mod history_filters;
mod state;

pub(crate) use history_filters::HistoryFilters;
use vellum_card::{Filter, Span, ZoneMoves};

use super::power_died::PowerPlaces;
use super::{AsCast, Count};
use crate::event::{EventKind, Listens};
use crate::memos::Met;
use crate::rule_changes::{RuleId, Rules};
use crate::table::Capability;
#[cfg(doc)]
use crate::{state::State, table::GameTable};
use vellum_card::CounterKind;
#[cfg(doc)]
use vellum_card::{Tally, trigger::CastNumber};

/// How many counts a game may read: one of each kind of this turn and one of it of last turn.
pub const TALLY_PLACES: usize = 2 * Count::ALL.len();

/// How many rule changes about the nth matching spell of a turn
/// ([`vellum_card::Governed::SpellCosts`], [`vellum_card::Governed::AlternativeCost`]) a game may have, each with a place for its count.
pub const MATCHING_PLACES: usize = 8;

/// How many different filters the triggers of a game may count matching spells by
/// ([`CastNumber::counts_matching`]), each with a place for its count.
pub const CAST_FILTER_PLACES: usize = 8;

/// How many different filters the cards of a game may count the permanents that entered the
/// battlefield by ([`Tally::EnteredMatching`]), each with a place for its count.
pub const ENTERED_FILTER_PLACES: usize = 8;

/// How many different kinds of move between zones the cards of a game may count
/// ([`Tally::ZoneMoves`]), each with a place for its count.
pub const MOVE_PLACES: usize = 8;

/// How many different filters the cards of a game may count the cards a player discarded by
/// ([`vellum_card::Trigger::first_discards`]), each with a place for its count.
pub const DISCARDED_FILTER_PLACES: usize = 4;

/// How many kinds of counter the cards of a game may count the removals of
/// ([`Tally::CountersRemoved`]), each with a place for its count.
pub const REMOVED_KIND_PLACES: usize = 4;

/// How many die results the cards of a game may ask whether a player rolled
/// ([`Tally::RolledValue`]), each with a place for its count.
pub const ROLLED_VALUE_PLACES: usize = 4;

/// How many different questions the cards of a game may ask about the number of permanents that did
/// something this turn, each permanent once ([`Tallies::met_counts`]), each with a place for its
/// count.
pub const MET_PLACES: usize = 4;

/// How many different filters the cards of a game may count the permanents a player sacrificed by
/// ([`Tally::SacrificedMatching`]), each with a place for its count.
pub const SACRIFICED_FILTER_PLACES: usize = 4;

/// How many places [`crate::Large`] keeps for each player: [`TALLY_PLACES`], and a place for the
/// matching spells of each rule change and of each trigger's filter that counts them, for the
/// matching permanents of each filter that counts those that entered or were sacrificed, for each kind
/// of move between zones that is counted, for each kind of counter whose
/// removals are counted, and for each question that counts permanents once each.
pub const LARGE_PLACES: usize = TALLY_PLACES
    + MATCHING_PLACES
    + CAST_FILTER_PLACES
    + ENTERED_FILTER_PLACES
    + MOVE_PLACES
    + REMOVED_KIND_PLACES
    + ROLLED_VALUE_PLACES
    + MET_PLACES
    + SACRIFICED_FILTER_PLACES
    + DISCARDED_FILTER_PLACES
    + super::GREATEST_CAST_PLACES
    + super::PAID_FROM_PLACES
    + super::CREATED_FILTER_PLACES
    + super::paid_from::PAYMENT_PLACES
    + 2 * super::POWER_DIED_FILTERS;

/// Every place fits a byte.
const _: () = assert!(LARGE_PLACES <= u8::MAX as usize);

/// `index` as a place, which every place below [`TALLY_PLACES`] fits.
#[allow(
    clippy::cast_possible_truncation,
    reason = "every place is below TALLY_PLACES, which fits a byte"
)]
const fn place(index: usize) -> u8 {
    index as u8
}

/// How many places [`crate::Small`] keeps for each player: the five counts it always had, in
/// the bytes of the store that were theirs.
pub const SMALL_PLACES: usize = 5;

/// The place of each count of each span a game keeps, and which places of this turn are
/// copied to which of last turn as the turn ends: a part of the game's table.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a separate question of the game's cards"
)]
pub struct Tallies {
    /// By [`pair`], the place of the count of the span, if a card of the game reads it.
    places: [Option<u8>; TALLY_PLACES],
    /// Each count read of last turn: its place of this turn, then its place of last turn.
    last_turn: Vec<(u8, u8)>,
    /// Whether any count is kept as the next turn begins ([`Tallies::carries`]).
    carries: bool,
    /// Each rule change about the nth spell its filter accepts that a player casts each turn,
    /// with the place of the count of those spells.
    matching: Vec<(RuleId, u8)>,
    /// Each filter of a trigger on the nth spell it accepts that a player casts each turn
    /// ([`CastNumber::counts_matching`]) or of a tally ([`Tally::SpellsCastMatching`]), with
    /// the place of the count of those spells.
    counted_casts: Vec<(Filter, u8)>,
    /// Each filter whose matching permanents a card counts as they enter the battlefield
    /// ([`Tally::EnteredMatching`]), with the place of their count.
    entered_matching: Vec<(&'static Filter, u8)>,
    /// Each kind of move between zones that a card counts ([`Tally::ZoneMoves`]), with the place
    /// of its count.
    moves: Vec<(ZoneMoves, u8)>,
    /// Each kind of counter whose removals from permanents a card counts
    /// ([`Tally::CountersRemoved`]), with the place of their count.
    removed: Vec<(CounterKind, u8)>,
    /// Each die result that a card asks whether a player rolled ([`Tally::RolledValue`]), with the
    /// place of the count of those dice.
    rolled: Vec<(i64, u8)>,
    /// Each question by which a card counts permanents, each once ([`Tallies::met_counts`]), with
    /// the place of their count.
    met_counts: Vec<(Met, u8)>,
    /// Each filter whose matching permanents a card counts as they are sacrificed
    /// ([`Tally::SacrificedMatching`]), with the place of their count.
    sacrificed: Vec<(&'static Filter, u8)>,
    /// Each filter whose matching cards are counted as a player discards them
    /// ([`Tallies::discarded_matching`]), with the place of their count.
    discarded: Vec<(Filter, u8)>,
    /// Each filter whose spells' greatest mana value a card reads, with its place.
    pub(super) greatest_casts: Vec<(&'static Filter, u8)>,
    pub(super) paid_from: Vec<(vellum_card::Subtype, u8)>,
    /// Each filter whose tokens a card counts as they are created, with the place of their count.
    pub(super) created: Vec<(&'static Filter, u8)>,
    /// Where each player's payment notes the marks of its mana ([`Tallies::payment_marks`]).
    pub(super) payment_marks: Option<u8>,
    /// Where each player's payment for an activated ability counts its mana
    /// ([`Tallies::activation_mana`]).
    pub(super) activation_mana: Option<u8>,
    /// Each filter the total power of whose creatures that died a card reads.
    pub(super) power_died: Vec<PowerPlaces>,
    /// Whether a static ability of the game reads a tally as its layer applies, so that a
    /// change in one marks the layer results stale ([`Tallies::in_layers`]).
    layers: bool,
    /// Whether the game keeps a count of the permanents of some type that entered the
    /// battlefield ([`Tallies::counts_entered`]).
    entered: bool,
    /// The filters of the spells the cards of the game ask whether a player cast this turn
    /// ([`Tallies::cast_filters`]).
    cast_filters: Vec<&'static Filter>,
    /// The filters of the attackers the cards of the game ask whether a player declared this
    /// turn ([`Tallies::attack_filters`]).
    attack_filters: Vec<&'static Filter>,
    /// The filters of the sources the cards of the game ask whether one dealt a player combat
    /// damage this turn ([`Tallies::damager_filters`]).
    damager_filters: Vec<&'static Filter>,
    /// Whether the kind after those of `damager_filters` is a source with a creature type that no
    /// card of the game names ([`Tallies::notes_unnamed_damager`]).
    unnamed_damager: bool,
    /// The filters of the permanents the cards of the game ask whether one entered this turn
    /// ([`Tallies::entry_filters`]).
    entry_filters: Vec<&'static Filter>,
    /// The filters of the permanents the cards of the game ask whether a player sacrificed
    /// this turn ([`Tallies::sacrifice_filters`]).
    sacrifice_filters: Vec<&'static Filter>,
    /// The filters of the creatures the cards of the game ask whether one crewed them this turn
    /// ([`Tallies::crewer_filters`]).
    crewer_filters: Vec<&'static Filter>,
    /// The filters of the permanents the cards of the game ask whether a player put a counter on
    /// this turn ([`Tallies::countered_filters`]).
    pub(super) countered_filters: Vec<&'static Filter>,
    /// What the cards of the game ask about the objects a permanent met this turn
    /// ([`Tallies::met`]).
    met: Vec<Met>,
    /// The cards that ask how often a player cycled a card with their name this game
    /// ([`Tallies::cycled`]).
    cycled: Vec<usize>,
    /// The cards that ask whether a player cast another spell with their name this game
    /// ([`Tallies::named_casts`]).
    named_casts: Vec<usize>,
    /// The names cards give the creatures that dealt a player combat damage this game
    /// ([`Tallies::combat_victims`]).
    combat_victims: Vec<&'static str>,
    /// Whether some card asks what left the battlefield or went to a graveyard this turn
    /// ([`Tallies::notes_departures`]).
    departures: bool,
    /// Whether some card asks whether another permanent entered ([`Tallies::ranks_entries`]).
    ranks_entries: bool,
    /// Whether some card asks whether a spell was the first of a kind
    /// ([`Tallies::asks_first_casts`]).
    first_casts: bool,
    /// Whether some card asks that without counting the spell it was
    /// ([`Tallies::ranks_casts`]).
    ranks_casts: bool,
    /// Whether some card asks whether a player cast another spell matching a filter
    /// ([`Tallies::asks_cast_another`]).
    cast_another: bool,
    /// What the cards of the game ask as their spells become cast
    /// ([`GameTable::asked_as_cast`]).
    pub(super) as_cast: Vec<AsCast>,
}

/// The index of `count` of `span` in [`Tallies::places`]: none for [`Span::ThisGame`], which
/// is kept apart, or for [`Span::SinceYourLastTurn`] and [`Span::LastOwnTurn`], which have counts of
/// their own ([`Count::CombatDamageSinceOwnTurn`], [`Count::of_own_last_turn`]).
#[inline]
const fn pair(count: Count, span: Span) -> Option<usize> {
    match span {
        Span::ThisTurn => Some(2 * count.index()),
        Span::LastTurn => Some(2 * count.index() + 1),
        Span::ThisGame | Span::SinceYourLastTurn | Span::LastOwnTurn => None,
    }
}

impl Tallies {
    /// No place for any count: a game none of whose cards read one.
    pub const NONE: Tallies = Tallies {
        places: [None; TALLY_PLACES],
        last_turn: Vec::new(),
        carries: false,
        matching: Vec::new(),
        counted_casts: Vec::new(),
        entered_matching: Vec::new(),
        moves: Vec::new(),
        removed: Vec::new(),
        rolled: Vec::new(),
        met_counts: Vec::new(),
        sacrificed: Vec::new(),
        discarded: Vec::new(),
        greatest_casts: Vec::new(),
        paid_from: Vec::new(),
        created: Vec::new(),
        payment_marks: None,
        activation_mana: None,
        power_died: Vec::new(),
        layers: false,
        entered: false,
        cast_filters: Vec::new(),
        attack_filters: Vec::new(),
        damager_filters: Vec::new(),
        unnamed_damager: false,
        entry_filters: Vec::new(),
        sacrifice_filters: Vec::new(),
        crewer_filters: Vec::new(),
        countered_filters: Vec::new(),
        met: Vec::new(),
        cycled: Vec::new(),
        named_casts: Vec::new(),
        combat_victims: Vec::new(),
        departures: false,
        ranks_entries: false,
        first_casts: false,
        ranks_casts: false,
        cast_another: false,
        as_cast: Vec::new(),
    };

    /// The places of a game whose cards have `can`'s capabilities and read the counts of
    /// `reads`. Reading a count of last turn reads it of this turn too, since last turn's is
    /// this turn's as the turn ended. `layers` says whether a static ability reads a tally as
    /// its layer applies, `history` is what the cards ask about earlier in the turn, and
    /// `matching`
    /// are the rule changes that count the spells their filters accept. `counted_casts` are the
    /// filters of the triggers and tallies that do, at most [`CAST_FILTER_PLACES`], and `entered` those of the
    /// permanents a card counts as they enter, at most [`ENTERED_FILTER_PLACES`].
    pub(crate) fn assign(
        can: impl Fn(Capability) -> bool,
        reads: &[(Count, Span)],
        layers: bool,
        history: HistoryFilters,
        matching: Rules,
        counted_casts: Vec<Filter>,
        entered: Vec<&'static Filter>,
    ) -> Tallies {
        let mut tallies = Tallies::NONE;
        let mut history = history;
        tallies.layers = layers;
        tallies.take_history(&mut history);
        for count in Count::ALL {
            if count.capability().is_some_and(&can) {
                tallies.places[2 * count.index()] = Some(place(count.index()));
            }
        }
        tallies.read(reads);
        if can(Capability::FirstTokensEachTurn) {
            tallies.read(&[(Count::TokensCreated, Span::ThisTurn)]);
        }
        if can(Capability::FirstFlipsEachTurn) {
            tallies.read(&[(Count::CoinsFlipped, Span::ThisTurn)]);
        }
        if can(Capability::FirstDrawsEachTurn) {
            tallies.read(&[
                (Count::WouldDraw, Span::ThisTurn),
                (Count::WouldDrawInStep, Span::ThisTurn),
            ]);
        }
        for rule in matching.iter() {
            let free = tallies
                .free()
                .expect("a place for each rule that counts spells");
            tallies.matching.push((rule, free));
        }
        for filter in counted_casts {
            let free = tallies
                .free()
                .expect("a place for each filter that counts spells");
            tallies.counted_casts.push((filter, free));
        }
        for filter in entered {
            let free = tallies
                .free()
                .expect("a place for each filter that counts permanents");
            tallies.entered_matching.push((filter, free));
            tallies.entered = true;
        }
        for counted in history.moves {
            let free = tallies
                .free()
                .expect("a place for each kind of move between zones that is counted");
            tallies.moves.push((counted, free));
            tallies.departures = true;
        }
        for kind in history.removed {
            let free = tallies
                .free()
                .expect("a place for each kind of counter whose removals are counted");
            tallies.removed.push((kind, free));
        }
        for value in history.rolled {
            let free = tallies
                .free()
                .expect("a place for each die result that is counted");
            tallies.rolled.push((value, free));
        }
        for met in history.met_counts {
            let free = tallies
                .free()
                .expect("a place for each question that counts permanents once each");
            tallies.met_counts.push((met, free));
        }
        for filter in history.sacrificed {
            let free = tallies
                .free()
                .expect("a place for each filter that counts sacrifices");
            tallies.sacrificed.push((filter, free));
            tallies.departures = true;
        }
        for filter in history.discarded {
            let free = tallies
                .free()
                .expect("a place for each filter that counts discards");
            tallies.discarded.push((filter, free));
        }
        tallies.place_greatest_casts(history.greatest_casts);
        tallies.place_paid_from(history.paid_from);
        tallies.place_created(history.created);
        tallies.place_payment_marks(history.payments);
        tallies.place_activation_mana(history.activation_mana);
        tallies.departures |= !history.power_died.is_empty();
        tallies.place_power_died(history.power_died);
        tallies
    }

    fn take_history(&mut self, history: &mut HistoryFilters) {
        self.cast_filters = std::mem::take(&mut history.cast);
        self.attack_filters = std::mem::take(&mut history.attack);
        self.damager_filters = std::mem::take(&mut history.damager);
        self.unnamed_damager = history.unnamed_damager;
        self.entry_filters = std::mem::take(&mut history.entry);
        self.sacrifice_filters = std::mem::take(&mut history.sacrifice);
        self.crewer_filters = std::mem::take(&mut history.crewer);
        self.countered_filters = std::mem::take(&mut history.countered);
        self.met = std::mem::take(&mut history.met);
        self.cycled = std::mem::take(&mut history.cycled);
        self.named_casts = std::mem::take(&mut history.named_casts);
        self.combat_victims = std::mem::take(&mut history.combat_victims);
        self.ranks_entries = history.ranks_entries;
        self.first_casts = history.first_casts;
        self.ranks_casts = history.ranks_casts;
        self.cast_another = history.cast_another;
        self.as_cast = std::mem::take(&mut history.as_cast);
    }

    /// The lowest place no count has.
    pub(super) fn free(&self) -> Option<u8> {
        (0..place(LARGE_PLACES))
            .find(|p| !self.places.contains(&Some(*p)) && !self.counts_matching(usize::from(*p)))
    }

    /// The place of the count of the spells `rule`'s filter accepts, if the game keeps it.
    #[inline]
    pub fn matching(&self, rule: RuleId) -> Option<u8> {
        self.matching
            .iter()
            .find_map(|&(counted, place)| (counted == rule).then_some(place))
    }

    /// Whether `place` counts the spells some rule change's or trigger's filter accepts, or the
    /// permanents or the moves between zones that a tally's filter does, or the counters
    /// removed that a tally's kind does, or the permanents sacrificed that a filter counts, or the
    /// permanents that did something once each.
    pub fn counts_matching(&self, place: usize) -> bool {
        (self.matching.iter().map(|&(_, at)| at))
            .chain(self.counted_casts.iter().map(|&(_, at)| at))
            .chain(self.entered_matching.iter().map(|&(_, at)| at))
            .chain(self.moves.iter().map(|&(_, at)| at))
            .chain(self.removed.iter().map(|&(_, at)| at))
            .chain(self.rolled.iter().map(|&(_, at)| at))
            .chain(self.met_counts.iter().map(|&(_, at)| at))
            .chain(self.sacrificed.iter().map(|&(_, at)| at))
            .chain(self.discarded.iter().map(|&(_, at)| at))
            .chain(self.greatest_casts.iter().map(|&(_, at)| at))
            .chain(self.paid_from.iter().map(|&(_, at)| at))
            .chain(self.created.iter().map(|&(_, at)| at))
            .chain(self.payment_marks)
            .chain(self.activation_mana)
            .chain(
                self.power_died
                    .iter()
                    .flat_map(|places| [places.above, places.below]),
            )
            .any(|at| usize::from(at) == place)
    }

    /// Keeps the counts of `reads` too, each at the lowest place left.
    fn read(&mut self, reads: &[(Count, Span)]) {
        for &(count, span) in reads {
            if span == Span::LastTurn {
                self.take(count, Span::ThisTurn);
            }
            self.take(count, span);
        }
        self.entered = [
            Count::LandsEntered,
            Count::CreaturesEntered,
            Count::ArtifactsEntered,
            Count::EnteredKinds,
            Count::FaceDownPlays,
            Count::NontokensPut,
        ]
        .iter()
        .any(|&count| self.place(count, Span::ThisTurn).is_some())
            || !self.entered_matching.is_empty()
            || self.met.contains(&Met::EnteredUnder);
        let counted = [
            Count::CreaturesDied,
            Count::Descended,
            Count::CreaturesExiled,
            Count::CreaturesLeft,
            Count::PermanentsSacrificed,
            Count::SacrificedTypes,
            Count::CardsPutIntoExile,
        ];
        self.departures = !self.sacrifice_filters.is_empty()
            || !self.moves.is_empty()
            || !self.sacrificed.is_empty()
            || (counted.iter()).any(|&count| self.place(count, Span::ThisTurn).is_some());
        self.last_turn.clear();
        for count in Count::ALL {
            if let (Some(this), Some(last)) = (
                self.place(count, Span::ThisTurn),
                self.place(count, Span::LastTurn),
            ) {
                self.last_turn.push((this, last));
            }
        }
        self.carries = !self.last_turn.is_empty()
            || self
                .place(Count::CombatDamageSinceOwnTurn, Span::ThisTurn)
                .is_some()
            || (Count::OWN_TURN.iter())
                .any(|&(_, kept)| self.place(kept, Span::ThisTurn).is_some());
    }

    /// The kinds of event that the game must raise for its counts, whether or not any card
    /// triggers on one: the acts of bending, and counters put on a permanent, for a card that asks
    /// for them later in the turn, a permanent becoming tapped, for a card that asks if it did before,
    /// and cycling, for a card that asks for it later in the turn or the game.
    pub(crate) fn listens(&self) -> Listens {
        let kept = |count| self.place(count, Span::ThisTurn).is_some();
        let mut listens = Listens::NONE;
        if kept(Count::Bends) {
            listens |= Listens::event(EventKind::Acted);
        }
        if kept(Count::CountersPut)
            || kept(Count::PlusOneCountersPut)
            || kept(Count::PlusOnePutOnCreatures)
            || kept(Count::PlusOnePutOnOwnCreatures)
            || kept(Count::CounteredKinds)
            || self.met.iter().any(|met| met.is_of_counters())
        {
            listens |= Listens::event(EventKind::CountersPut);
        }
        if !self.cycled.is_empty() || kept(Count::CardsCycled) {
            listens |= Listens::event(EventKind::Cycled);
        }
        if self.met.contains(&Met::BecameTapped) {
            listens |= Listens::event(EventKind::Tapped);
        }
        listens
    }

    /// Gives `count` of `span` the lowest place no other count has, unless it has one.
    fn take(&mut self, count: Count, span: Span) {
        let Some(at) = pair(count, span) else {
            return;
        };
        if self.places[at].is_some() {
            return;
        }
        self.places[at] = self.free();
    }

    /// The place of `count` of `span`, if the game keeps it.
    #[inline]
    pub const fn place(&self, count: Count, span: Span) -> Option<u8> {
        match pair(count, span) {
            Some(at) => self.places[at],
            None => None,
        }
    }

    /// The count and span kept at `place`, if any is.
    pub fn at(&self, place: usize) -> Option<(Count, Span)> {
        let place = u8::try_from(place).ok()?;
        let at = self.places.iter().position(|&p| p == Some(place))?;
        let span = if at % 2 == 0 {
            Span::ThisTurn
        } else {
            Span::LastTurn
        };
        Some((Count::ALL[at / 2], span))
    }

    /// Each count kept of last turn: its place of this turn, then its place of last turn.
    #[inline]
    pub fn last_turn_pairs(&self) -> &[(u8, u8)] {
        &self.last_turn
    }

    /// Whether any count is kept as the next turn begins: of last turn, or since each player's own
    /// last turn.
    #[inline]
    pub(crate) const fn carries(&self) -> bool {
        self.carries
    }

    /// Whether a static ability of the game reads a tally as its layer applies: "as long as
    /// you've committed a crime this turn" (Omenport Vigilante). A change in a tally then marks
    /// the layer results stale, as a change in a life total does while one is read.
    #[inline]
    pub const fn in_layers(&self) -> bool {
        self.layers
    }

    /// Whether a card of the game reads how many lands, creatures, artifacts or permanents a
    /// filter accepts entered the battlefield under a player's control this turn, or which
    /// kinds of permanent or which permanents did, so that each arrival is noted.
    #[inline]
    pub const fn counts_entered(&self) -> bool {
        self.entered
    }

    /// Each filter whose matching permanents a card counts as they enter the battlefield
    /// ([`Tally::EnteredMatching`]), with the place of their count
    /// ([`State::count_at`]).
    #[inline]
    pub fn entered_matching(&self) -> &[(&'static Filter, u8)] {
        &self.entered_matching
    }

    /// Each kind of move between zones that a card counts ([`Tally::ZoneMoves`]), with the place
    /// of its count ([`State::count_at`]).
    #[inline]
    pub fn moves(&self) -> &[(ZoneMoves, u8)] {
        &self.moves
    }

    /// The cards of the game that ask how often a player cycled a card with their name
    /// (`vellum_card`'s `Condition::CycledThisNameAtLeast`), by their place in the table. The
    /// place of one in this list finds its count ([`State::times_cycled`]).
    #[inline]
    pub(crate) fn cycled(&self) -> &[usize] {
        &self.cycled
    }

    /// The cards of the game that ask whether a player cast another spell with their name
    /// (`vellum_card`'s `Condition::CastAnotherOfThisName`), by their place in the table. The
    /// place of one in this list finds its count ([`State::named_casts`]).
    #[inline]
    pub(crate) fn named_casts(&self) -> &[usize] {
        &self.named_casts
    }

    /// The names that cards of the game give the creatures that dealt a player combat damage this
    /// game ([`Tally::CombatVictimsByName`]), each once. The place of one in this list finds its bit
    /// ([`State::combat_victim`]).
    #[inline]
    pub(crate) fn combat_victims(&self) -> &[&'static str] {
        &self.combat_victims
    }

    /// Each kind of counter whose removals from permanents a card counts
    /// ([`Tally::CountersRemoved`]), with the place of their count ([`State::count_at`]).
    #[inline]
    pub fn removed(&self) -> &[(CounterKind, u8)] {
        &self.removed
    }

    /// Whether a card of the game asks how many dice a player rolled this turn or whether one came
    /// up as some number, so that each die is counted ([`State::count_die`]).
    #[inline]
    pub const fn notes_dice(&self) -> bool {
        self.place(Count::DiceRolled, Span::ThisTurn).is_some() || !self.rolled.is_empty()
    }

    /// Each question by which a card counts the permanents that did something this turn, each once,
    /// with the place of their count ([`State::count_at`]): the sources that dealt a player combat
    /// damage ([`Met::DealtCombatDamage`]) and the creatures a player attacked with
    /// ([`Met::Attacked`]).
    #[inline]
    pub fn met_counts(&self) -> &[(Met, u8)] {
        &self.met_counts
    }

    /// Each filter whose matching cards are counted as a player discards them, with the place
    /// of their count ([`State::count_discarded`]).
    #[inline]
    pub fn discarded_matching(&self) -> &[(Filter, u8)] {
        &self.discarded
    }

    /// Each filter whose matching permanents a card counts as they are sacrificed
    /// ([`Tally::SacrificedMatching`]), with the place of their count ([`State::count_at`]).
    #[inline]
    pub fn sacrificed_matching(&self) -> &[(&'static Filter, u8)] {
        &self.sacrificed
    }

    /// The filters of the spells the cards of the game ask whether a player cast this turn
    /// (`vellum_card`'s `Condition::CastSpellThisTurn`), each once. A filter's position is its
    /// bit in [`Count::SpellKindsCast`].
    #[inline]
    pub fn cast_filters(&self) -> &[&'static Filter] {
        &self.cast_filters
    }

    /// The filters of the attackers the cards of the game ask whether a player declared this
    /// turn (`vellum_card`'s `Condition::AttackedWith`), each once. A filter's position is its
    /// bit in [`Count::AttackerKinds`].
    #[inline]
    pub fn attack_filters(&self) -> &[&'static Filter] {
        &self.attack_filters
    }

    /// The filters of the sources the cards of the game ask whether one dealt a player combat
    /// damage this turn (`vellum_card`'s `Condition::DealtCombatDamageBy` and
    /// `Condition::DealtCombatDamageWith`), each once. A filter's position is its bit in
    /// [`Count::CombatDamagerKinds`] and [`Count::CombatDamageDealtKinds`].
    #[inline]
    pub fn damager_filters(&self) -> &[&'static Filter] {
        &self.damager_filters
    }

    /// Whether the game also notes a source with a creature type that no card of the game names,
    /// which a player may choose for a spell with prowl and no filter finds. Its bit is the one
    /// after those of [`Tallies::damager_filters`].
    #[inline]
    pub fn notes_unnamed_damager(&self) -> bool {
        self.unnamed_damager
    }

    /// The filters of the permanents the cards of the game ask whether one entered under a
    /// player's control this turn (`vellum_card`'s `Condition::EnteredThisTurnUnder`) or last turn
    /// (`Condition::EnteredLastTurnUnder`), each once. A filter's position is its bit in [`Count::EnteredKinds`].
    #[inline]
    pub fn entry_filters(&self) -> &[&'static Filter] {
        &self.entry_filters
    }

    /// The filters of the permanents the cards of the game ask whether a player sacrificed
    /// this turn (`vellum_card`'s `Condition::SacrificedThisTurn`), each once. A filter's
    /// position is its bit in [`Count::SacrificedKinds`].
    #[inline]
    pub fn sacrifice_filters(&self) -> &[&'static Filter] {
        &self.sacrifice_filters
    }

    /// Whether a card of the game reads the creatures that died, were exiled or left, the permanents
    /// sacrificed, the objects put into graveyards or the times a player descended this turn, so
    /// that a move notes them.
    #[inline]
    pub const fn notes_departures(&self) -> bool {
        self.departures
    }

    /// The filters of the creatures the cards of the game ask whether one crewed them this turn
    /// (`vellum_card`'s `Condition::CrewedThisTurnBy`), each once. A filter's position is its
    /// bit in [`crate::Memo::CrewedByKinds`].
    #[inline]
    pub fn crewer_filters(&self) -> &[&'static Filter] {
        &self.crewer_filters
    }

    /// What the cards of the game ask about the objects that damaged a permanent this turn or
    /// were in a block with it, each once. A question's position is its number in
    /// [`crate::Memo::Met`].
    #[inline]
    pub fn met(&self) -> &[Met] {
        &self.met
    }

    /// Whether a card of the game asks whether another permanent entered, so that each
    /// permanent remembers which kinds it was the first to enter as.
    #[inline]
    pub const fn ranks_entries(&self) -> bool {
        self.ranks_entries
    }

    /// Whether a card of the game asks whether another permanent entered last turn, so that what
    /// each permanent was the first to enter as is kept for one turn more.
    #[inline]
    pub(crate) const fn ranks_last_entries(&self) -> bool {
        (self.place(Count::EnteredKindsAgain, Span::LastTurn)).is_some()
    }

    /// Whether a card of the game asks whether a spell was the first of a kind its caster cast
    /// this turn (`vellum_card`'s `Condition::FirstCastThisTurn`), so that each spell
    /// remembers which kinds it was.
    #[inline]
    pub const fn asks_first_casts(&self) -> bool {
        self.first_casts
    }

    /// Whether such a card leaves out the spell it was itself, so that a second spell of a
    /// kind is noted too and a permanent remembers which kinds its spell was the first of.
    #[inline]
    pub const fn ranks_casts(&self) -> bool {
        self.ranks_casts
    }

    /// Whether a card of the game asks whether a player cast another spell matching a filter
    /// ([`vellum_card::Condition::CastAnother`]), so that each spell remembers which counted
    /// filters accepted it as it became cast.
    #[inline]
    pub const fn asks_cast_another(&self) -> bool {
        self.cast_another
    }

    /// The bit for `filter` in the mask a spell keeps of which counted filters accepted it as it
    /// became cast ([`crate::State::count_cast_filters`]), or `0` if `filter` is not counted.
    pub fn cast_filter_bit(&self, filter: &Filter) -> u8 {
        (self.counted_casts.iter().enumerate())
            .find(|(_, (counted, _))| counted == filter)
            .map_or(0, |(bit, _)| 1 << bit)
    }
}
