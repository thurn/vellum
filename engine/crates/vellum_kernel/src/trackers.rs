//! The Trackers store: what happened this turn that a card of the game reads.
//!
//! A tracker is noted by the rules as the thing happens ([`State::track`]) and read later
//! in the same turn ([`State::tracked`]). It is no memo: a memo is written once and lasts
//! as long as its object, where the turn resets a tracker whole. And it is kept only in a
//! game with a card that reads it. Each kind names its [`Capability`], which
//! [`GameTable::new`] finds once from the game's cards, so in every other game the write is
//! one AND of the table's capabilities and the store stays empty.
//!
//! The store has two shapes: the kinds keyed by permanent ([`Tracker`]), each a set of slots
//! of this turn, and the kinds kept for each player ([`Count`]), each a `u8` per player in
//! [`Small`]. A count is kept of this turn or of last turn at a place the game's table
//! assigns ([`places`]), and only where a card of the game reads it: the table's place is
//! the gate, as a capability is for a tracker.
//!
//! Implements: none. Stores per-turn activity that card abilities query.

use std::hash::{Hash, Hasher};

use vellum_card::{Colors, Span, Types};

use crate::bitboard::Bitboard;
use crate::fit::{Misfit, fits_number};
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::invariants::{At, Violation, check};
use crate::layout::{Layout, Number, Small, Table};
use crate::observation::Observation;
use crate::player_set::PlayerSet;
use crate::reference::Permanent;
use crate::relayout::{Relayout, bits, number, per_player};
use crate::rule_changes::RuleId;
use crate::seating::Seating as _;
use crate::state::{State, Zone};
use crate::static_ability::Inputs;
use crate::store::{Duration, Ended, Store};
use crate::table::{Capability, GameTable};

mod as_cast;
mod counted_once;
mod countered;
mod created;
mod cycles;
mod greatest_cast;
mod greatest_damage;
mod history;
mod kinds;
mod paid_from;
mod places;
mod power_died;
mod tally;
mod this_combat;

pub(crate) use as_cast::AsCast;
pub use as_cast::AskedAsCast;
pub use created::CREATED_FILTER_PLACES;
pub use greatest_cast::GREATEST_CAST_PLACES;
pub(crate) use history::MOST_KINDS;
pub use kinds::{Count, GameFlag, Tracker, TurnFlag};
pub use paid_from::PAID_FROM_PLACES;
pub(crate) use places::HistoryFilters;
pub use places::{
    CAST_FILTER_PLACES, DISCARDED_FILTER_PLACES, ENTERED_FILTER_PLACES, LARGE_PLACES,
    MATCHING_PLACES, MET_PLACES, MOVE_PLACES, REMOVED_KIND_PLACES, ROLLED_VALUE_PLACES,
    SACRIFICED_FILTER_PLACES, SMALL_PLACES, TALLY_PLACES, Tallies,
};
pub use power_died::POWER_DIED_FILTERS;

/// The Trackers store: for each kind keyed by permanent, the permanents it is noted of; for
/// each player, their counts, their flags of the turn, and the colors of the
/// spells they cast this turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trackers<L: Layout = Small> {
    sets: [Bitboard<L::Slot>; Tracker::ALL.len()],
    /// Each player's counts, at the places the game's table assigns ([`places`]).
    counts: L::PerPlayer<L::TallyPlaces>,
    /// Each player's [`TurnFlag`]s, one bit each. The turn clears them.
    turn_flags: L::PerPlayer<u16>,
    /// Each player's spell count for the entire game.
    game_spells_cast: L::PerPlayer<L::Count>,
    /// How often each player cycled, and cast, each card that a card of the game asks that about,
    /// and the names of the creatures that dealt them combat damage, for the entire game
    /// ([`cycles`]).
    game_names: L::PerPlayer<L::Count>,
    /// The colors of the spells each player cast this turn, kept in a game with
    /// [`Capability::SpellColorsCast`]. The turn clears them.
    colors_cast: L::PerPlayer<Colors>,
    /// The card types of the noncreature spells each player cast this turn, kept in a game with
    /// [`Capability::NoncreatureSpellTypesCast`]. The turn clears them.
    noncreature_types_cast: L::PerPlayer<Types>,
    /// Each player's life total as the turn began, kept in a game with
    /// [`Capability::BeganLife`].
    began_life: L::PerPlayer<L::Life>,
    /// The untapped lands each player controlled as the turn began, kept in a game with
    /// [`Capability::BeganUntappedLands`].
    began_untapped_lands: L::PerPlayer<L::Count>,
}

/// Hashes the original two sets, and includes the original three counts, later counts and
/// attack history when present so states from games without those facts keep their saved
/// hashes. A count is hashed by its place, with no table: a game that reads only the first
/// five counts keeps them at the places of their own index, so its states hash as before.
impl<L: Layout> Hash for Trackers<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.sets[..2].hash(h);
        if self
            .counts
            .iter()
            .flat_map(|c| &c.as_ref()[..3])
            .any(|&n| n > L::Count::ZERO)
        {
            // What an array of each player's first three counts fed.
            self.counts.as_slice().len().hash(h);
            for c in self.counts.iter() {
                let c = c.as_ref();
                [c[0], c[1], c[2]].hash(h);
            }
        }
        let places = self.counts.iter().map(|c| c.as_ref().len()).max();
        for place in 3..places.unwrap_or(0) {
            if self
                .counts
                .iter()
                .any(|c| c.as_ref()[place] > L::Count::ZERO)
            {
                // What a count's derived hash fed for the places 3 and 4: its variant number.
                isize::try_from(place).expect("a place").hash(h);
                for c in self.counts.iter() {
                    c.as_ref()[place].hash(h);
                }
            }
        }
        let attacked = self.sets[Tracker::AttackedThisTurn.index()];
        if !attacked.is_empty() {
            Tracker::AttackedThisTurn.hash(h);
            attacked.hash(h);
        }
        if self.turn_flags.iter().any(|&f| f != 0) {
            1u8.hash(h);
            for &flags in self.turn_flags.iter() {
                // The first eight flags hash as the byte that once held them all.
                if let Ok(flags) = u8::try_from(flags) {
                    flags.hash(h);
                } else {
                    flags.hash(h);
                }
            }
        }
        if self.game_spells_cast.iter().any(|&f| !f.is_zero()) {
            2u8.hash(h);
            self.game_spells_cast.iter().for_each(|f| f.hash(h));
        }
        if self.colors_cast.iter().any(|&c| c != Colors::NONE) {
            3u8.hash(h);
            self.colors_cast.iter().for_each(|c| c.hash(h));
        }
        if self
            .noncreature_types_cast
            .iter()
            .any(|&t| t != Types::NONE)
        {
            4u8.hash(h);
            self.noncreature_types_cast.iter().for_each(|t| t.hash(h));
        }
        if self.game_names.iter().any(|&n| !n.is_zero()) {
            5u8.hash(h);
            self.game_names.iter().for_each(|n| n.hash(h));
        }
        if self.began_life.iter().any(|&n| n != L::Life::from(0_u8)) {
            6u8.hash(h);
            self.began_life.iter().for_each(|n| n.hash(h));
        }
        if self.began_untapped_lands.iter().any(|&n| !n.is_zero()) {
            7u8.hash(h);
            self.began_untapped_lands.iter().for_each(|n| n.hash(h));
        }
    }
}

/// Copied with the state that holds it ([`State<Small>`] is `Copy`).
impl Copy for Trackers<Small> {}

/// The store is a set of slots for each kind keyed by permanent, then
/// for each of the two players a byte for each of five places of counts, two bytes of turn
/// flags, a byte of spells cast this game, a byte of cards cycled and cast by name this game, a byte of colors cast,
/// two bytes of noncreature spell types cast, two bytes of life total and a byte of untapped lands as the turn
/// began (30 bytes, padded to 32). The state's room (the crate's
/// contract, "Stores") counts on it.
const _: () = assert!(size_of::<Trackers<Small>>() == 32 * Tracker::ALL.len() + 32);

impl<L: Layout> Trackers<L> {
    /// The store as the next turn begins: nothing has happened in it, and each count `t` keeps
    /// of last turn is what this turn's was. What `t` keeps of the time since a player's own turn
    /// goes on for everyone but those of `ending`, whose turn this was. [`Full`] if a count kept on has no
    /// place in [`Small`]. Made apart from the state, which changes only once it is made.
    #[inline]
    pub(crate) fn next_turn(&self, t: &GameTable, ending: PlayerSet) -> Result<Self, Full> {
        let mut next = Trackers {
            game_spells_cast: self.game_spells_cast.clone(),
            game_names: self.game_names.clone(),
            ..Self::empty()
        };
        if t.tallies().carries() {
            self.carry_last_turn(t, &mut next)?;
            self.carry_since_own_turn(t, ending, &mut next)?;
            self.carry_own_turn(t, ending, &mut next)?;
        }
        Ok(next)
    }

    /// Keeps in `next` what each player did during their own last turn ([`Count::OWN_TURN`]): of
    /// those in `ending`, whose turn ends, what they did in it, and of every other player what was kept
    /// before.
    #[cold]
    #[inline(never)]
    fn carry_own_turn(
        &self,
        t: &GameTable,
        ending: PlayerSet,
        next: &mut Self,
    ) -> Result<(), Full> {
        let place = |count| t.tally_place(count, Span::ThisTurn).map(usize::from);
        for (turn, kept) in Count::OWN_TURN {
            let (Some(kept), Some(turn)) = (place(kept), place(turn)) else {
                continue;
            };
            let players = self.counts.iter().zip(next.counts.as_mut_slice());
            for (seat, (from, to)) in players.enumerate() {
                let read = if ending.contains(Seat::ALL[seat]) {
                    turn
                } else {
                    kept
                };
                let did = (from.as_ref().get(read).copied()).unwrap_or(L::Count::ZERO);
                if did > L::Count::ZERO {
                    *to.as_mut().get_mut(kept).ok_or(Full::here())? = did;
                }
            }
        }
        Ok(())
    }

    /// Copies the combat damage dealt to each player since their own last turn into `next`, but
    /// not that of those in `ending`, whose turn ends.
    #[cold]
    #[inline(never)]
    fn carry_since_own_turn(
        &self,
        t: &GameTable,
        ending: PlayerSet,
        next: &mut Self,
    ) -> Result<(), Full> {
        let count = Count::CombatDamageSinceOwnTurn;
        let Some(place) = t.tally_place(count, Span::ThisTurn).map(usize::from) else {
            return Ok(());
        };
        let players = self.counts.iter().zip(next.counts.as_mut_slice());
        for (seat, (from, to)) in players.enumerate() {
            let n = from.as_ref().get(place).copied().unwrap_or(L::Count::ZERO);
            if !ending.contains(Seat::ALL[seat]) && n > L::Count::ZERO {
                *to.as_mut().get_mut(place).ok_or(Full::here())? = n;
            }
        }
        Ok(())
    }

    /// Copies each count of this turn that `t` keeps of last turn too into `next`'s place of
    /// last turn.
    #[cold]
    #[inline(never)]
    fn carry_last_turn(&self, t: &GameTable, next: &mut Self) -> Result<(), Full> {
        for (from, to) in self.counts.iter().zip(next.counts.as_mut_slice()) {
            for &(this, last) in t.last_turn_pairs() {
                let n = from.as_ref().get(usize::from(this)).copied();
                let n = n.unwrap_or(L::Count::ZERO);
                if n > L::Count::ZERO {
                    *to.as_mut().get_mut(usize::from(last)).ok_or(Full::here())? = n;
                }
            }
        }
        Ok(())
    }

    pub(crate) fn note_began_life(&mut self, player: Seat, life: L::Life) {
        self.began_life[player.index()] = life;
    }

    pub(crate) fn began_life(&self, player: Seat) -> L::Life {
        self.began_life[player.index()]
    }

    pub(crate) fn note_began_untapped_lands(&mut self, player: Seat, lands: L::Count) {
        self.began_untapped_lands[player.index()] = lands;
    }

    pub(crate) fn began_untapped_lands(&self, player: Seat) -> L::Count {
        self.began_untapped_lands[player.index()]
    }

    /// Sets the count at `place` of `player` to `n`.
    #[inline]
    pub(crate) fn set_place(&mut self, place: usize, player: Seat, n: L::Count) {
        self.counts[player.index()].as_mut()[place] = n;
    }

    /// Notes `tracker` of the permanent in `slot`, or no longer.
    #[inline]
    pub(crate) fn set(&mut self, tracker: Tracker, slot: L::Slot, on: bool) {
        let set = &mut self.sets[tracker.index()];
        if on {
            set.insert(slot);
        } else {
            set.remove(slot);
        }
    }

    /// Copies every per-permanent tracker membership from `from` onto `to`.
    #[inline]
    pub(crate) fn clone_slot(&mut self, from: L::Slot, to: L::Slot) {
        for set in &mut self.sets {
            if set.contains(from) {
                set.insert(to);
            }
        }
    }
}

/// The bits of [`TurnFlag`] that some card of `t` reads.
fn kept_turn_flags(t: &GameTable) -> u16 {
    [
        TurnFlag::LeftBattlefield,
        TurnFlag::LifeGained,
        TurnFlag::NoncreatureSpellCast,
        TurnFlag::DealtDamage,
        TurnFlag::SpeedIncreased,
        TurnFlag::PlayedFromElsewhere,
        TurnFlag::NonlandLeft,
        TurnFlag::SpellWarped,
        TurnFlag::PlayedFromExile,
        TurnFlag::Surveiled,
        TurnFlag::BeganEmptyHanded,
        TurnFlag::Scried,
        TurnFlag::BeganAsMonarch,
    ]
    .into_iter()
    .filter(|flag| t.can(flag.capability()))
    .fold(0, |bits, flag| bits | flag.bit())
}

impl<L: Layout> Store<L> for Trackers<L> {
    #[inline]
    fn empty() -> Self {
        Trackers {
            sets: [Bitboard::EMPTY; Tracker::ALL.len()],
            counts: Table::filled(L::NO_TALLIES),
            turn_flags: Table::filled(0),
            game_spells_cast: Table::filled(L::Count::ZERO),
            game_names: Table::filled(L::Count::ZERO),
            colors_cast: Table::filled(Colors::NONE),
            noncreature_types_cast: Table::filled(Types::NONE),
            began_life: Table::filled(L::Life::from(0_u8)),
            began_untapped_lands: Table::filled(L::Count::ZERO),
        }
    }

    /// None. A tracker is about a permanent, and the zone move ends a permanent's where it
    /// unlists it from the battlefield, by clearing its bit in each set. Through the keyed slots,
    /// every permanent that entered this turn would leave by the stores' rare path.
    #[inline]
    fn keys(&self) -> Bitboard<L::Slot> {
        Bitboard::EMPTY
    }

    /// None: a tracker is a fact about one permanent.
    #[inline]
    fn names(&self) -> Bitboard<L::Slot> {
        Bitboard::EMPTY
    }

    /// Ends what is tracked of the permanent in `slot`, as it leaves the battlefield. The
    /// state has nothing to settle: the slot was no key, and the move marks the layer results stale.
    #[inline]
    fn forget(&mut self, slot: L::Slot) -> Ended {
        for set in &mut self.sets {
            set.remove(slot);
        }
        Ended::default()
    }

    /// Nothing: a tracker lasts for the turn, which the kernel itself begins
    /// ([`State::begin_turn`]).
    #[inline]
    fn expire(&mut self, _: Duration) -> Ended {
        Ended::default()
    }

    /// Whether every tracked count fits layout `M`, at a place `M` has.
    fn fits<M: Layout>(&self) -> Result<(), Misfit> {
        for &n in self.game_spells_cast.iter().chain(self.game_names.iter()) {
            fits_number::<M::Count>("a count of the game", n.to_i64())?;
        }
        let capacity = M::NO_TALLIES.as_ref().len();
        for counts in self.counts.iter() {
            for (place, &n) in counts.as_ref().iter().enumerate() {
                fits_number::<M::Count>("tracker count", n.to_i64())?;
                if place >= capacity && n > L::Count::ZERO {
                    return Err(Misfit::ListTooLong {
                        list: "tracker count places",
                        len: place + 1,
                        capacity,
                    });
                }
            }
        }
        Ok(())
    }

    /// The battlefield zone set omits phased-out permanents for gameplay, but they still have
    /// trackers. See [CR 702.26d]: "The phasing event doesn't actually cause a permanent to change
    /// zones or control, even though it's treated as though it's not on the battlefield and
    /// not under its controller's control while it's phased out."
    ///
    /// [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
    fn check(&self, s: &State<L>, t: &GameTable) -> Result<(), Violation> {
        let battlefield = s.in_zone(Zone::Battlefield) | s.phased_out();
        for tracker in Tracker::ALL {
            let set = self.sets[tracker.index()];
            let stray = (set & !battlefield).iter().next();
            check(
                stray.is_none(),
                "a tracker of an object off the battlefield",
                stray.map(|slot| At::Slot(slot.index())),
            )?;
            check(
                set.is_empty() || t.can(tracker.capability()),
                "a tracker kept that no card of the game reads",
                None,
            )?;
        }
        let stray = s.players().in_seat_order().find_map(|p| {
            let row = self.counts[p.index()].as_ref();
            (row.iter().enumerate()).find(|&(place, n)| {
                let tallies = t.tallies();
                !n.is_zero() && tallies.at(place).is_none() && !tallies.counts_matching(place)
            })
        });
        check(
            stray.is_none(),
            "a count kept that no card of the game reads",
            None,
        )?;
        let turn_kept = kept_turn_flags(t);
        check(
            s.players().in_seat_order().all(|p| {
                self.turn_flags[p.index()] & !turn_kept == 0
                    && (self.game_spells_cast[p.index()].is_zero()
                        || t.can(Capability::SpellsCastThisGame))
                    && (self.game_names[p.index()].is_zero()
                        || !t.tallies().cycled().is_empty()
                        || !t.tallies().named_casts().is_empty()
                        || !t.tallies().combat_victims().is_empty())
                    && (self.colors_cast[p.index()] == Colors::NONE
                        || t.can(Capability::SpellColorsCast))
                    && (self.noncreature_types_cast[p.index()] == Types::NONE
                        || t.can(Capability::NoncreatureSpellTypesCast))
            }),
            "a flag or color kept that no card of the game reads",
            None,
        )?;
        // A player's draw step is in their own turn (see CR 504.1).
        check(
            s.players().in_seat_order().all(|p| {
                s.is_active(p)
                    || self
                        .counted(t, Count::DrewInDrawStep, Span::ThisTurn, p)
                        .is_zero()
            }),
            "a card drawn in the draw step of a player whose turn it is not",
            None,
        )?;
        Ok(())
    }

    /// The first permanent a tracker is noted of, or the first count above zero: beginning
    /// the turn again would begin it with none. A checkpoint is taken as the upkeep begins,
    /// when nothing has yet entered, no loyalty ability has been activated, no spell cast and
    /// no card drawn, so there is none to save.
    fn lingering(&self, s: &State<L>, t: &GameTable) -> Option<String> {
        let tracked = Tracker::ALL.into_iter().find_map(|tracker| {
            let slot = self.sets[tracker.index()].iter().next()?;
            Some(format!("{} {}", t.def(s.card(slot)).name, tracker.words()))
        });
        tracked.or_else(|| {
            s.players().in_seat_order().find_map(|player| {
                (self.counts[player.index()].as_ref().iter().enumerate())
                    .find_map(|(place, &n)| {
                        if t.tallies().counts_matching(place) && n > L::Count::ZERO {
                            return Some(format!(
                                "{player:?}: {n} spells or permanents a card counts"
                            ));
                        }
                        let (count, span) = t.tallies().at(place)?;
                        let words = match span {
                            Span::LastTurn => format!("{} (of last turn)", count.words()),
                            Span::ThisTurn
                            | Span::ThisGame
                            | Span::SinceYourLastTurn
                            | Span::LastOwnTurn => count.words().to_owned(),
                        };
                        (n > L::Count::ZERO).then(|| format!("{player:?}: {n} {words}"))
                    })
                    .or_else(|| {
                        let flags = self.turn_flags[player.index()];
                        (flags != 0).then(|| format!("{player:?}: turn flags {flags:#04b}"))
                    })
                    .or_else(|| {
                        let colors = self.colors_cast[player.index()];
                        (colors != Colors::NONE)
                            .then(|| format!("{player:?}: cast {colors:?} spells this turn"))
                    })
                    .or_else(|| {
                        let types = self.noncreature_types_cast[player.index()];
                        (types != Types::NONE).then(|| {
                            format!("{player:?}: cast noncreature {types:?} spells this turn")
                        })
                    })
            })
        })
    }
}

impl<L: Layout> Trackers<L> {
    /// [`State::counted`].
    #[inline]
    fn counted(&self, t: &GameTable, count: Count, span: Span, player: Seat) -> L::Count {
        if let (Count::SpellsCast, Span::ThisGame) = (count, span) {
            return self.game_spells_cast[player.index()];
        }
        match t.tally_place(count, span) {
            Some(place) => (self.counts[player.index()].as_ref().get(usize::from(place)))
                .copied()
                .unwrap_or(L::Count::ZERO),
            None => L::Count::ZERO,
        }
    }
}

impl<L: Layout> Relayout for Trackers<L> {
    type In<M: Layout> = Trackers<M>;

    fn relayout<M: Layout>(&self) -> Trackers<M> {
        Trackers {
            sets: self.sets.map(bits),
            // Both layouts number the places as the table does, so each is copied by index.
            counts: per_player(
                &self.counts,
                |counts| {
                    let mut out = M::NO_TALLIES;
                    for (to, &n) in out.as_mut().iter_mut().zip(counts.as_ref()) {
                        *to = number(n);
                    }
                    out
                },
                || M::NO_TALLIES,
            ),
            turn_flags: per_player(&self.turn_flags, |&flags| flags, || 0),
            began_life: per_player(&self.began_life, |&n| number(n), || M::Life::from(0_u8)),
            began_untapped_lands: per_player(
                &self.began_untapped_lands,
                |&n| number(n),
                || M::Count::ZERO,
            ),
            game_spells_cast: per_player(&self.game_spells_cast, |&n| number(n), || M::Count::ZERO),
            game_names: per_player(&self.game_names, |&n| number(n), || M::Count::ZERO),
            colors_cast: per_player(&self.colors_cast, |&colors| colors, || Colors::NONE),
            noncreature_types_cast: per_player(
                &self.noncreature_types_cast,
                |&types| types,
                || Types::NONE,
            ),
        }
    }
}

/// What the Trackers store holds about one permanent, to compare two by
/// ([`State::signature`]): the kinds noted of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Tracked(u8);

/// A bit for each kind of the list.
const _: () = assert!(Tracker::ALL.len() <= u8::BITS as usize);

impl Tracked {
    /// Whether `tracker` is noted of the permanent.
    #[inline]
    pub fn has(self, tracker: Tracker) -> bool {
        self.0 & (1 << tracker.index()) != 0
    }
}

impl<L: Layout> State<L> {
    /// Notes `tracker` of `permanent`, for the rest of the turn or until it leaves the
    /// battlefield: the rules call it as the thing happens. In a game no card of which reads
    /// the tracker it writes nothing, at the cost of one AND. No event: it is part of what
    /// the rules were doing. An attack marks the layer results stale while a static ability on the
    /// battlefield asks which permanents attacked this turn ([`Inputs::TURN`]).
    #[inline]
    pub fn track(&mut self, t: &GameTable, tracker: Tracker, permanent: Permanent<L>) {
        if t.can(tracker.capability()) {
            self.trackers.set(tracker, permanent.slot(), true);
            if matches!(tracker, Tracker::AttackedThisTurn)
                && self.layer_inputs.contains(Inputs::TURN)
            {
                self.flags.derived_dirty = true;
            }
        }
    }

    /// Whether `tracker` is noted of the permanent in `slot`: a bit tested. Never, in a
    /// game no card of which reads it.
    #[inline]
    pub fn tracked(&self, tracker: Tracker, slot: L::Slot) -> bool {
        self.trackers.sets[tracker.index()].contains(slot)
    }

    /// Everything tracked of the permanent in `slot`: for [`State::signature`], tools,
    /// tests and a view. The rules ask by kind.
    #[inline]
    pub fn trackers(&self, slot: L::Slot) -> Tracked {
        let mut found = 0;
        for tracker in Tracker::ALL {
            found |= u8::from(self.tracked(tracker, slot)) << tracker.index();
        }
        Tracked(found)
    }
}

impl<L: Layout> State<L> {
    /// Adds one to `player`'s `count` for the rest of the turn: the rules call it as the
    /// thing happens. In a game no card of which reads the count it writes nothing, at the
    /// cost of one load of the table ([`GameTable::tally_place`]). No event: it is part of what the rules were doing. [`Full`] if the
    /// count would overflow [`Layout::Count`].
    #[inline]
    pub fn count(&mut self, t: &GameTable, count: Count, player: Seat) -> Result<(), Full> {
        self.count_by(t, count, player, L::Count::ONE)
    }

    /// Adds `by` to `player`'s `count` for the rest of the turn, as [`State::count`] adds one:
    /// for a count of an amount, such as [`Count::LifeLost`]. [`Full`] if the count would
    /// overflow [`Layout::Count`], or if the count's place is past those [`Small`] keeps.
    #[inline]
    pub fn count_by(
        &mut self,
        t: &GameTable,
        count: Count,
        player: Seat,
        by: L::Count,
    ) -> Result<(), Full> {
        if let Some(place) = t.tally_place(count, Span::ThisTurn) {
            let row = self.trackers.counts[player.index()].as_mut();
            let n = row.get_mut(usize::from(place)).ok_or(Full::here())?;
            *n = n.checked_add(by).ok_or(Full::here())?;
            self.tally_changed(t);
        }
        Ok(())
    }

    /// Counts a spell `player` cast that the filter of `rule` accepts, a rule change about the
    /// nth such spell of a turn ([`GameTable::rules_counting_spells`]). [`Full`] as
    /// [`State::count_by`] is.
    pub fn count_matching(
        &mut self,
        t: &GameTable,
        rule: RuleId,
        player: Seat,
    ) -> Result<(), Full> {
        if let Some(place) = t.tallies().matching(rule) {
            let row = self.trackers.counts[player.index()].as_mut();
            let n = row.get_mut(usize::from(place)).ok_or(Full::here())?;
            *n = n.checked_add(L::Count::ONE).ok_or(Full::here())?;
        }
        Ok(())
    }

    /// How many spells the filter of `rule` accepts `player` cast this turn
    /// ([`State::count_matching`]).
    pub fn matching_cast(&self, t: &GameTable, rule: RuleId, player: Seat) -> L::Count {
        t.tallies()
            .matching(rule)
            .and_then(|place| {
                let row = self.trackers.counts[player.index()].as_ref();
                row.get(usize::from(place)).copied()
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// How many times `player`'s `count` happened in `span`: this turn, last turn, or, for
    /// [`Count::SpellsCast`], this game ([`State::spells_cast_this_game`]). Zero, in a game no
    /// card of which reads it.
    #[inline]
    pub fn counted(&self, t: &GameTable, count: Count, span: Span, player: Seat) -> L::Count {
        self.trackers.counted(t, count, span, player)
    }
}

impl<L: Layout> State<L> {
    /// Notes `flag` of `player` for the rest of the turn: the rules call it as the thing
    /// happens. In a game no card of which reads the flag it writes nothing, at the cost of
    /// one AND.
    #[inline]
    pub fn flag_turn(&mut self, t: &GameTable, flag: TurnFlag, player: Seat) {
        if t.can(flag.capability()) {
            self.trackers.turn_flags[player.index()] |= flag.bit();
            self.tally_changed(t);
        }
    }

    /// Marks the layer results stale while a static ability reads a tally as its layer applies
    /// ([`crate::trackers::Tallies::in_layers`]): "as long as you've committed a crime this
    /// turn" may begin to apply with the crime (see [CR 611.3a]): "A continuous effect
    /// generated by a static ability isn't 'locked in'; it applies at any given moment to
    /// whatever its text indicates."
    ///
    /// [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
    #[inline]
    fn tally_changed(&mut self, t: &GameTable) {
        if t.tallies().in_layers() {
            self.flags.derived_dirty = true;
        }
    }

    /// Whether `flag` is noted of `player` this turn. Never, in a game no card of which reads
    /// it.
    #[inline]
    pub fn turn_flagged(&self, flag: TurnFlag, player: Seat) -> bool {
        self.trackers.turn_flags[player.index()] & flag.bit() != 0
    }

    /// Notes `flag` of `player` for the rest of the game, as [`State::flag_turn`] notes a flag
    /// of the turn.
    #[inline]
    pub fn flag_game(&mut self, t: &GameTable, flag: GameFlag, player: Seat) {
        if t.can(flag.capability()) {
            let count = &mut self.trackers.game_spells_cast[player.index()];
            *count = (*count).max(L::Count::ONE);
        }
    }

    /// Whether `flag` is noted of `player` this game. Never, in a game no card of which reads
    /// it.
    #[inline]
    pub fn game_flagged(&self, flag: GameFlag, player: Seat) -> bool {
        match flag {
            GameFlag::CastSpellThisGame => !self.spells_cast_this_game(player).is_zero(),
        }
    }

    /// The number of spells this player has cast since the game began.
    #[inline]
    pub fn spells_cast_this_game(&self, player: Seat) -> L::Count {
        self.trackers.game_spells_cast[player.index()]
    }

    /// Counts a spell as it becomes cast. Returns `Full` when the count overflows.
    #[inline]
    pub fn record_spell_cast_game(&mut self, t: &GameTable, player: Seat) -> Result<(), Full> {
        if t.can(Capability::SpellsCastThisGame) {
            let count = &mut self.trackers.game_spells_cast[player.index()];
            *count = count.checked_add(L::Count::ONE).ok_or(Full::here())?;
        }
        Ok(())
    }

    /// Adds `colors` to the colors of the spells `player` cast this turn, as a spell of those
    /// colors becomes cast. Nothing, in a game without [`Capability::SpellColorsCast`].
    #[inline]
    pub fn note_colors_cast(&mut self, t: &GameTable, player: Seat, colors: Colors) {
        if t.can(Capability::SpellColorsCast) {
            let cast = &mut self.trackers.colors_cast[player.index()];
            *cast = cast.union(colors);
        }
    }

    /// The colors of the spells `player` cast this turn. None, in a game without
    /// [`Capability::SpellColorsCast`].
    #[inline]
    pub fn colors_cast(&self, player: Seat) -> Colors {
        self.trackers.colors_cast[player.index()]
    }

    /// Adds `types` to the card types of the noncreature spells `player` cast this turn, as a
    /// noncreature spell becomes cast. Nothing, in a game without
    /// [`Capability::NoncreatureSpellTypesCast`].
    #[inline]
    pub fn note_noncreature_types_cast(&mut self, t: &GameTable, player: Seat, types: Types) {
        if t.can(Capability::NoncreatureSpellTypesCast) {
            let cast = &mut self.trackers.noncreature_types_cast[player.index()];
            *cast = cast.union(types);
        }
    }

    /// The card types of the noncreature spells `player` cast this turn. None, in a game without
    /// [`Capability::NoncreatureSpellTypesCast`].
    #[inline]
    pub fn noncreature_types_cast(&self, player: Seat) -> Types {
        self.trackers.noncreature_types_cast[player.index()]
    }

    /// Records that `player` lost this game.
    #[inline]
    pub fn record_player_lost(&mut self, t: &GameTable, player: Seat) {
        self.seating.record_loss(player);
        if t.can(Capability::PlayersLost) {
            self.flags.derived_dirty = true;
        }
    }

    /// The number of players who have lost this game, excluding any other departure.
    #[inline]
    pub fn players_lost_count(&self) -> usize {
        self.seating.lost().count() as usize
    }
}

impl<L: Layout> Observation<'_, L> {
    /// How many times `player`'s `count` happened in `span`. Every player knows: each spell
    /// was cast and each card drawn where all could see it happen, even when not which card
    /// was drawn.
    pub fn counted(&self, t: &GameTable, count: Count, span: Span, player: Seat) -> L::Count {
        self.shown().counted(t, count, span, player)
    }

    /// Every count kept of `player`, by place, whatever it counts: what tells two
    /// observations apart without the table. Every player knows them, as [`Self::counted`].
    pub fn tallies(&self, player: Seat) -> &[L::Count] {
        self.shown().trackers.counts[player.index()].as_ref()
    }

    /// Whether `tracker` is noted of the permanent in `slot`. Every player knows: what a tracker
    /// notes happened on the battlefield or the stack, where all could see it (see [CR 400.2]: "Public
    /// zones are zones in which all players can see the cards' faces").
    ///
    /// [CR 400.2]: https://yawgatog.com/resources/magic-rules/#R4002
    pub fn tracked(&self, tracker: Tracker, slot: L::Slot) -> bool {
        self.shown().tracked(tracker, slot)
    }
}

#[cfg(test)]
mod tests;
