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
//! Implements: none. Numbers the places of the per-turn counts that card abilities query.

use vellum_card::{Filter, Span};

use super::Count;
use crate::table::{Capability, GameTable};

/// How many places [`crate::Large`] keeps for each player: one for each count of this turn and
/// one for it of last turn.
pub const TALLY_PLACES: usize = 2 * Count::ALL.len();

/// Every place fits a byte.
const _: () = assert!(TALLY_PLACES <= u8::MAX as usize);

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
pub struct Tallies {
    /// By [`pair`], the place of the count of the span, if a card of the game reads it.
    places: [Option<u8>; TALLY_PLACES],
    /// Each count read of last turn: its place of this turn, then its place of last turn.
    last_turn: Vec<(u8, u8)>,
    /// Whether a static ability of the game reads a tally as its layer applies, so that a
    /// change in one marks the layer results stale ([`Tallies::in_layers`]).
    layers: bool,
    /// The filters of the spells the cards of the game ask whether a player cast this turn
    /// ([`Tallies::cast_filters`]).
    cast_filters: Vec<&'static Filter>,
}

/// The index of `count` of `span` in [`Tallies::places`]: none for [`Span::ThisGame`], which
/// is kept apart.
#[inline]
const fn pair(count: Count, span: Span) -> Option<usize> {
    match span {
        Span::ThisTurn => Some(2 * count.index()),
        Span::LastTurn => Some(2 * count.index() + 1),
        Span::ThisGame => None,
    }
}

impl Tallies {
    /// No place for any count: a game none of whose cards read one.
    pub const NONE: Tallies = Tallies {
        places: [None; TALLY_PLACES],
        last_turn: Vec::new(),
        layers: false,
        cast_filters: Vec::new(),
    };

    /// The places of a game whose cards have `can`'s capabilities and read the counts of
    /// `reads`. Reading a count of last turn reads it of this turn too, since last turn's is
    /// this turn's as the turn ended. `layers` says whether a static ability reads a tally as
    /// its layer applies, and `cast_filters` are the kinds of spell a card asks about.
    pub(crate) fn assign(
        can: impl Fn(Capability) -> bool,
        reads: &[(Count, Span)],
        layers: bool,
        cast_filters: Vec<&'static Filter>,
    ) -> Tallies {
        let mut tallies = Tallies::NONE;
        tallies.layers = layers;
        tallies.cast_filters = cast_filters;
        for count in Count::ALL {
            if count.capability().is_some_and(&can) {
                tallies.places[2 * count.index()] = Some(place(count.index()));
            }
        }
        tallies.read(reads);
        tallies
    }

    /// Keeps the counts of `reads` too, each at the lowest place left.
    fn read(&mut self, reads: &[(Count, Span)]) {
        for &(count, span) in reads {
            if span == Span::LastTurn {
                self.take(count, Span::ThisTurn);
            }
            self.take(count, span);
        }
        self.last_turn.clear();
        for count in Count::ALL {
            if let (Some(this), Some(last)) = (
                self.place(count, Span::ThisTurn),
                self.place(count, Span::LastTurn),
            ) {
                self.last_turn.push((this, last));
            }
        }
    }

    /// Gives `count` of `span` the lowest place no other count has, unless it has one.
    fn take(&mut self, count: Count, span: Span) {
        let Some(at) = pair(count, span) else {
            return;
        };
        if self.places[at].is_some() {
            return;
        }
        let free = (0..place(TALLY_PLACES)).find(|p| !self.places.contains(&Some(*p)));
        self.places[at] = free;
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

    /// Whether a static ability of the game reads a tally as its layer applies: "as long as
    /// you've committed a crime this turn" (Omenport Vigilante). A change in a tally then marks
    /// the layer results stale, as a change in a life total does while one is read.
    #[inline]
    pub const fn in_layers(&self) -> bool {
        self.layers
    }

    /// The filters of the spells the cards of the game ask whether a player cast this turn
    /// (`vellum_card`'s `Condition::CastSpellThisTurn`), each once. A filter's position is its
    /// bit in [`Count::SpellKindsCast`].
    #[inline]
    pub fn cast_filters(&self) -> &[&'static Filter] {
        &self.cast_filters
    }
}

impl GameTable {
    /// Where the game keeps `player`'s `count` of `span` for each player
    /// ([`crate::State::counted`]): `None` when no card of the game reads it, and so nothing
    /// writes it. One load of the table.
    #[inline]
    pub fn tally_place(&self, count: Count, span: Span) -> Option<u8> {
        self.tallies.place(count, span)
    }

    /// Each count the game keeps of last turn: its place of this turn, which the turn's end
    /// copies to its place of last turn ([`crate::State::begin_turn`]).
    #[inline]
    pub fn last_turn_pairs(&self) -> &[(u8, u8)] {
        self.tallies.last_turn_pairs()
    }

    /// Every place the game keeps.
    #[inline]
    pub fn tallies(&self) -> &Tallies {
        &self.tallies
    }

    /// Keeps the counts of `reads` too, as a game whose cards read them would: for tests of
    /// the rules that write a count before any card reads it. Call it before the game begins.
    pub fn read_tallies(&mut self, reads: &[(Count, Span)]) {
        self.tallies.read(reads);
    }
}
