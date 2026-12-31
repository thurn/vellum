//! The object mutators: one for each thing the rules do to an object where it stands (the
//! crate's contract, "Mutators"). Each makes the whole change. One whose change a player can
//! see returns the [`Event`] it caused, for the rules' pipeline to settle.
//!
//! A mutator trusts its caller on what the rules decide (that a reference is current, that
//! a permanent is untapped before it taps) and keeps what the state must agree on: the
//! combat flags with the combat reference, a face with its timestamp and who knows it,
//! `derived_dirty` where the layers read the field.
//!
//! Implements: none. The mutators update object records for actions selected by the rules.

mod doors;
mod merge;

use vellum_card::definition::Shape;
use vellum_card::{CounterKind, FaceIx, Types, Zone};

use crate::copiable::additions::Addition;
use crate::effects::Continuous;
use crate::event::{Event, Recipient};
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::layout::{Layout, Number, Queue};
use crate::memos::Memo;
use crate::object::{Attachment, AttackTarget, CombatRole, Flag, ObjectFlags, ObjectRef, SlotSet};
use crate::players::seated_entries;
use crate::query::Copiable;
use crate::reference::{Permanent, Spell};
use crate::state::State;
use crate::static_ability::Inputs;
use crate::store::Duration;
use crate::table::GameTable;

/// How a permanent enters the battlefield, as the rules decided once its replacement effects
/// applied (see [CR 614.12]): "Some replacement effects modify how a permanent enters the battlefield."
/// A record: the rules build one and [`State::arrive`] applies it.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrival<L: Layout> {
    pub tapped: bool,
    /// Put onto the battlefield attacking this player or planeswalker (see [CR 508.4]).
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    pub attacking: Option<AttackTarget<L>>,
    /// Under this player's control rather than its owner's.
    pub controller: Option<Seat>,
    /// The face up.
    pub face: FaceIx,
    /// Counters it enters with (see [CR 122.6]).
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    pub counters: Option<(CounterKind, L::Count)>,
    /// The object or player an Aura attaches to as it enters (see [CR 608.3c]).
    ///
    /// [CR 608.3c]: https://yawgatog.com/resources/magic-rules/#R6083c
    pub attach: Option<Attachment<L::Slot>>,
}

impl<L: Layout> State<L> {
    /// Taps or untaps a permanent (see [CR 701.26a]): "To tap a permanent, turn it sideways from an
    /// upright position."
    ///
    /// The layer results are stale from here while a static ability on the battlefield asks
    /// whether a permanent is tapped ([`Inputs::TAPPED`]).
    ///
    /// [CR 701.26a]: https://yawgatog.com/resources/magic-rules/#R70126a
    #[inline]
    #[must_use]
    pub fn set_tapped(&mut self, permanent: Permanent<L>, tapped: bool) -> Event<L> {
        let object = ObjectRef::from(permanent);
        self.object_mut(permanent.slot())
            .flags
            .set(Flag::Tapped, tapped);
        if self.layer_inputs.contains(Inputs::TAPPED) {
            self.flags.derived_dirty = true;
        }
        if tapped {
            Event::Tap { object, by: None }
        } else {
            Event::Untap { object }
        }
    }

    /// Whether a permanent has not been under its controller's control continuously since their
    /// most recent turn began, as one a player just gained control of has not (see [CR 302.6]).
    ///
    /// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
    #[inline]
    pub fn set_summoning_sick(&mut self, permanent: Permanent<L>, sick: bool) {
        let slot = permanent.slot();
        self.object_mut(slot).flags.set(Flag::SummoningSick, sick);
    }

    /// The per-turn reset of every permanent as `active`'s turn begins: theirs have now been under
    /// their control since their most recent turn began (see [CR 302.6]). Reads each permanent's
    /// controller, so the layer results must be current. What the Trackers store noted of the turn
    /// before went as the turn began ([`State::begin_turn`]).
    ///
    /// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
    #[inline]
    pub fn reset_permanents_for_turn(&mut self, active: Seat) {
        for i in 0..self.battlefield.len() {
            let slot = self.battlefield.as_slice()[i];
            if self.controller(slot) == active {
                self.object_mut(slot).flags.set(Flag::SummoningSick, false);
            }
        }
    }

    /// Deals damage to a permanent, by its types as the layers have them. [`Full`] if the
    /// creature's marked damage would overflow [`Layout::Count`].
    ///
    /// See [CR 120.3c](https://yawgatog.com/resources/magic-rules/#R1203c): "Damage dealt to a
    /// planeswalker causes that many loyalty counters to be removed from that planeswalker."
    ///
    /// See [CR 120.3e](https://yawgatog.com/resources/magic-rules/#R1203e): "Damage dealt to a creature
    /// by a source with neither wither nor infect causes that much damage to be marked on that
    /// creature."
    #[inline]
    pub fn mark_damage(
        &mut self,
        source: ObjectRef<L>,
        to: Permanent<L>,
        amount: L::Count,
        combat: bool,
    ) -> Result<Event<L>, Full> {
        self.mark_damage_from::<false, true>(source, to, amount, combat)
    }

    /// Deals damage from a source with infect or wither to a permanent, which marks none on a
    /// creature: the caller puts that many -1/-1 counters on it instead (see [CR 120.3d]):
    /// "Damage dealt to a creature by a source with wither and/or infect causes that source’s
    /// controller to put that many -1/-1 counters on that creature." Loyalty is removed from a
    /// planeswalker as for any damage (see CR 120.3c), and with `deathtouch` the permanent is
    /// recorded as dealt deathtouch damage for the next check (see CR 704.5h). Returns the same
    /// damage event as [`State::mark_damage`], since such damage is damage in all respects.
    ///
    /// [CR 120.3d]: https://yawgatog.com/resources/magic-rules/#R1203d
    #[cold]
    #[inline(never)]
    pub fn damage_as_counters(
        &mut self,
        source: ObjectRef<L>,
        to: Permanent<L>,
        amount: L::Count,
        combat: bool,
        deathtouch: bool,
    ) -> Result<Event<L>, Full> {
        if deathtouch {
            self.mark_damage_from::<true, false>(source, to, amount, combat)
        } else {
            self.mark_damage_from::<false, false>(source, to, amount, combat)
        }
    }

    /// Deals damage from a source with deathtouch and records it for the next check
    /// (see CR 704.5h). A later effect may change whether the permanent is a creature.
    pub fn mark_deathtouch_damage(
        &mut self,
        source: ObjectRef<L>,
        to: Permanent<L>,
        amount: L::Count,
        combat: bool,
    ) -> Result<Event<L>, Full> {
        self.mark_damage_from::<true, true>(source, to, amount, combat)
    }

    /// Deals damage to a permanent. `MARK` says whether damage dealt to a creature is marked
    /// on it, as it is from a source with neither wither nor infect.
    #[inline]
    fn mark_damage_from<const DEATHTOUCH: bool, const MARK: bool>(
        &mut self,
        source: ObjectRef<L>,
        to: Permanent<L>,
        amount: L::Count,
        combat: bool,
    ) -> Result<Event<L>, Full> {
        let types = self.derived(to.slot()).types;
        let o = self.object_mut(to.slot());
        let amount_count = amount;
        let next_damage = if MARK && types.contains(Types::CREATURE) {
            Some(o.damage.checked_add(amount_count).ok_or(Full::here())?)
        } else {
            None
        };
        let lost_loyalty = if types.contains(Types::PLANESWALKER) {
            let before = o.counters.loyalty;
            // Damage exceeding loyalty removes all remaining loyalty counters (see CR 120.3c).
            o.counters.loyalty = before.checked_sub(amount_count).unwrap_or(L::Count::ZERO);
            o.counters.loyalty != before
        } else {
            false
        };
        if let Some(damage) = next_damage {
            o.damage = damage;
        }
        if DEATHTOUCH && !amount.is_zero() {
            o.flags.set_deathtouch(true);
        }
        // Whether the planeswalker's own ability counts them takes the table to say
        // ([`State::layers_read_counters`]), so a permanent that counts its own counters of any
        // kind is enough.
        if lost_loyalty
            && (self.layer_inputs.contains(Inputs::ANY_COUNTERS)
                || self.layer_inputs.contains(Inputs::COUNTERS))
        {
            self.flags.derived_dirty = true;
        }
        Ok(Event::Damage {
            source,
            to: Recipient::Permanent(to.into()),
            amount,
            excess: L::Count::ZERO,
            combat,
            dealers: crate::event::Dealers::ONE,
        })
    }

    /// Leaves one loyalty counter on the permanent in `slot` when damage has just removed all of
    /// them, for an effect that says "instead all but one of those counters are removed"
    /// ([`vellum_card::Rewrite::LeaveOneLoyalty`]). The damage has already marked the layer results
    /// stale for the counters it removed.
    #[cold]
    #[inline(never)]
    pub fn leave_one_loyalty(&mut self, slot: L::Slot) {
        let loyalty = &mut self.object_mut(slot).counters.loyalty;
        if loyalty.is_zero() {
            *loyalty = L::Count::ONE;
        }
    }

    /// Consumes the deathtouch marks observed by a state-based action check (see CR 704.5h).
    /// Regular marked damage stays until cleanup or regeneration (see CR 120.6).
    pub fn clear_deathtouch_damage(&mut self, slots: crate::bitboard::Bitboard<L::Slot>) {
        for slot in slots.iter() {
            self.object_mut(slot).flags.set_deathtouch(false);
        }
    }

    /// Removes the damage marked on every permanent, as the cleanup step does (see [CR 514.2]): "all
    /// damage marked on permanents (including phased-out permanents) is removed".
    ///
    /// [CR 514.2]: https://yawgatog.com/resources/magic-rules/#R5142
    #[inline]
    pub fn clear_damage(&mut self) {
        for i in 0..self.battlefield.len() {
            let slot = self.battlefield.as_slice()[i];
            self.object_mut(slot).clear_damage();
        }
        if !self.phased_out.is_empty() {
            self.clear_phased_out_damage();
        }
        self.forget_marked_by(&|_| true);
    }

    /// [`State::clear_damage`] but for the permanents in `kept`, whose own ability says that
    /// "Damage isn't removed from this creature during cleanup steps." A phased-out permanent's
    /// abilities do nothing, so its damage is always removed.
    #[cold]
    #[inline(never)]
    pub fn clear_damage_except(&mut self, kept: crate::bitboard::Bitboard<L::Slot>) {
        for i in 0..self.battlefield.len() {
            let slot = self.battlefield.as_slice()[i];
            if !kept.contains(slot) {
                self.object_mut(slot).clear_damage();
            }
        }
        self.clear_phased_out_damage();
        self.forget_marked_by(&|slot| !kept.contains(slot));
    }

    /// Clears damage from the permanents kept outside the battlefield list during phasing.
    #[cold]
    #[inline(never)]
    fn clear_phased_out_damage(&mut self) {
        for slot in self.phased_out.iter() {
            self.object_mut(slot).clear_damage();
        }
    }

    /// Removes the damage marked on a permanent, as it regenerates (see [CR 120.6]):
    /// "All damage marked on a permanent is removed when it regenerates".
    ///
    /// [CR 120.6]: https://yawgatog.com/resources/magic-rules/#R1206
    #[inline]
    pub fn remove_damage(&mut self, permanent: Permanent<L>) {
        self.object_mut(permanent.slot()).clear_damage();
        self.forget_marked_by(&|slot| slot == permanent.slot());
    }

    /// Heals a permanent of the damage marked on it, for an effect that heals it without
    /// regenerating it ([`vellum_card::Rewrite::DealAndClearPriorDamage`]). That a source with
    /// deathtouch dealt it damage stays true until the next check (see [CR 704.5h]): it "has been
    /// dealt damage by a source with deathtouch since the last time state-based actions were
    /// checked".
    ///
    /// [CR 704.5h]: https://yawgatog.com/resources/magic-rules/#R7045h
    #[cold]
    #[inline(never)]
    pub fn heal_damage(&mut self, permanent: Permanent<L>) {
        self.object_mut(permanent.slot()).damage = L::Count::ZERO;
        self.forget_marked_by(&|slot| slot == permanent.slot());
    }

    /// Turns the face-down permanent in `slot` face up. It stays the same object, with its
    /// counters, damage and status, and does not enter again (see [CR 708.8]): "As a face-down
    /// permanent is turned face up, its copiable values revert to its normal copiable values. Any
    /// effects that have been applied to the face-down permanent still apply to the face-up
    /// permanent. Any abilities relating to the permanent entering the battlefield don't trigger
    /// and don't have any effect, because the permanent has already entered the battlefield."
    ///
    /// Every player has seen it (see CR 701.40b), and it gets a new timestamp (see [CR 613.7f]): "A
    /// permanent receives a new timestamp each time it turns face up or face down."
    ///
    /// A flipped card's alternative characteristics apply again (see [CR 710.2]): "Once a
    /// permanent is flipped, its normal name, text box, type line, power, and toughness don’t
    /// apply and the alternative versions of those characteristics apply instead."
    ///
    /// [CR 708.8]: https://yawgatog.com/resources/magic-rules/#R7088
    /// [CR 613.7f]: https://yawgatog.com/resources/magic-rules/#R6137f
    /// [CR 710.2]: https://yawgatog.com/resources/magic-rules/#R7102
    #[inline]
    pub fn turn_face_up(&mut self, t: &GameTable, permanent: Permanent<L>) {
        let slot = permanent.slot();
        let timestamp = self.take_timestamp();
        let copied = if self.object(slot).flags.has(Flag::Copy) {
            self.copied_face(slot)
        } else {
            None
        };
        let o = self.object_mut(slot);
        o.face = if let Some(face) = copied {
            face
        } else if o.flags.has(Flag::Flipped) && t.def(o.card).shape == Shape::Flip {
            FaceIx::BACK
        } else if t.def(o.card).shape == Shape::Room {
            // Neither half was cast as a spell, so it has neither unlocked designation (see
            // CR 709.5d).
            FaceIx::LOCKED
        } else {
            FaceIx::FRONT
        };
        o.timestamp = timestamp;
        for k in seated_entries(self.seated(), &mut self.knowledge) {
            k.insert(slot);
        }
        self.restamp_stickers(slot);
        self.flags.derived_dirty = true;
    }

    /// Changes the face of the same permanent (see [CR 701.27c]): "A permanent that transforms
    /// doesn’t become a new object. Any effects that applied to that permanent will continue to
    /// apply to it." It gets a new timestamp (see [CR 613.7g]): "A double-faced permanent receives
    /// a new timestamp each time it transforms or converts."
    ///
    /// [CR 701.27c]: https://yawgatog.com/resources/magic-rules/#R70127c
    /// [CR 613.7g]: https://yawgatog.com/resources/magic-rules/#R6137g
    pub fn transform_permanent(&mut self, t: &GameTable, permanent: Permanent<L>, face: FaceIx) {
        let timestamp = self.take_timestamp();
        let slot = permanent.slot();
        if !self.object(slot).flags.has(Flag::Copy) || !self.memos.turn_under_copy(slot, face) {
            self.object_mut(slot).face = face;
        }
        self.object_mut(slot).timestamp = timestamp;
        self.restamp_stickers(slot);
        self.mark_source_transformed(t, permanent);
        self.flags.derived_dirty = true;
    }

    /// Sets flipped status and selects the alternative characteristics when the permanent has
    /// them (see [CR 710.2]): "Once a permanent is flipped, its normal name, text box, type line,
    /// power, and toughness don’t apply and the alternative versions of those characteristics
    /// apply instead."
    ///
    /// [CR 710.2]: https://yawgatog.com/resources/magic-rules/#R7102
    pub fn flip_permanent(&mut self, permanent: Permanent<L>, use_alternative: bool) {
        let object = self.object_mut(permanent.slot());
        object.flags.set(Flag::Flipped, true);
        if use_alternative {
            object.face = FaceIx::BACK;
            self.flags.derived_dirty = true;
        }
    }

    /// Attaches the Equipment in `slot` to the permanent in `host`, both on the battlefield
    /// (see [CR 701.3a]): "To attach an Aura, Equipment, or Fortification to an object or player means
    /// to take it from where it currently is and put it onto that object or player." The rules
    /// decide that it may.
    ///
    /// It gets a new timestamp (see [CR 701.3c]): "Attaching an Aura, Equipment, or Fortification on
    /// the battlefield to a different object or player causes the Aura, Equipment, or Fortification
    /// to receive a new timestamp."
    ///
    /// [CR 701.3a]: https://yawgatog.com/resources/magic-rules/#R7013a
    /// [CR 701.3c]: https://yawgatog.com/resources/magic-rules/#R7013c
    #[inline]
    pub fn attach(&mut self, attachment: Permanent<L>, host: Permanent<L>) {
        self.attach_to(attachment, Attachment::Object(host.slot()));
    }

    /// Attaches an Aura to a player. The rules decide that it may.
    pub fn attach_to_player(&mut self, attachment: Permanent<L>, player: Seat) {
        self.attach_to(attachment, Attachment::Player(player));
    }

    fn attach_to(&mut self, attachment: Permanent<L>, host: Attachment<L::Slot>) {
        let timestamp = self.take_timestamp();
        let o = self.object_mut(attachment.slot());
        o.set_attachment(Some(host));
        o.timestamp = timestamp;
        self.restamp_stickers(attachment.slot());
        self.flags.derived_dirty = true;
    }

    /// Unattaches the permanent in `slot` from what it is attached to, leaving it on the
    /// battlefield (see [CR 704.5n]): "If an Equipment or Fortification is attached to an illegal
    /// permanent or to a player, it becomes unattached from that permanent or player. It remains on
    /// the battlefield."
    ///
    /// [CR 704.5n]: https://yawgatog.com/resources/magic-rules/#R7045n
    #[inline]
    pub fn unattach(&mut self, permanent: Permanent<L>) {
        self.object_mut(permanent.slot()).set_attachment(None);
        self.flags.derived_dirty = true;
    }

    /// Turns the bestowed Aura in `permanent` to its printed face, unattached, so that it
    /// ceases to be bestowed and is the creature its card is (see CR 702.103f). It stays the
    /// same object, as a permanent that transforms does, with no new timestamp.
    pub fn cease_bestowed(&mut self, permanent: Permanent<L>) {
        let object = self.object_mut(permanent.slot());
        object.set_attachment(None);
        object.face = FaceIx::FRONT;
        self.flags.derived_dirty = true;
    }

    /// Makes the card just put on the stack the spell its caster chose: `face` up, under their
    /// control (see [CR 601.2a]): "It has all the characteristics of the card (or the copy of a card)
    /// associated with it, and that player becomes its controller." Face-down spells use the
    /// characteristics of [`FaceIx::DOWN`] (see CR 708.4). A fused spell uses
    /// [`FaceIx::FUSED`] (see [CR 702.102b]): "A fused split spell has the combined
    /// characteristics of its two halves."
    ///
    /// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
    /// [CR 702.102b]: https://yawgatog.com/resources/magic-rules/#R702102b
    #[inline]
    pub fn become_spell(&mut self, spell: Spell<L>, face: FaceIx, controller: Seat) {
        let o = self.object_mut(spell.slot());
        o.face = face;
        o.base_controller = controller;
    }

    /// Readies a free slot of the token pool to be a token with the copiable values `what`: a
    /// predefined token's ([`Copiable::of_card`]) or a copy's (see [CR 707.2]: "the copy acquires the
    /// copiable values of the original object's characteristics"), so never a hidden card's
    /// ([`Copiable::record`]). see [CR 111.2]: "The player who creates a token is its owner." The token
    /// exists once it is moved onto the battlefield, where it enters with the face returned up
    /// (see [CR 707.8a]): "If the token is a copy of a double-faced permanent with its back face up,
    /// the token enters the battlefield with its back face up."
    ///
    /// Values with exceptions are a copy effect on the token ([`Continuous::Copy`]), which
    /// lasts as long as it exists, so the exceptions are part of its copiable values
    /// (see [CR 707.9b]): "The final set of values for that characteristic becomes part of the
    /// copiable values of the copy." [`Full`] if the Effects store has no room for it.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    /// [CR 111.2]: https://yawgatog.com/resources/magic-rules/#R1112
    /// [CR 707.8a]: https://yawgatog.com/resources/magic-rules/#R7078a
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    #[inline]
    pub fn make_token(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        owner: Seat,
        what: Copiable<L>,
    ) -> Result<FaceIx, Full> {
        let (_, face) = what.record(t);
        self.ready_token(slot, owner, what.recorded(t))?;
        Ok(face)
    }

    /// Makes a copy of the card in `card`'s slot, owned by `owner`, in a free slot of the
    /// shared pool, in the zone that card is in (see CR 707.12): "the copy is created in the
    /// same zone the object is in and then cast while another spell or ability is resolving."
    /// The copy has the card's copiable values, and is a token, so it ceases to exist outside
    /// the stack and the battlefield. It did not move from another zone, so nothing says it
    /// moved. Returns its slot. [`Full`] if the pool has no free slot.
    pub fn make_card_copy(
        &mut self,
        t: &GameTable,
        sink: &mut crate::event::Sink<L>,
        card: L::Slot,
        owner: Seat,
    ) -> Result<L::Slot, Full> {
        self.copy_in_zone(t, sink, self.copiable(card), owner, self.object(card).zone)
    }

    /// A copy of a card as it was when revealed, even if it has since moved. See CR
    /// 707.12: "the copy is created in the same zone the object is in and then cast".
    /// The caller supplies the copiable values and zone from that time.
    pub fn copy_in_zone(
        &mut self,
        t: &GameTable,
        sink: &mut crate::event::Sink<L>,
        values: Copiable<L>,
        owner: Seat,
        zone: Zone,
    ) -> Result<L::Slot, Full> {
        let copy = L::Slot::pool()
            .find(|&slot| self.object(slot).zone == Zone::Nowhere)
            .ok_or(Full::here())?;
        let face = self.make_token(t, copy, owner, values)?;
        self.move_object(sink, copy, zone, crate::zone::Place::Top)?;
        self.object_mut(copy).face = face;
        Ok(copy)
    }

    /// Makes a copy of the card at game index `card`, owned by `owner`, in a free slot of the shared
    /// pool, outside the game (see CR 707.13): "the player uses the Oracle card reference to
    /// determine the characteristics of the copy and creates the copy outside of the game." The
    /// slot stays in [`Zone::Nowhere`], so the caller casts the copy at once or ends it
    /// ([`State::cease_to_exist`]) before anything else looks for a free slot. Every player knows
    /// it, as its card was named aloud. Returns its slot. [`Full`] if the pool has no free slot.
    #[cold]
    #[inline(never)]
    pub fn make_named_card_copy(
        &mut self,
        t: &GameTable,
        card: L::Card,
        owner: Seat,
    ) -> Result<L::Slot, Full> {
        let copy = L::Slot::pool()
            .find(|&slot| self.object(slot).zone == Zone::Nowhere)
            .ok_or(Full::here())?;
        self.make_token(t, copy, owner, Copiable::of_card(card))?;
        for known in seated_entries(self.seated(), &mut self.knowledge) {
            known.insert(copy);
        }
        Ok(copy)
    }

    /// [`State::make_token`] of values already as a record keeps them
    /// ([`Copiable::recorded`]).
    #[inline]
    pub(crate) fn ready_token(
        &mut self,
        slot: L::Slot,
        owner: Seat,
        values: Copiable<L>,
    ) -> Result<(), Full> {
        let o = self.object_mut(slot);
        debug_assert_eq!(o.zone, Zone::Nowhere);
        if o.incarnation == u16::MAX {
            return Err(Full::here());
        }
        o.card = values.card();
        o.owner = Some(owner);
        o.base_controller = owner;
        o.flags = ObjectFlags::NONE;
        o.flags.set(Flag::Token, true);
        if values.is_excepted() {
            self.start_token_copy(slot, values)?;
        }
        Ok(())
    }

    /// Starts the copy effect a token copy made with exceptions is created with. Its source
    /// is the card whose exception was added last: the card whose ability made the copy. With none,
    /// as for a token whose size its creator defined, it is the card of the values.
    #[cold]
    #[inline(never)]
    fn start_token_copy(&mut self, slot: L::Slot, values: Copiable<L>) -> Result<(), Full> {
        // What a token's creator defined names no card.
        let source = values
            .additions()
            .filter(|addition| !addition.names_no_card())
            .last()
            .map_or(values.card(), Addition::card);
        let copy = Continuous::Copy(self.object_ref(slot), values);
        self.start_effect(source, copy, Duration::Indefinite)
    }

    /// Starts the copy effect of the permanent that just entered in `slot` as a copy, with the
    /// copiable values `values` (see [CR 707.5]): "An object that enters the battlefield 'as a copy'
    /// or 'that's a copy' of another object becomes a copy as it enters the battlefield." Part
    /// of its zone change, before anything reads it: no event of its own. The effect lasts
    /// while the permanent stays, and ends with what the stores hold about it as it leaves; a
    /// card is then the card it really is again ([`crate::Memo::Really`]). Its source is the
    /// card it really is, whose ability made it a copy. [`Full`] if the stores had no room.
    ///
    /// With a duration that ends while it stays ("until end of turn"), a token first remembers
    /// what it is, as [`State::become_copy`] has it do, since only a card that is a copy always
    /// does.
    ///
    /// [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075
    #[cold]
    #[inline(never)]
    pub fn enter_as_copy(
        &mut self,
        permanent: Permanent<L>,
        values: Copiable<L>,
        duration: Duration,
    ) -> Result<(), Full> {
        let slot = permanent.slot();
        let o = self.object(slot);
        let card = o.card;
        if duration != Duration::Indefinite && o.is_token() && !o.flags.has(Flag::Copy) {
            self.remember(slot, Memo::Really(card))?;
        }
        let source = self.card_behind(slot).unwrap_or(card);
        let copy = Continuous::Copy(permanent.into(), values);
        self.start_effect(source, copy, duration)
    }

    /// Gives the permanent that just entered in `slot` the status it enters with. Part of
    /// its zone change: no event of its own, and the move has already marked the layer
    /// results stale. [`Full`] if it enters with counters of a kind the table has no room
    /// for a row of ([`crate::counters`]).
    #[inline]
    pub fn arrive(&mut self, permanent: Permanent<L>, how: Arrival<L>) -> Result<(), Full> {
        let slot = permanent.slot();
        debug_assert!(self.flags.derived_dirty);
        let o = self.object_mut(slot);
        o.flags.set(Flag::Tapped, how.tapped);
        if let Some(target) = how.attacking {
            o.combat = CombatRole::attacking(target);
        }
        o.face = how.face;
        if let Some(controller) = how.controller {
            o.base_controller = controller;
        }
        if let Some(host) = how.attach {
            o.set_attachment(Some(host));
        }
        match how.counters {
            Some((kind, n)) => {
                // Counters that stayed on the card as it moved are there already.
                let had = self.counters_of(slot, kind);
                self.set_counters(slot, kind, had.checked_add(n).ok_or(Full::here())?)
            }
            None => Ok(()),
        }
    }

    /// Makes a creature an attacking creature that attacks `player` (see [CR 508.1k]): "Each chosen
    /// creature still controlled by the active player becomes an attacking creature." It attacks
    /// that player until [`State::choose_attacked`] says otherwise.
    ///
    /// [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
    #[inline]
    pub fn declare_attacker(&mut self, attacker: Permanent<L>, player: Seat) {
        self.object_mut(attacker.slot()).combat =
            CombatRole::attacking(AttackTarget::Player(player));
        self.attackers_changed();
    }

    /// Marks the layer results stale while a static ability on the battlefield asks which
    /// creatures are attacking, or whom ([`Inputs::ATTACKERS`]). A permanent put onto the battlefield
    /// attacking has them marked by its move.
    #[inline]
    fn attackers_changed(&mut self) {
        if self.layer_inputs.contains(Inputs::ATTACKERS) {
            self.flags.derived_dirty = true;
        }
    }

    /// Marks the layer results stale while a static ability on the battlefield asks which
    /// creatures block which, or which attackers are unblocked ([`Inputs::BLOCKS`]).
    #[inline]
    pub(crate) fn blocks_changed(&mut self) {
        if self.layer_inputs.contains(Inputs::BLOCKS) {
            self.flags.derived_dirty = true;
        }
    }

    /// Called as the declaration of blockers begins and as it ends, since which attackers are
    /// unblocked depends on it (see [CR 509.1h]): "An attacking creature with one or more creatures
    /// declared as blockers for it becomes a blocked creature; one with no creatures declared as
    /// blockers for it becomes an unblocked creature." So the layer results are stale while a
    /// static ability on the battlefield asks which are.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    #[inline]
    pub fn unblocked_changed(&mut self) {
        self.blocks_changed();
    }

    /// Sets the target that a creature attacks (see [CR 506.2]): "that player, planeswalkers
    /// they control, and battles they protect may be attacked." When a planeswalker stops
    /// being attacked, set the target to [`AttackTarget::RemovedPlaneswalker`] (see [CR 506.4]): "A
    /// planeswalker or battle that's removed from combat stops being attacked." The creature
    /// stays an attacking creature (see [CR 506.4c]).
    ///
    /// [CR 506.2]: https://yawgatog.com/resources/magic-rules/#R5062
    /// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
    /// [CR 506.4c]: https://yawgatog.com/resources/magic-rules/#R5064c
    #[inline]
    pub fn choose_attacked(&mut self, attacker: Permanent<L>, target: AttackTarget<L>) {
        let CombatRole::Attacking {
            target: current, ..
        } = &mut self.object_mut(attacker.slot()).combat
        else {
            unreachable!("an attack target for a creature that is not attacking");
        };
        *current = target;
        self.attackers_changed();
    }

    /// Makes a creature a blocking creature, whose attacker [`State::block`] names next
    /// (see [CR 509.1g]): "Each chosen creature still controlled by the defending player becomes a
    /// blocking creature."
    ///
    /// [CR 509.1g]: https://yawgatog.com/resources/magic-rules/#R5091g
    #[inline]
    pub fn declare_blocker(&mut self, blocker: Permanent<L>) {
        self.object_mut(blocker.slot()).combat = CombatRole::Blocking {
            attackers: SlotSet::EMPTY,
            struck_first: false,
        };
        // A static ability may ask which creatures are blocking, whatever they block.
        self.blocks_changed();
    }

    /// Has a blocking creature block `attacker`, which becomes blocked (see [CR 509.1h]): "An attacking
    /// creature with one or more creatures declared as blockers for it becomes a blocked creature".
    /// [`Full`] if the blocker already blocks as many attackers as a [`SlotSet`] holds.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    #[inline]
    pub fn block(&mut self, blocker: Permanent<L>, attacker: Permanent<L>) -> Result<(), Full> {
        let CombatRole::Blocking { attackers, .. } = &mut self.object_mut(blocker.slot()).combat
        else {
            unreachable!("a creature blocking that was not declared as a blocker");
        };
        attackers.insert(attacker.slot())?;
        let CombatRole::Attacking { blocked, .. } = &mut self.object_mut(attacker.slot()).combat
        else {
            unreachable!("a creature blocked that is not attacking");
        };
        *blocked = true;
        self.blocks_changed();
        Ok(())
    }

    /// Makes an attacking creature blocked though no creature blocks it, as an effect may (see
    /// [CR 509.1h]).
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    #[inline]
    pub fn become_blocked(&mut self, attacker: Permanent<L>) {
        if let CombatRole::Attacking { blocked, .. } = &mut self.object_mut(attacker.slot()).combat
        {
            *blocked = true;
            self.blocks_changed();
        }
    }

    /// Makes a blocked attacking creature unblocked (see [CR 509.1h]).
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    #[inline]
    pub fn become_unblocked(&mut self, attacker: Permanent<L>) {
        if let CombatRole::Attacking { blocked, .. } = &mut self.object_mut(attacker.slot()).combat
        {
            *blocked = false;
            self.blocks_changed();
        }
    }

    /// Records that a creature had first strike or double strike as the first combat damage
    /// step began. It assigns damage in the second step only if it then has double strike
    /// (see [CR 510.4]).
    ///
    /// [CR 510.4]: https://yawgatog.com/resources/magic-rules/#R5104
    #[inline]
    pub fn mark_struck_first(&mut self, permanent: Permanent<L>) {
        match &mut self.object_mut(permanent.slot()).combat {
            CombatRole::Attacking { struck_first, .. }
            | CombatRole::Blocking { struck_first, .. } => {
                *struck_first = true;
            }
            CombatRole::None => unreachable!("a creature striking first that is not in combat"),
        }
    }

    /// Removes a permanent from combat (see [CR 506.4]): "A creature that's removed from combat stops
    /// being an attacking, blocking, blocked, and/or unblocked creature. A planeswalker or battle
    /// that's removed from combat stops being attacked." What attacked it or blocked it stays in
    /// combat, related to nothing.
    ///
    /// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
    #[inline]
    pub fn remove_from_combat(&mut self, permanent: Permanent<L>) {
        let slot = permanent.slot();
        self.forget_combat_bands(Some(slot));
        self.object_mut(slot).combat = CombatRole::None;
        let controller = self.last_controller(slot);
        self.attackers_changed();
        self.blocks_changed();
        for i in 0..self.battlefield.len() {
            let other = self.battlefield.as_slice()[i];
            self.object_mut(other).combat.forget(slot, controller);
        }
    }

    /// Who controls the permanent in `slot` as it leaves combat: its controller in the layer
    /// results, or before continuous effects while those results are stale.
    #[inline]
    pub(crate) fn last_controller(&self, slot: L::Slot) -> Seat {
        match self.battlefield_position(slot) {
            Some(at) if !self.flags.derived_dirty => self.derived[at].controller,
            _ => self.object(slot).base_controller,
        }
    }

    /// Removes every permanent from combat as it ends (see [CR 511.3]): "As soon as the end of combat
    /// step ends, all creatures, battles, and planeswalkers are removed from combat." The turn
    /// forgets that attackers were declared in this combat ([`State::declare_attack`]).
    /// The attack targets, block assignments and first-strike status belong to the roles that
    /// end here, and so does a control of the active player that lasts for this phase
    /// ([`crate::effects::control`]). The turn's tracker remembers declared attackers until the next turn or until
    /// the permanent leaves the battlefield.
    ///
    /// [CR 511.3]: https://yawgatog.com/resources/magic-rules/#R5113
    #[inline]
    pub fn end_combat(&mut self) {
        self.turn.attacked = false;
        self.attackers_changed();
        self.blocks_changed();
        self.release_combat_control();
        self.forget_combat_bands(None);
        for i in 0..self.battlefield.len() {
            let slot = self.battlefield.as_slice()[i];
            self.object_mut(slot).combat = CombatRole::None;
        }
    }
}
