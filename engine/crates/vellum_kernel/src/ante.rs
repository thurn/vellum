//! The ante zone of a game played for ante: which cards are in it, and who first owned a card
//! that has changed owner.
//!
//! There is one ante zone, which all the players share (see CR 400.1), and each card in it
//! keeps its own owner. All of it lives in [`Layout::Ante`], which is `()` in
//! [`crate::Small`]: a table for ante is never dealt in a layout without the store
//! ([`crate::Misfit::Ante`]), and an ordinary game of two runs none of this code. The store is
//! hashed only while it holds something, so any other game hashes as it did before the store.
//!
//! `vellum_rules`' `game::start` antes each player's card.
//!
//! Implements: none. Stores the cards that the rules put into the ante zone.

use std::fmt::Debug;
use std::hash::{Hash, Hasher};

use crate::bitboard::Bitboard;
use crate::fit::Misfit;
use crate::ids::{Seat, SlotId};
use crate::invariants::{Violation, check};
use crate::layout::Layout;
use crate::relayout::bits;
use crate::state::{State, Zone};

/// What [`Layout::Ante`] is: the ante zone in a layout that has one, or nothing in one that
/// never holds a game for ante.
pub trait AnteStore<L: Layout>:
    Clone + Debug + Default + PartialEq + Eq + Hash + Send + Sync + 'static
{
    /// Whether the layout keeps an ante zone at all.
    const SUPPORTED: bool;

    /// The ante zone, if the layout keeps one and the game has written it.
    fn get(&self) -> Option<&AnteZone<L>>;

    /// The ante zone to write, if the layout keeps one.
    fn get_mut(&mut self) -> Option<&mut AnteZone<L>>;
}

/// [`crate::Small`]'s ante zone: none. Every query answers "none", and a write is a bug,
/// since no table for ante is dealt in `Small`.
impl<L: Layout> AnteStore<L> for () {
    const SUPPORTED: bool = false;

    #[inline]
    fn get(&self) -> Option<&AnteZone<L>> {
        None
    }

    #[inline]
    fn get_mut(&mut self) -> Option<&mut AnteZone<L>> {
        debug_assert!(false, "a layout with no ante zone was asked to write one");
        None
    }
}

/// [`crate::Large`]'s ante zone, allocated as it is first written: as the first player antes.
/// A game not played for ante copies and compares one pointer for it.
#[derive(Clone, Debug, Default)]
pub struct Lazy<L: Layout>(Option<Box<AnteZone<L>>>);

/// An empty store equals none.
impl<L: Layout> PartialEq for Lazy<L> {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            (Some(a), Some(b)) => a == b,
            (Some(z), None) | (None, Some(z)) => z.is_empty(),
        }
    }
}

impl<L: Layout> Eq for Lazy<L> {}

/// As the store would: nothing while it holds nothing, allocated or not.
impl<L: Layout> Hash for Lazy<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        if let Some(z) = &self.0 {
            z.hash(h);
        }
    }
}

impl<L: Layout> AnteStore<L> for Lazy<L> {
    const SUPPORTED: bool = true;

    #[inline]
    fn get(&self) -> Option<&AnteZone<L>> {
        self.0.as_deref()
    }

    #[inline]
    fn get_mut(&mut self) -> Option<&mut AnteZone<L>> {
        Some(self.0.get_or_insert_with(Box::default))
    }
}

/// The ante zone of a game that keeps one.
///
/// - `cards`: the objects in the ante zone, whoever owns them.
/// - `original`: who owned a card before its owner first changed, by the card's slot. A card
///   whose first owner owns it again has no entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnteZone<L: Layout> {
    cards: Bitboard<L::Slot>,
    original: Vec<(L::Slot, Seat)>,
}

impl<L: Layout> Default for AnteZone<L> {
    fn default() -> Self {
        AnteZone {
            cards: Bitboard::EMPTY,
            original: Vec::new(),
        }
    }
}

/// Nothing while the store is empty, so a game not played for ante hashes as it did before
/// the store.
impl<L: Layout> Hash for AnteZone<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        if !self.is_empty() {
            self.cards.hash(h);
            self.original.hash(h);
        }
    }
}

impl<L: Layout> AnteZone<L> {
    fn is_empty(&self) -> bool {
        self.cards.is_empty() && self.original.is_empty()
    }
}

/// The ante zone `from` in layout `M`. A layout without one is asked only for a game whose
/// store is empty ([`State::ante_fits`]).
pub(crate) fn relayout<L: Layout, M: Layout>(from: &L::Ante) -> M::Ante {
    let mut to = M::Ante::default();
    if let Some(from) = from.get()
        && !from.is_empty()
        && let Some(to) = to.get_mut()
    {
        *to = AnteZone {
            cards: bits(from.cards),
            original: from
                .original
                .iter()
                .map(|&(slot, owner)| (crate::relayout::slot(slot), owner))
                .collect(),
        };
    }
    to
}

impl<L: Layout> State<L> {
    /// Whether the layout keeps an ante zone: false in [`crate::Small`], so a test of it
    /// compiles away there.
    pub const KEEPS_ANTE: bool = <L::Ante as AnteStore<L>>::SUPPORTED;

    /// Every object in the ante zone, whoever owns it.
    #[inline]
    pub fn ante_zone(&self) -> Bitboard<L::Slot> {
        self.ante.get().map_or(Bitboard::EMPTY, |z| z.cards)
    }

    /// The object in `slot` enters the ante zone ([`State::move_object`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn enter_ante_zone(&mut self, slot: L::Slot) {
        if let Some(z) = self.ante.get_mut() {
            z.cards.insert(slot);
        }
    }

    /// The object in `slot` leaves the ante zone ([`State::move_object`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn leave_ante_zone(&mut self, slot: L::Slot) {
        if let Some(z) = self.ante.get_mut() {
            z.cards.remove(slot);
        }
    }

    /// Whether layout `M` holds this game's ante zone: one without the store holds only a game
    /// in which nothing is in it and no card has changed owner.
    pub(crate) fn ante_fits<M: Layout>(&self) -> Result<(), Misfit> {
        if !State::<M>::KEEPS_ANTE && self.ante.get().is_some_and(|z| !z.is_empty()) {
            return Err(Misfit::Ante);
        }
        Ok(())
    }

    /// The ante zone's invariant: its cards are exactly the objects whose zone is the ante
    /// zone.
    pub(crate) fn check_ante_zone(&self) -> Result<(), Violation> {
        let mut cards = Bitboard::EMPTY;
        for slot in L::Slot::all() {
            if self.object(slot).zone() == Zone::Ante {
                cards.insert(slot);
            }
        }
        check(
            cards == self.ante_zone(),
            "the ante zone disagrees with the objects in it",
            None,
        )
    }
}
