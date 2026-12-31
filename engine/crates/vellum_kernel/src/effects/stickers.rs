//! The stickers on objects and the sheets they come from ([CR 123.1]): "A sticker is a marker placed
//! on an object that modifies its characteristics and/or interacts with a rule, ability, or
//! effect. Stickers are not objects. Notably, a sticker is not a counter or a token. Changes to an
//! object from stickers are not part of its copiable values."
//!
//! A sheet a player has access to is an effect on that player ([`Payload::Sheet`]), which lasts all
//! game. A sticker on an object is an effect on that object ([`Payload::Sticker`]) that names the
//! sheet by its place among the owner's. So a sticker is available while no effect has it: nothing
//! else is kept, a rewound state has the right ones, and no copy of an object takes any.
//!
//! What the stores hold about an object ends as the object moves, but stickers do not ([CR 123.5]):
//! "Stickers on an object are not retained as that object moves to a hidden zone. Stickers are
//! retained as that object moves to a public zone and continue to apply to the new object it
//! becomes in that zone; this is an exception to rule 400.7." [`State::move_object`] takes them
//! along: their entries are on no object while it moves ([`State::lift_stickers`]) and then on the
//! object it became ([`State::land_stickers`]). In a game with no sticker placed, everything here is one
//! AND of the store's kinds.
//!
//! Implements: CR 123.1, CR 123.4, CR 123.5 only, CR 123.5a, CR 123.5b, CR 123.8 only
//!
//! [CR 123.1]: https://yawgatog.com/resources/magic-rules/#R1231
//! [CR 123.5]: https://yawgatog.com/resources/magic-rules/#R1235

use vellum_card::{
    NameMetric, SheetId, StickerDef, StickerFace, StickerId, StickerKind, Subtype, Types,
};

use super::{Affects, Continuous, ContinuousEffect, Kinds, Payload};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::{CardId as _, Seat};
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::query::Copiable;
use crate::state::{State, Zone};
use crate::store::{Duration, Ended};
use crate::table::GameTable;

mod abilities;

pub use abilities::StickerGrant;

/// A sticker on an object.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub id: StickerId,
    /// The sheet it is from.
    pub sheet: SheetId,
    /// Of a name sticker, how many words of the object's name were before it as it was placed
    /// (see CR 123.6c).
    pub after: u16,
    pub timestamp: u16,
}

impl Placed {
    /// What is printed on it, and its cost.
    pub fn printed(self) -> StickerDef {
        self.sheet.sticker(self.id.slot)
    }

    /// What `metric` counts on it, where `chosen` is the letter chosen before, if any: zero for a
    /// sticker that is no name sticker.
    pub fn counted(self, metric: NameMetric, chosen: Option<u8>) -> usize {
        match self.printed().face {
            StickerFace::Name(words) => metric.of(words, chosen),
            StickerFace::Art(_) | StickerFace::Ability(_) | StickerFace::PowerToughness(..) => 0,
        }
    }
}

/// A power and toughness sticker on a permanent.
#[derive(Clone, Copy, Debug)]
pub struct StickeredSize<L: Layout> {
    pub slot: L::Slot,
    /// The card that placed it.
    pub source: L::Card,
    pub timestamp: u16,
    pub power: L::Pt,
    pub toughness: L::Pt,
}

/// Whether `e` is a sticker on the object in `slot`.
fn is_on<L: Layout>(e: &ContinuousEffect<L>, slot: L::Slot) -> bool {
    matches!(e.payload, Payload::Sticker { .. })
        && matches!(e.affected, Affects::Object { slot: on, .. } if on == slot)
}

impl<L: Layout> super::Effects<L> {
    /// Which player has a sheet, for a checkpoint of the board, which can't say it.
    pub(super) fn sheet_words(&self) -> Option<String> {
        let mut entries = self.of(Kinds::STICKER).iter();
        entries.find_map(|e| match (e.affected, e.payload) {
            (Affects::Player(player), Payload::Sheet { sheet, .. }) => {
                Some(format!("sticker sheet {sheet} of player {}", player.get()))
            }
            _ => None,
        })
    }
}

impl<L: Layout> State<L> {
    /// Whether any player has a sticker sheet: one AND.
    #[inline]
    pub fn has_sheets(&self) -> bool {
        !self.effects.of(Kinds::STICKER).is_empty()
    }

    /// Keeps the stickers on `object`, a permanent about to leave the battlefield, as part of
    /// its last-known information (see CR 608.2h).
    ///
    /// # Errors
    ///
    /// When the effects have no room.
    #[cold]
    #[inline(never)]
    pub(crate) fn keep_known_stickers(&mut self, object: ObjectRef<L>) -> Result<(), Full> {
        let Some(owner) = self.object(object.slot).owner() else {
            return Ok(());
        };
        for placed in self.stickers(object.slot) {
            let known = Continuous::KnownSticker(object, owner, placed.id);
            self.start_effect(L::Card::FIRST, known, Duration::Indefinite)?;
        }
        Ok(())
    }

    /// Ends the kept stickers of the permanents that have no last-known row any more.
    #[cold]
    #[inline(never)]
    pub(crate) fn forget_known_stickers(&mut self) {
        let rows = &self.last_known;
        let done = self.effects.end(|e| {
            if let Payload::KnownSticker { of, .. } = e.payload {
                rows.iter().any(|row| row.object() == of)
            } else {
                true
            }
        });
        self.settle_ended(done);
    }

    /// The stickers that `object`, a permanent that has left the battlefield, had on it when it
    /// was last there (see CR 608.2h).
    pub fn last_known_stickers(&self, object: ObjectRef<L>) -> impl Iterator<Item = Placed> + '_ {
        (self.effects.of(Kinds::STICKER).iter()).filter_map(move |e| {
            let Payload::KnownSticker { of, owner, id } = e.payload else {
                return None;
            };
            let (_, sheet) = self.sheets(owner).find(|&(place, _)| place == id.sheet)?;
            (of == object).then_some(Placed {
                id,
                sheet,
                after: 0,
                timestamp: e.timestamp,
            })
        })
    }

    /// Gives `player` one more sheet to play with (see [CR 123.2c]): "Each player has access to only
    /// the stickers on the chosen sheets during the game, and those sticker sheets remain
    /// revealed."
    ///
    /// # Errors
    ///
    /// When the effects have no room.
    ///
    /// [CR 123.2c]: https://yawgatog.com/resources/magic-rules/#R1232c
    pub fn give_sheet(&mut self, player: Seat, sheet: SheetId) -> Result<(), Full> {
        let place = u8::try_from(self.sheets(player).count()).map_err(|_| Full::here())?;
        let sheet = Continuous::Sheet(player, place, sheet.number());
        // No card gives a sheet.
        self.start_effect(L::Card::FIRST, sheet, Duration::Indefinite)
    }

    /// The sheets `player` plays with, each with its place among them.
    pub fn sheets(&self, player: Seat) -> impl Iterator<Item = (u8, SheetId)> + '_ {
        (self.effects.of(Kinds::STICKER).iter()).filter_map(move |e| {
            if let Payload::Sheet { instance, sheet } = e.payload
                && e.affected == Affects::Player(player)
            {
                Some((instance, SheetId::new(sheet)))
            } else {
                None
            }
        })
    }

    /// The stickers on the object in `slot`, in timestamp order.
    #[cold]
    #[inline(never)]
    pub fn stickers(&self, slot: L::Slot) -> Vec<Placed> {
        let Some(owner) = self.object(slot).owner() else {
            return Vec::new();
        };
        let mut placed: Vec<Placed> = (self.effects.of(Kinds::STICKER).iter())
            .filter(|e| is_on(e, slot))
            .filter_map(|e| {
                let Payload::Sticker { id, after } = e.payload else {
                    return None;
                };
                let (_, sheet) = self.sheets(owner).find(|&(place, _)| place == id.sheet)?;
                Some(Placed {
                    id,
                    sheet,
                    after,
                    timestamp: e.timestamp,
                })
            })
            .collect();
        crate::sorting::by(&mut placed, |a, b| a.timestamp.cmp(&b.timestamp));
        placed
    }

    /// What `metric` counts on the name stickers on the object in `slot`, for a static ability,
    /// which has no letter chosen before.
    pub fn counted_on_stickers(&self, slot: L::Slot, metric: NameMetric) -> usize {
        (self.stickers(slot).iter())
            .map(|sticker| sticker.counted(metric, None))
            .sum()
    }

    /// Whether the object in `slot` is stickered ([CR 123.4]), or with `kind`, whether it has a
    /// sticker of that kind: "An object is “stickered” if it currently has any kind of sticker on
    /// it."
    ///
    /// [CR 123.4]: https://yawgatog.com/resources/magic-rules/#R1234
    #[inline]
    pub fn is_stickered(&self, slot: L::Slot, kind: Option<StickerKind>) -> bool {
        self.has_sheets()
            && self.keyed.contains(slot)
            && (self.stickers(slot).iter())
                .any(|p| kind.is_none_or(|kind| p.printed().face.kind() == kind))
    }

    /// The stickers on `player`'s sheets that are on no object they own, in printed order (see
    /// [CR 123.3]): "that player chooses a sticker that is not currently on any objects they own
    /// from among the stickers they have access to".
    ///
    /// [CR 123.3]: https://yawgatog.com/resources/magic-rules/#R1233
    pub fn unused_stickers(&self, player: Seat) -> Vec<(StickerId, StickerDef)> {
        let used: Vec<StickerId> = (self.effects.of(Kinds::STICKER).iter())
            .filter_map(|e| match (e.affected, e.payload) {
                (Affects::Object { slot, .. }, Payload::Sticker { id, .. })
                    if self.object(slot).owner() == Some(player) =>
                {
                    Some(id)
                }
                _ => None,
            })
            .collect();
        (self.sheets(player))
            .flat_map(|(sheet, printed)| {
                (0..SheetId::SLOTS)
                    .map(move |slot| (StickerId { sheet, slot }, printed.sticker(slot)))
            })
            .filter(|(id, _)| !used.contains(id))
            .collect()
    }

    /// Puts the sticker `id` of its owner's on `object`, with a new timestamp (see [CR 613.7k]):
    /// "A sticker receives a new timestamp each time it’s put on an object." The card `source` said
    /// to. The layer results are stale from here. The object is not a stack of tokens.
    ///
    /// # Errors
    ///
    /// When the effects have no room.
    ///
    /// [CR 613.7k]: https://yawgatog.com/resources/magic-rules/#R6137k
    #[cold]
    #[inline(never)]
    pub fn put_sticker(
        &mut self,
        source: L::Card,
        object: ObjectRef<L>,
        id: StickerId,
        after: u16,
    ) -> Result<(), Full> {
        debug_assert_eq!(self.multiplicity(object.slot), 1);
        let sticker = Continuous::Sticker(object, id, after);
        self.start_effect(source, sticker, Duration::Indefinite)?;
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// The power and toughness that the latest power and toughness sticker on the object in `slot`
    /// sets ([CR 123.8]): "If more than one power and toughness sticker is on a creature, use
    /// timestamp order to determine which one takes precedence".
    ///
    /// [CR 123.8]: https://yawgatog.com/resources/magic-rules/#R1238
    fn sticker_size(&self, slot: L::Slot) -> Option<(L::Pt, L::Pt)> {
        (self.stickers(slot).iter().rev()).find_map(|p| size::<L>(*p))
    }

    /// [`State::sticker_size`] of a card or a spell with the copiable `values`, if it is a creature
    /// or Vehicle card ([CR 123.8]): "A power and toughness sticker on a creature or on a
    /// creature or Vehicle card in a zone other than the battlefield sets that object’s power and
    /// toughness to the values printed on that sticker". With no sheet in the game, one AND.
    ///
    /// [CR 123.8]: https://yawgatog.com/resources/magic-rules/#R1238
    #[inline]
    pub(crate) fn sticker_size_elsewhere(
        &self,
        t: &GameTable,
        slot: L::Slot,
        values: Copiable<L>,
    ) -> Option<(L::Pt, L::Pt)> {
        if !self.has_sheets() || !self.keyed.contains(slot) {
            return None;
        }
        let sized = values.types(t).contains(Types::CREATURE)
            || (values.subtypes(t)).contains(t.subtypes(), Subtype::Vehicle);
        if sized { self.sticker_size(slot) } else { None }
    }

    /// The power and toughness stickers on permanents, for layer 7b. With no sheet in the game, one AND.
    pub fn permanents_stickered_sizes(&self) -> impl Iterator<Item = StickeredSize<L>> + '_ {
        (self.effects.of(Kinds::STICKER).iter()).filter_map(|e| {
            let (Affects::Object { slot, .. }, Payload::Sticker { id, .. }) =
                (e.affected, e.payload)
            else {
                return None;
            };
            let o = self.object(slot);
            if !o.on_battlefield() {
                return None;
            }
            let (_, sheet) = self.sheets(o.owner()?).find(|&(at, _)| at == id.sheet)?;
            let StickerFace::PowerToughness(power, toughness) = sheet.sticker(id.slot).face else {
                return None;
            };
            Some(StickeredSize {
                slot,
                source: e.source,
                timestamp: e.timestamp,
                power: pt::<L>(power),
                toughness: pt::<L>(toughness),
            })
        })
    }

    /// Gives the stickers on the object in `slot`, which just got a new timestamp, new ones in the
    /// same order (see [CR 613.7k]): "If the object a sticker is on receives a new timestamp, the
    /// sticker receives a new timestamp immediately after that one." With no sheet in the game, one
    /// AND.
    ///
    /// [CR 613.7k]: https://yawgatog.com/resources/magic-rules/#R6137k
    #[inline]
    pub fn restamp_stickers(&mut self, slot: L::Slot) {
        if self.has_sheets() && self.keyed.contains(slot) {
            self.restamp_now(slot);
        }
    }

    #[cold]
    #[inline(never)]
    fn restamp_now(&mut self, slot: L::Slot) {
        let placed = self.stickers(slot);
        self.restamp_stickers_of(slot, &placed);
    }

    /// Gives these stickers on the object in `slot` new timestamps, in this order.
    pub(crate) fn restamp_stickers_of(&mut self, slot: L::Slot, placed: &[Placed]) {
        for sticker in placed {
            let timestamp = self.take_timestamp();
            self.set_sticker_timestamp(slot, sticker.id, timestamp);
        }
    }

    /// Has the name sticker `id` on the object in `slot` go after the first `after` words of its name
    /// (see CR 123.6b), as that object's controller chooses while it is placed. The layer results
    /// are stale from here.
    pub fn set_sticker_position(&mut self, slot: L::Slot, id: StickerId, after: u16) {
        for e in self.effects.entries.as_mut_slice() {
            if is_on(e, slot)
                && let Payload::Sticker {
                    id: other,
                    after: position,
                } = &mut e.payload
                && *other == id
            {
                *position = after;
            }
        }
        self.flags.derived_dirty = true;
    }

    fn set_sticker_timestamp(&mut self, slot: L::Slot, id: StickerId, timestamp: u16) {
        for e in self.effects.entries.as_mut_slice() {
            if is_on(e, slot)
                && matches!(e.payload, Payload::Sticker { id: other, .. } if other == id)
            {
                e.timestamp = timestamp;
            }
        }
    }

    /// Orders the timestamps of the permanents of `order`, which entered together, and of their
    /// stickers, as [`State::order_timestamps`] does: each permanent's stickers come right after
    /// it (see CR 613.7k). False with no sheet in the game, when it does nothing.
    #[inline]
    pub(crate) fn order_with_stickers(&mut self, order: &[L::Slot]) -> bool {
        if !self.has_sheets() {
            return false;
        }
        self.order_with_stickers_now(order);
        true
    }

    #[cold]
    #[inline(never)]
    fn order_with_stickers_now(&mut self, order: &[L::Slot]) {
        let stickers: Vec<Vec<Placed>> = order.iter().map(|&slot| self.stickers(slot)).collect();
        let mut timestamps: Vec<u16> = (order.iter().zip(&stickers))
            .flat_map(|(&slot, on)| {
                std::iter::once(self.object(slot).timestamp).chain(on.iter().map(|p| p.timestamp))
            })
            .collect();
        crate::sorting::sort(&mut timestamps);
        let mut next = timestamps.into_iter();
        for (&slot, on) in order.iter().zip(&stickers) {
            self.object_mut(slot).timestamp = next.next().expect("one for each permanent");
            for placed in on {
                let timestamp = next.next().expect("one for each sticker");
                self.set_sticker_timestamp(slot, placed.id, timestamp);
            }
        }
    }

    /// Ends what the stores hold about the object in `slot`, which moves to `to`, but for its
    /// stickers where they go along: with an object in a public zone, and, `parted`, with one of
    /// the cards of a merged permanent that goes to a public zone though its own card does not,
    /// which is a token that ceases to exist or a card in a hidden zone (see CR 123.5). Whether any
    /// do.
    pub(crate) fn forget_but_stickers(
        &mut self,
        slot: L::Slot,
        to: Zone,
        parted: bool,
    ) -> Result<bool, Full> {
        let kept = to.is_public() || parted;
        let lifted = self.has_sheets() && self.lift_stickers(slot, kept);
        self.forget_moved_object(slot, to)?;
        Ok(lifted)
    }

    /// Takes the stickers off the object in `slot`, which leaves its zone, so that what the stores
    /// hold about it can end without them. With `kept`, they stay in the store on no object until
    /// [`State::land_stickers`], and so does what is still to be asked of them
    /// ([`State::sticker_split`]). Otherwise they end with the object. Whether any are kept.
    #[cold]
    #[inline(never)]
    fn lift_stickers(&mut self, slot: L::Slot, kept: bool) -> bool {
        let about = |e: &ContinuousEffect<L>| matches!(e.affected, Affects::Object { slot: on, .. } if on == slot);
        if !kept {
            // No card may have the stickers of an object that has none any more.
            let gone = |e: &ContinuousEffect<L>| matches!(e.payload, Payload::StickerHeir(holder) if holder.slot == slot);
            if self.effects.of(Kinds::STICKER).iter().any(gone) {
                let done = self.effects.end(|e| !gone(e));
                self.settle_ended(done);
            }
            return false;
        }
        let mut lifted = false;
        for e in self.effects.entries.as_mut_slice() {
            if about(e) && matches!(e.payload, Payload::Sticker { .. } | Payload::StickerHeir(_)) {
                e.affected = Affects::Game;
                lifted = true;
            }
        }
        lifted
    }

    /// Puts what [`State::lift_stickers`] kept on the object now in `slot`, with new timestamps in
    /// the order they had (see [CR 613.7k]): "If an object has more than one sticker on it as it
    /// enters a zone or becomes part of a merged permanent, the relative timestamp order of those
    /// stickers remains unchanged." A card that may have this object's stickers instead still may.
    ///
    /// [CR 613.7k]: https://yawgatog.com/resources/magic-rules/#R6137k
    #[cold]
    #[inline(never)]
    pub(crate) fn land_stickers(&mut self, slot: L::Slot) {
        let now = self.object_ref(slot);
        for e in self.effects.entries.as_mut_slice() {
            if e.affected == Affects::Game
                && matches!(e.payload, Payload::Sticker { .. } | Payload::StickerHeir(_))
            {
                e.affected = Affects::object(now);
            }
            if let Payload::StickerHeir(holder) = &mut e.payload
                && holder.slot == slot
            {
                *holder = now;
            }
        }
        self.keyed.insert(slot);
        self.restamp_now(slot);
        self.flags.derived_dirty = true;
    }

    /// Puts the stickers on the object in `component`, which is about to become part of the
    /// permanent `onto`, on that permanent ([CR 123.5b]): "If an object with a sticker on it
    /// becomes a component of a merged permanent on the battlefield, that sticker is on that merged
    /// permanent." A melded permanent has those of both its cards ([CR 123.5a]). They get new timestamps after those already there (see
    /// CR 613.7k). With no sheet in the game, one AND.
    ///
    /// [CR 123.5a]: https://yawgatog.com/resources/magic-rules/#R1235a
    /// [CR 123.5b]: https://yawgatog.com/resources/magic-rules/#R1235b
    #[inline]
    pub(crate) fn join_stickers(&mut self, component: L::Slot, onto: L::Slot) {
        if self.has_sheets() && self.keyed.contains(component) {
            self.join_stickers_now(component, onto);
        }
    }

    #[cold]
    #[inline(never)]
    fn join_stickers_now(&mut self, component: L::Slot, onto: L::Slot) {
        self.restamp_now(component);
        let to = self.object_ref(onto);
        let mut moved = false;
        for e in self.effects.entries.as_mut_slice() {
            if is_on(e, component) {
                e.affected = Affects::object(to);
                moved = true;
            }
        }
        if moved {
            // The component may be keyed by nothing else now.
            self.settle_ended(Ended {
                any: true,
                ..Ended::default()
            });
            self.flags.derived_dirty = true;
        }
    }

    /// Says where the stickers of the merged or melded permanent whose own card is in `slot` are
    /// until its owner chooses, once its `others` have moved after it: they stay on its own card, or
    /// are on the first of the others in a public zone if its own card is in none. Only cards in
    /// a public zone may keep them. Nothing unless stickers `lifted` from it.
    ///
    /// # Errors
    ///
    /// When the effects have no room.
    #[cold]
    #[inline(never)]
    pub(crate) fn split_stickers(
        &mut self,
        slot: L::Slot,
        lifted: bool,
        others: &[L::Slot],
    ) -> Result<(), Full> {
        if !lifted {
            return Ok(());
        }
        let holder = if self.object(slot).zone().is_public() {
            slot
        } else {
            let public = |&&card: &&L::Slot| self.object(card).zone().is_public();
            let Some(&first) = others.iter().find(public) else {
                return Ok(());
            };
            self.land_stickers(first);
            first
        };
        self.note_sticker_heirs(holder, others)
    }

    /// Notes that each of `others`, the cards that the merged or melded permanent became with the
    /// card in `holder`, may have its stickers instead, until the rules have asked the owner
    /// ([`State::sticker_split`], see [CR 123.5c]): "Its owner chooses which of the objects it
    /// becomes in its new zone retains any stickers that are on it."
    ///
    /// # Errors
    ///
    /// When the effects have no room.
    ///
    /// [CR 123.5c]: https://yawgatog.com/resources/magic-rules/#R1235c
    fn note_sticker_heirs(&mut self, holder: L::Slot, others: &[L::Slot]) -> Result<(), Full> {
        let from = self.object_ref(holder);
        for &other in others {
            if other != holder && self.object(other).zone().is_public() {
                let heir = Continuous::StickerHeir(self.object_ref(other), from);
                self.start_effect(L::Card::FIRST, heir, Duration::Indefinite)?;
            }
        }
        Ok(())
    }

    /// The first merged or melded permanent that became several cards in a public zone with its
    /// stickers on one of them, whose owner has not yet said which keeps them (see CR 123.5c):
    /// the card that has them now, and all that could. With no sheet in the game, one AND.
    #[inline]
    pub fn sticker_split(&self) -> Option<(L::Slot, Bitboard<L::Slot>)> {
        if self.has_sheets() {
            self.sticker_split_now()
        } else {
            None
        }
    }

    #[cold]
    #[inline(never)]
    fn sticker_split_now(&self) -> Option<(L::Slot, Bitboard<L::Slot>)> {
        let heirs = || {
            (self.effects.of(Kinds::STICKER).iter()).filter_map(|e| match (e.affected, e.payload) {
                (Affects::Object { slot, .. }, Payload::StickerHeir(from)) => Some((slot, from)),
                _ => None,
            })
        };
        // Of several, the first owner's in turn order (see CR 101.4).
        let place = |slot: L::Slot| {
            let owner = self.object(slot).owner();
            (self.players_in_turn_order(self.players())).position(|player| Some(player) == owner)
        };
        let (_, holder) = heirs().min_by_key(|&(_, from)| place(from.slot))?;
        let mut cards = Bitboard::single(holder.slot);
        for (slot, from) in heirs() {
            if from == holder {
                cards.insert(slot);
            }
        }
        Some((holder.slot, cards))
    }

    /// Has the card in `keeper`, one of those of [`State::sticker_split`], keep the stickers that
    /// the card in `holder` has now, which settles that question.
    pub fn settle_sticker_split(&mut self, holder: L::Slot, keeper: L::Slot) {
        let done = (self.effects)
            .end(|e| !matches!(e.payload, Payload::StickerHeir(other) if other.slot == holder));
        self.settle_ended(done);
        if keeper != holder {
            self.join_stickers(holder, keeper);
        }
    }

    /// Whether the stickers on the object in `slot` are older than those on `other`, by the first of
    /// each. The two went to exile one after the other, so all of one's are.
    fn stickered_before(&self, slot: L::Slot, other: L::Slot) -> bool {
        let first = |slot| self.stickers(slot).first().map(|placed| placed.timestamp);
        matches!((first(slot), first(other)), (Some(a), Some(b)) if a < b)
    }

    /// Whether the stickers of the card in `component` come before those of `onto`, which it is
    /// about to be melded with, once they are on one permanent ([CR 123.5a]): "They maintain
    /// their relative timestamp order." Read while both are in exile. With no sheet in the game,
    /// one AND.
    ///
    /// [CR 123.5a]: https://yawgatog.com/resources/magic-rules/#R1235a
    #[inline]
    pub fn melds_older_stickers(&self, component: L::Slot, onto: L::Slot) -> bool {
        self.has_sheets() && self.stickered_before(component, onto)
    }
}

fn pt<L: Layout>(printed: i16) -> L::Pt {
    use crate::layout::Number as _;
    L::Pt::saturating_from_i64(printed.into())
}

/// The values of `placed`, if it is a power and toughness sticker.
fn size<L: Layout>(placed: Placed) -> Option<(L::Pt, L::Pt)> {
    if let StickerFace::PowerToughness(power, toughness) = placed.printed().face {
        Some((pt::<L>(power), pt::<L>(toughness)))
    } else {
        None
    }
}
