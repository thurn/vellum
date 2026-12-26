//! The ante zone of a game played for ante: which cards are in it, and who first owned a card
//! that has changed owner.
//!
//! There is one ante zone, which all the players share (see CR 400.1), and each card in it
//! keeps its own owner. All of it lives in [`Layout::Ante`], which is `()` in
//! [`crate::Small`]: a table for ante is never dealt in a layout without the store
//! ([`crate::Misfit::Ante`]), and an ordinary game of two runs none of this code. The store is
//! hashed only while it holds something, so any other game hashes as it did before the store.
//!
//! `vellum_rules`' `game::start` antes each player's card. [`State::set_card_owner`] gives a card
//! another owner, and [`State::settlement`] says who owns which card once the game has ended.
//!
//! A shuffle deals the cards of a library anew among their slots, so a slot does not say which
//! deck its card came from once a card has changed owner. The first owner of a card
//! ([`State::first_owner`]) goes to another slot with the card's identity. So do the cards that a
//! permanent was, while an ability of it waits to give them away ([`State::follow_cards_of`]).
//!
//! Implements: none. Stores the cards that the rules put into the ante zone.

use std::fmt::Debug;
use std::hash::{Hash, Hasher};

use crate::bitboard::Bitboard;
use crate::decision::Outcome;
use crate::fit::Misfit;
use crate::fixed::Full;
use crate::ids::{Seat, SlotId, SlotPlace};
use crate::invariants::{At, Violation, check};
use crate::layout::{Layout, Piles, Queue as _};
use crate::object::ObjectRef;
use crate::relayout::{Relayout as _, bits};
use crate::rng::SplitMix64;
use crate::state::{Flag, State, Zone};
use crate::subgame::OuterGame;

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
/// - `original`: who owned a card before its owner first changed, by the slot the card is in
///   now, in slot order. A card whose first owner owns it again has no entry.
/// - `given`: the slots whose owner [`State::set_card_owner`] has ever set, and so the only deck
///   slots that may belong to a player other than the one whose deck was dealt into them.
/// - `gone`: the cards with another owner than their first that left the game with that owner
///   and whose slots, in the shared pool, may since hold something else.
/// - `followed`: the cards of each permanent that left with an ability of it on the stack
///   ([`State::follow_cards_of`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnteZone<L: Layout> {
    cards: Bitboard<L::Slot>,
    original: Vec<(L::Slot, Seat)>,
    given: Bitboard<L::Slot>,
    gone: Vec<CardTransfer<L::Card>>,
    followed: Vec<Followed<L>>,
}

/// A card that the permanent `source` was or had in it as it left the battlefield: what it really
/// is, and the slot it is in now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Followed<L: Layout> {
    source: ObjectRef<L>,
    slot: L::Slot,
    card: L::Card,
}

/// A card whose owner a finished game changed (see [CR 407.2]): "At the end of the game, the
/// winner becomes the owner of all the cards in the ante zone."
///
/// [CR 407.2]: https://yawgatog.com/resources/magic-rules/#R4072
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CardTransfer<C> {
    pub card: C,
    /// Who owned the card as the game began, or who brought it into the game.
    pub from: Seat,
    /// Who owns it now that the game has ended.
    pub to: Seat,
}

impl<L: Layout> Default for AnteZone<L> {
    fn default() -> Self {
        AnteZone {
            cards: Bitboard::EMPTY,
            original: Vec::new(),
            given: Bitboard::EMPTY,
            gone: Vec::new(),
            followed: Vec::new(),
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
            self.given.hash(h);
            self.gone.hash(h);
            self.followed.hash(h);
        }
    }
}

impl<L: Layout> AnteZone<L> {
    fn is_empty(&self) -> bool {
        // A card that is in `original` or `gone` was given an owner in a slot of `given`.
        self.cards.is_empty() && self.given.is_empty() && self.followed.is_empty()
    }

    fn original_of(&self, slot: L::Slot) -> Option<Seat> {
        let at = self.original.binary_search_by_key(&slot, |e| e.0).ok()?;
        Some(self.original[at].1)
    }

    /// Records `first` as the first owner of the card in `slot`, or that the card has its first
    /// owner for `None`.
    fn set_original(&mut self, slot: L::Slot, first: Option<Seat>) {
        match (self.original.binary_search_by_key(&slot, |e| e.0), first) {
            (Ok(at), Some(first)) => self.original[at].1 = first,
            (Ok(at), None) => {
                self.original.remove(at);
            }
            (Err(at), Some(first)) => self.original.insert(at, (slot, first)),
            (Err(_), None) => {}
        }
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
            given: bits(from.given),
            gone: (from.gone.iter())
                .map(|gone| CardTransfer {
                    card: crate::relayout::card(gone.card),
                    from: gone.from,
                    to: gone.to,
                })
                .collect(),
            followed: (from.followed.iter())
                .map(|followed| Followed {
                    source: followed.source.relayout(),
                    slot: crate::relayout::slot(followed.slot),
                    card: crate::relayout::card(followed.card),
                })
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

    /// The object in `slot` has moved to `to`, the ante zone or out of the game
    /// ([`State::move_object`]).
    #[inline]
    pub(crate) fn note_ante_move(&mut self, slot: L::Slot, to: Zone) {
        if to == Zone::Ante {
            self.enter_ante_zone(slot);
        } else if self.owners_changed() {
            self.note_owned_card_gone(slot);
        }
    }

    /// The object in `slot` enters the ante zone.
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

    /// Whether a card has ever changed owner in this game or one that it follows: false,
    /// without a test, in a layout that keeps no ante zone.
    #[inline]
    pub(crate) fn owners_changed(&self) -> bool {
        Self::KEEPS_ANTE && self.ante.get().is_some_and(|z| !z.given.is_empty())
    }

    /// Whether something is known of a card that goes with its identity to another slot: who first
    /// owned it, or that it is a card of a permanent that left ([`State::follow_cards_of`]).
    #[inline]
    pub(crate) fn follows_identities(&self) -> bool {
        Self::KEEPS_ANTE
            && (self.ante.get()).is_some_and(|z| !z.given.is_empty() || !z.followed.is_empty())
    }

    /// The slots whose owner [`State::set_card_owner`] has ever set.
    pub(crate) fn given_slots(&self) -> Bitboard<L::Slot> {
        self.ante.get().map_or(Bitboard::EMPTY, |z| z.given)
    }

    /// The first owner of the card in `slot`: the player who began the game with it or brought
    /// it into the game, whoever owns it now (see [CR 108.3]). `None` for a card with no owner.
    ///
    /// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
    pub fn first_owner(&self, slot: L::Slot) -> Option<Seat> {
        (self.ante.get())
            .and_then(|z| z.original_of(slot))
            .or(self.object(slot).owner)
    }

    /// Records `first` as the first owner of the card in `slot`.
    fn set_first_owner(&mut self, slot: L::Slot, first: Option<Seat>) {
        let first = first.filter(|_| first != self.object(slot).owner);
        if let Some(z) = self.ante.get_mut() {
            z.set_original(slot, first);
        }
    }

    /// The cards in `a` and `b`, two slots of one owner, trade identities, and so first owners.
    #[inline]
    pub(crate) fn swap_first_owners(&mut self, a: L::Slot, b: L::Slot) {
        if self.follows_identities() {
            self.move_followed(|slot| match slot {
                slot if slot == a => b,
                slot if slot == b => a,
                slot => slot,
            });
            let (first_a, first_b) = (self.first_owner(a), self.first_owner(b));
            self.set_first_owner(a, first_b);
            self.set_first_owner(b, first_a);
        }
    }

    /// The cards in `slots` are those that `from`, a copy of this game, has there, so each has
    /// the first owner it has in `from` ([`crate::chance::adopt_unknown`]).
    pub(crate) fn adopt_first_owners(&mut self, slots: Bitboard<L::Slot>, from: &Self) {
        if self.follows_identities() || from.follows_identities() {
            for slot in slots.iter() {
                self.set_first_owner(slot, from.first_owner(slot));
            }
            self.find_followed(&slots.iter().collect::<Vec<_>>());
        }
    }

    /// The identities of the cards in `from` are dealt anew among the slots `to`, all of them one
    /// player's: `rng` shuffles the first `shuffled` of them, and the `i`th goes to the `i`th slot
    /// of `to`. The first owners go with them. Give it a copy of the stream that shuffles the
    /// identities, as it was before.
    #[cold]
    #[inline(never)]
    pub(crate) fn deal_first_owners(
        &mut self,
        from: &[L::Slot],
        to: &[L::Slot],
        shuffled: usize,
        mut rng: SplitMix64,
    ) {
        let mut dealt: Vec<_> = (from.iter())
            .map(|&slot| (slot, self.first_owner(slot)))
            .collect();
        rng.shuffle(&mut dealt[..shuffled]);
        self.move_followed(|slot| {
            let at = dealt.iter().position(|&(was, _)| was == slot);
            at.map_or(slot, |at| to[at])
        });
        for (&slot, (_, first)) in to.iter().zip(dealt) {
            self.set_first_owner(slot, first);
        }
    }

    /// The cards of one player in `slots`, which `root` has there too, were dealt anew among them
    /// for a viewer who does not know which is where ([`crate::Observation::determinize`]). Each
    /// first owner goes with a card it belongs to, picked at random among the copies of that card.
    #[cold]
    #[inline(never)]
    pub(crate) fn redeal_first_owners(
        &mut self,
        root: &Self,
        slots: &[L::Slot],
        rng: &mut SplitMix64,
    ) {
        let mut firsts: Vec<_> = (slots.iter())
            .map(|&slot| (root.card_really_is(slot), root.first_owner(slot)))
            .collect();
        rng.shuffle(&mut firsts);
        for &slot in slots {
            let card = self.card_really_is(slot);
            let at = firsts.iter().position(|&(dealt, _)| dealt == card);
            let first = at.and_then(|at| firsts.swap_remove(at).1);
            self.set_first_owner(slot, first);
        }
        self.find_followed(slots);
    }

    /// `permanent` is about to leave the battlefield while an ability of it is on the stack or
    /// waits to go there, in a game for ante: the cards it is go on being known, wherever they go
    /// ([`State::followed_cards`]). A merged or melded permanent is all its cards (see
    /// [CR 731.3c]): "it finds all of those objects." A token is no card and is not followed.
    ///
    /// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
    #[cold]
    #[inline(never)]
    pub fn follow_cards_of(&mut self, permanent: crate::reference::Permanent<L>) {
        let source: ObjectRef<L> = permanent.into();
        if !self.followed_cards(source).is_empty() {
            return;
        }
        let cards: Vec<_> = (std::iter::once(source.slot).chain(self.pile(source.slot)))
            .filter(|&slot| !self.object(slot).is_token())
            .map(|slot| Followed {
                source,
                slot,
                card: self.card_really_is(slot),
            })
            .collect();
        if !cards.is_empty()
            && let Some(z) = self.ante.get_mut()
        {
            z.followed.extend(cards);
        }
    }

    /// The cards that `source`, a permanent that has left the battlefield, was, in whatever zone
    /// each is now. A shuffle gives a card another slot, and it is still found. None of a source
    /// that was a token, and none that left the game.
    pub fn followed_cards(&self, source: ObjectRef<L>) -> Bitboard<L::Slot> {
        (self.ante.get().into_iter())
            .flat_map(|z| &z.followed)
            .filter(|followed| followed.source == source)
            .map(|followed| (followed.slot, followed.card))
            .filter(|&(slot, card)| {
                let object = self.object(slot);
                !matches!(object.zone, Zone::Nowhere | Zone::Outside)
                    && !object.is_token()
                    && self.card_really_is(slot) == card
            })
            .map(|(slot, _)| slot)
            .collect()
    }

    /// Follows no more the cards of a permanent that no ability on the stack and no waiting
    /// trigger is of ([`State::forget_last_known`]).
    #[inline]
    pub(crate) fn forget_followed(&mut self) {
        if Self::KEEPS_ANTE && self.ante.get().is_some_and(|z| !z.followed.is_empty()) {
            let (stack, triggers) = (&self.stack, &self.triggers);
            if let Some(z) = self.ante.get_mut() {
                z.followed.retain(|followed| {
                    let source = Some(followed.source);
                    stack.iter().any(|entry| entry.source() == source)
                        || triggers.iter().any(|pending| pending.of.source == source)
                });
            }
        }
    }

    /// The card that was in each slot is in the slot `to` says now.
    fn move_followed(&mut self, to: impl Fn(L::Slot) -> L::Slot) {
        for followed in self
            .ante
            .get_mut()
            .into_iter()
            .flat_map(|z| &mut z.followed)
        {
            followed.slot = to(followed.slot);
        }
    }

    /// The identities of the cards in `slots` were dealt anew by a means that names no slot: each
    /// followed card among them that is not where it was is the first of them that is the same card.
    fn find_followed(&mut self, slots: &[L::Slot]) {
        let is = |s: &Self, slot, card| s.card_really_is(slot) == card;
        let mut followed = self
            .ante
            .get()
            .map_or_else(Vec::new, |z| z.followed.clone());
        for at in 0..followed.len() {
            let Followed { slot, card, .. } = followed[at];
            if slots.contains(&slot)
                && !is(self, slot, card)
                && let Some(&found) = (slots.iter()).find(|&&slot| {
                    is(self, slot, card) && followed.iter().all(|other| other.slot != slot)
                })
            {
                followed[at].slot = found;
            }
        }
        if !followed.is_empty()
            && let Some(z) = self.ante.get_mut()
        {
            z.followed = followed;
        }
    }

    /// Makes `to` the owner of the card in `slot`, from now on and after the game (see
    /// [CR 407.3]): "These are the only cards that can add or remove cards from the ante zone or
    /// change a card's owner." Nothing for a token, which is no card, and for a card that `to`
    /// owns already.
    ///
    /// The card stays the same object in the same zone, and no event happens. A card in a hand,
    /// library or graveyard is `to`'s from then on, on top of the pile: the caller moves it on at
    /// once, so no player sees that state. A permanent or a spell keeps its controller, since a
    /// change of owner is no change of control.
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when the new owner's library or graveyard has no room.
    ///
    /// [CR 407.3]: https://yawgatog.com/resources/magic-rules/#R4073
    #[cold]
    #[inline(never)]
    pub fn set_card_owner(&mut self, slot: L::Slot, to: Seat) -> Result<(), Full> {
        debug_assert!(
            !self.shares_zones(),
            "a card of a shared deck changed owner for good"
        );
        let first = self.first_owner(slot);
        let o = self.object(slot);
        let (zone, token) = (o.zone, o.is_token());
        let phased_out = o.flags.has(Flag::PhasedOut);
        let Some(from) = o.owner.filter(|&from| !token && from != to) else {
            return Ok(());
        };
        let Some(z) = self.ante.get_mut() else {
            return Ok(());
        };
        z.given.insert(slot);
        match zone {
            Zone::Library => {
                self.zones.library.push(to.index(), slot)?;
                self.zones.library.remove_item(from.index(), slot);
            }
            Zone::Graveyard => {
                self.zones.graveyard.push(to.index(), slot)?;
                self.zones.graveyard.remove_item(from.index(), slot);
            }
            Zone::Hand
            | Zone::Battlefield
            | Zone::Exile
            | Zone::Stack
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Command
            | Zone::Outside
            | Zone::Ante => {}
        }
        // A phased-out permanent is in no player's set (`crate::phasing`).
        if zone.index() < Zone::OWNED && !phased_out {
            self.zones.members[from.index()][zone.index()].remove(slot);
            self.zones.members[to.index()][zone.index()].insert(slot);
        }
        let o = self.object_mut(slot);
        o.owner = Some(to);
        if !matches!(zone, Zone::Battlefield | Zone::Stack) {
            o.base_controller = to;
        }
        self.set_first_owner(slot, first);
        // The layers may read who owns a card, or how many cards a player has in a zone.
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// The card in `slot` leaves the game with its owner. Another object may take a slot of the shared pool, so the change of its owner is kept apart from the slot.
    #[cold]
    #[inline(never)]
    fn note_owned_card_gone(&mut self, slot: L::Slot) {
        if !matches!(slot.place(), SlotPlace::Pool(_)) {
            return;
        }
        let (card, owner) = (self.card_really_is(slot), self.object(slot).owner);
        if let Some(from) = self.ante.get().and_then(|z| z.original_of(slot))
            && let Some(to) = owner
            && let Some(z) = self.ante.get_mut()
        {
            z.set_original(slot, None);
            z.gone.push(CardTransfer { card, from, to });
        }
    }

    /// Carries who first owned each card over from `previous`, the game that restarts into this
    /// one (see [CR 728.2]): "Ownership of cards in the new game doesn't change, regardless of
    /// their location when the new game begins."
    ///
    /// [CR 728.2]: https://yawgatog.com/resources/magic-rules/#R7282
    pub(crate) fn keep_first_owners(&mut self, previous: &Self) {
        if previous.owners_changed()
            && let Some(from) = previous.ante.get()
            && let Some(to) = self.ante.get_mut()
        {
            *to = AnteZone {
                cards: Bitboard::EMPTY,
                followed: Vec::new(),
                ..from.clone()
            };
        }
    }

    /// Forgets the first owner of each card that is not in this subgame, once it is dealt from
    /// its main game's libraries, and the changes of owner that ended before it began.
    pub(crate) fn forget_first_owners_outside(&mut self) {
        if self.owners_changed() {
            let objects = &self.objects;
            if let Some(z) = self.ante.get_mut() {
                z.original
                    .retain(|&(slot, _)| objects[slot.index()].owner.is_some());
                z.gone.clear();
            }
        }
    }

    /// Gives each card whose owner changed in this subgame, which has ended, its new owner in the
    /// main game, before the main game resumes. `winner` owns the cards in the subgame's ante zone
    /// (see [CR 407.2]); with no winner, they stay their owners'. The new owner has the card in
    /// their main-game library (see [CR 730.5]): "At the end of a subgame, each player takes all
    /// traditional cards they own that are in the subgame other than those in the subgame command
    /// zone, puts them into their main-game library, then shuffles them." A commander from the
    /// command zone stays there (see CR 730.5c).
    ///
    /// The cards that the subgame took never left the main game's libraries
    /// ([`State::enter_subgame`]), where they have other slots than in the subgame, which was
    /// shuffled. So a card is found there by its identity and first owner. Two such cards are
    /// alike, as the library is shuffled next. The lowest is taken and goes to the bottom, so that
    /// the suspended effect, which runs again from its start, finds the tops of the libraries as
    /// they were.
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when a library has no room.
    ///
    /// [CR 407.2]: https://yawgatog.com/resources/magic-rules/#R4072
    /// [CR 730.5]: https://yawgatog.com/resources/magic-rules/#R7305
    #[cold]
    #[inline(never)]
    pub fn keep_subgame_owners(&mut self, winner: Option<Seat>) -> Result<(), Full> {
        let (Some(outer), Some(ante)) = (self.outer.get(), self.ante.get()) else {
            return Ok(());
        };
        // Each card of the subgame: what it is, who first owned it and who owns it now.
        let mut held: Vec<(L::Card, Seat, Seat)> = L::Slot::all()
            .filter(|&slot| match outer.object(slot).zone {
                Zone::Library => !self.object(slot).is_token() && !self.is_emblem(slot),
                Zone::Command => outer.is_commander(slot),
                Zone::Hand
                | Zone::Battlefield
                | Zone::Graveyard
                | Zone::Exile
                | Zone::Stack
                | Zone::Nowhere
                | Zone::Merged
                | Zone::Outside
                | Zone::Ante => false,
            })
            .filter_map(|slot| {
                let to = self.owner_after(slot, winner)?;
                Some((self.card_really_is(slot), self.first_owner(slot)?, to))
            })
            .collect();
        held.extend(ante.gone.iter().map(|gone| (gone.card, gone.from, gone.to)));
        let mut taken: Vec<(L::Slot, L::Card, Seat, Seat)> = (outer.seated().in_seat_order())
            .flat_map(|player| outer.library(player).iter().rev().copied())
            .chain(
                outer
                    .command_zone()
                    .iter()
                    .filter(|&slot| outer.is_commander(slot)),
            )
            .filter_map(|slot| {
                let (first, owner) = (outer.first_owner(slot)?, outer.object(slot).owner?);
                Some((slot, outer.card_really_is(slot), first, owner))
            })
            .collect();
        // The cards whose owner is who it was, top first, and then the rest from the bottom up.
        taken.retain(|&(_, card, first, owner)| {
            let same = held.iter().position(|&held| held == (card, first, owner));
            same.map(|at| held.swap_remove(at)).is_none()
        });
        let outer = self.outer.get_mut().expect("the game just read");
        for &(slot, card, first, _) in taken.iter().rev() {
            // A card that left the subgame with the player who owned it is not among them.
            let Some(at) = held
                .iter()
                .position(|held| (held.0, held.1) == (card, first))
            else {
                continue;
            };
            let (_, _, to) = held.swap_remove(at);
            outer.set_card_owner(slot, to)?;
            if outer.object(slot).zone == Zone::Library {
                outer.zones.library.remove_item(to.index(), slot);
                outer.zones.library.insert(to.index(), 0, slot)?;
            }
        }
        Ok(())
    }

    /// Who owns the card in `slot` once the game has ended with `winner` as its winner: the
    /// winner, for a card in the ante zone (see CR 407.2), and otherwise its owner.
    fn owner_after(&self, slot: L::Slot, winner: Option<Seat>) -> Option<Seat> {
        let o = self.object(slot);
        let owner = o.owner?;
        Some(match winner {
            Some(winner) if o.zone == Zone::Ante => winner,
            _ => owner,
        })
    }

    /// The cards whose owner this game, which has ended, changed, by slot: the cards in the ante
    /// zone, which are the winner's (see [CR 407.2]), and those that an effect gave another owner.
    /// Empty while the game goes on, and in a game not played for ante. A draw has no winner, so
    /// the ante stays its owners'. A card that left the game with its new owner may come last.
    ///
    /// It names cards and not slots or copies, since which copy of a card has which slot is dealt
    /// at random. A card that came from a sideboard is among them, and a token or a copy never is.
    ///
    /// [CR 407.2]: https://yawgatog.com/resources/magic-rules/#R4072
    pub fn settlement(&self) -> Vec<CardTransfer<L::Card>> {
        let (Some(outcome), Some(z), false) = (self.outcome, self.ante.get(), self.in_subgame())
        else {
            return Vec::new();
        };
        let winner = match outcome {
            Outcome::Win(winner) => Some(winner),
            Outcome::Draw | Outcome::Stalled(_) => None,
        };
        let mut slots = z.cards;
        for &(slot, _) in &z.original {
            slots.insert(slot);
        }
        (slots.iter())
            .filter(|&slot| !self.object(slot).is_token())
            .filter_map(|slot| {
                Some(CardTransfer {
                    card: self.card_really_is(slot),
                    from: self.first_owner(slot)?,
                    to: self.owner_after(slot, winner)?,
                })
            })
            .chain(z.gone.iter().copied())
            .filter(|transfer| transfer.from != transfer.to)
            .collect()
    }

    /// Whether layout `M` holds this game's ante zone: one without the store holds only a game
    /// in which nothing is in it and no card has changed owner.
    pub(crate) fn ante_fits<M: Layout>(&self) -> Result<(), Misfit> {
        if !State::<M>::KEEPS_ANTE && self.ante.get().is_some_and(|z| !z.is_empty()) {
            return Err(Misfit::Ante);
        }
        Ok(())
    }

    /// The ante zone's invariants: its cards are exactly the objects whose zone is the ante
    /// zone, and a first owner is recorded only for a card that somebody else owns now.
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
        )?;
        for &(slot, first) in self.ante.get().map_or(&[][..], |z| &z.original) {
            let o = self.object(slot);
            check(
                !o.is_token() && o.owner().is_some_and(|owner| owner != first),
                "a first owner recorded for a card that has not changed owner",
                Some(At::Slot(slot.index())),
            )?;
        }
        Ok(())
    }
}
