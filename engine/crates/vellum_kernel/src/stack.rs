//! The records of the stack and of the triggers waiting to go on it (architecture §4.2):
//! plain data the rules build and the state stores, with the mutators that file them (the
//! crate's contract, "Mutators").
//!
//! Implements: none. Stores stack entries, their targets and pending abilities.
//!
//! A spell is on the stack twice: its object is in the stack zone, which the zone move keeps
//! ([`State::move_object`]), and its [`StackEntry`] is in the stack's queue, which these
//! mutators keep. The entry goes on once the object is there and comes off before the object
//! leaves; the invariants hold a state to it ([`crate::invariants`]).

use vellum_card::{Castings, FaceAbility, FaceIx};

use crate::bitboard::Bitboard;
use crate::event::Sink;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number, Queue, Small};
use crate::object::ObjectRef;
use crate::reference::Spell;
use crate::stacks::TriggerBatch;
use crate::state::State;
use crate::table::{Capability, GameTable};

mod carried;
mod damage;
mod dealer;
mod exploited;
mod item;
mod modes;
mod paid_group;
mod pending;
mod places;
mod spent;
mod target;
mod transform;
mod triggered;
mod yields;
pub(crate) use carried::{CARRIED_OBJECTS, CarriedObject};
pub use carried::{DelayedTrigger, TriggerInfo, VotesBeside};
pub use damage::Shares;
pub(crate) use damage::{STACK_SHARES_ROWS, StackShares};
pub use item::{AbilityRef, StackItem};
pub use modes::TriggerModes;
pub use pending::PendingTrigger;
pub use places::{TargetPlace, TargetPlaces, placed};
pub use spent::{ManaAmounts, Spent, SpentMana};
pub use target::{AbilityTarget, Target};
pub use transform::{AbilityController, Entrant};
pub use triggered::TriggeredAbility;
/// The number of targets a stack entry holds inline in [`Small`].
pub const TARGETS: usize = 8;

/// A spell or ability on the stack (see [CR 405.1]): "When a spell is cast, the physical card is
/// put on the stack (see rule 601.2a). When an ability is activated or triggers, it goes on
/// top of the stack without any card associated with it".
///
/// [CR 405.1]: https://yawgatog.com/resources/magic-rules/#R4051
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StackEntry<L: Layout = Small> {
    pub item: StackItem<L>,
    pub targets: L::Queue<Target<L>, TARGETS>,
    /// The announced value of X (see [CR 107.3a]), or for an enters ability the X of its spell
    /// (see [CR 107.3m]). Spells and abilities both have one.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    /// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
    pub x: L::Count,
    /// The text changes the ability's wording was read through when activated or triggered
    /// ([`State::entry_words`]): [`AS_PRINTED`], [`READ_NOW`],
    /// or the number of one of the state's captured sets, from 1. A spell reads its own words
    /// as they are now, whatever this holds.
    pub words: u8,
    /// The mana spent on an activated ability's X, where its effect reads it ([`spent`]).
    pub spent: L::Spent,
    pub batch: L::Batch,
    /// The modes of a modal triggered ability (see CR 700.2b; [`State::entry_modes`]), and whether an
    /// ability's source has untapped since ([`TriggerModes::source_untapped`]).
    pub modes: TriggerModes,
}

impl Copy for StackEntry<Small> {}

const _: () = assert!(size_of::<StackEntry<Small>>() == 52);

/// Its fields in order, its words only when they are not [`AS_PRINTED`], as they always are
/// in a game without a text change, and the mana spent on X only where some was: such a game
/// hashes as it did before entries had either (`vellum_bench` pins the hashes of its corpus).
impl<L: Layout> std::hash::Hash for StackEntry<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.item.hash(h);
        self.targets.hash(h);
        self.x.hash(h);
        if self.words != AS_PRINTED {
            self.words.hash(h);
        }
        if L::Spent::SUPPORTED && self.spent != L::Spent::default() {
            self.spent.hash(h);
        }
        self.batch.hash_if_batched(h);
        if self.modes != TriggerModes::default() {
            self.modes.hash(h);
        }
    }
}

/// An ability whose source's text was unchanged as it went on the stack, or whose source's
/// text no effect could change then: every entry's, in a game without a text change.
pub const AS_PRINTED: u8 = 0;

/// An ability that never went on the stack, as a mana ability resolves at once: its words are
/// its source's as they are now.
pub const READ_NOW: u8 = u8::MAX;

impl<L: Layout> StackEntry<L> {
    /// An entry for `item`, with no targets chosen yet and X of 0.
    pub fn new(item: StackItem<L>) -> StackEntry<L> {
        StackEntry {
            item,
            targets: Default::default(),
            x: L::Count::ZERO,
            words: AS_PRINTED,
            spent: L::Spent::default(),
            batch: L::Batch::ONE,
            modes: TriggerModes::default(),
        }
    }

    /// The spell's card, if this is a spell.
    #[inline]
    pub fn spell(&self) -> Option<ObjectRef<L>> {
        match self.item {
            StackItem::Spell { object, .. } => Some(object),
            StackItem::Activated { .. } | StackItem::Triggered { .. } => None,
        }
    }

    /// The spell's card, or the ability's source; an emblem's ability has none.
    #[inline]
    pub fn object(&self) -> Option<ObjectRef<L>> {
        match self.item {
            StackItem::Spell { object, .. } => Some(object),
            StackItem::Activated { of, .. } => of.source,
            StackItem::Triggered { of, .. } => of.source,
        }
    }

    /// The ability's source, if this is an ability that has one; never a spell's card.
    #[inline]
    pub fn source(&self) -> Option<ObjectRef<L>> {
        match self.item {
            StackItem::Spell { .. } => None,
            StackItem::Activated { of, .. } => of.source,
            StackItem::Triggered { of, .. } => of.source,
        }
    }

    /// Who controls the spell or ability.
    #[inline]
    pub fn controller(&self) -> Seat {
        match self.item {
            StackItem::Spell { controller, .. } => controller,
            StackItem::Activated { of, .. } => of.controller.seat(),
            StackItem::Triggered { of, .. } => of.controller.seat(),
        }
    }

    /// The game index of the spell's card, or of the card that has the ability.
    #[inline]
    pub fn card(&self) -> L::Card {
        match self.item {
            StackItem::Spell { card, .. } => card,
            StackItem::Activated { of, .. } => of.card,
            StackItem::Triggered { of, .. } => of.card,
        }
    }

    /// The face of [`StackEntry::card`] the spell was cast as, or that has the ability.
    #[inline]
    pub fn face(&self) -> FaceIx {
        match self.item {
            StackItem::Spell { face, .. } => face,
            StackItem::Activated { of, .. } => of.face,
            StackItem::Triggered { of, .. } => of.face,
        }
    }

    /// The card face's own or granted ability. Spells and triggers from casting options
    /// have no such ability.
    #[inline]
    pub fn ability(&self) -> Option<FaceAbility> {
        match self.item {
            StackItem::Spell { .. } => None,
            StackItem::Activated { of, .. } => Some(of.ability),
            StackItem::Triggered { of, .. } => of.ability.face_ability(),
        }
    }

    /// The ability that resolves for this entry: a spell's ability, by the casting options it
    /// was cast with, or the ability of the card's face. `None` for a spell with no ability,
    /// a permanent spell.
    #[inline]
    pub fn ability_in(&self, t: &GameTable) -> Option<&'static vellum_card::Ability> {
        let face = t.def(self.card()).face(self.face());
        match self.item {
            StackItem::Spell { costs, .. } => face.spell_ability_with(costs),
            StackItem::Activated { of, .. } => Some(face.ability(of.ability)),
            StackItem::Triggered { of, .. } => Some(of.ability.of_face(face)),
        }
    }

    /// Whether this is an activated embalm or eternalize ability, and which, whether its card
    /// prints it or an effect gave it: [`StackEntry::card`] is then the card that gave it, whose
    /// face lists the copy exception that tells the two apart.
    pub fn graveyard_copy(&self, t: &GameTable) -> Option<vellum_card::GraveyardCopy> {
        let StackItem::Activated { of, .. } = self.item else {
            return None;
        };
        let face = t.def(of.card).face(of.face);
        face.ability(of.ability).graveyard_copy(face)
    }

    /// What a triggered ability triggered on, if this is one.
    #[inline]
    pub fn info(&self) -> Option<&TriggerInfo<L>> {
        match &self.item {
            StackItem::Triggered { info, .. } => Some(info),
            StackItem::Spell { .. } | StackItem::Activated { .. } => None,
        }
    }

    /// The object an activated ability's cost chose, where its effect reads it
    /// ([`StackItem::Activated`]).
    #[inline]
    pub fn paid(&self) -> Option<ObjectRef<L>> {
        match self.item {
            StackItem::Spell { paid, .. } | StackItem::Activated { paid, .. } => paid,
            StackItem::Triggered { .. } => None,
        }
    }

    /// The casting options a spell's face was cast with; none for an ability.
    #[inline]
    pub fn costs(&self) -> Castings {
        match self.item {
            StackItem::Spell { costs, .. } => costs,
            StackItem::Activated { .. } | StackItem::Triggered { .. } => Castings::NONE,
        }
    }

    /// Its spell's card or ability's source, its object targets, and the object it triggered on.
    #[inline]
    pub fn object_references(&self) -> impl Iterator<Item = ObjectRef<L>> + '_ {
        let objects = [
            self.object(),
            self.info().and_then(|info| info.object),
            self.paid(),
        ];
        let targets = self.targets.iter().filter_map(|target| target.as_object());
        objects.into_iter().flatten().chain(targets)
    }
}

impl<L: Layout> State<L> {
    /// The slots the stack's entries and the delayed triggered abilities name: a part of
    /// [`State::named`], which says what the rule is. Only current references are included, so a
    /// record that outlived its object does not keep apart a new token later allocated in the same
    /// pool slot.
    pub(crate) fn named_by_stack(&self) -> Bitboard<L::Slot> {
        let mut named: Bitboard<L::Slot> = self
            .carried_objects
            .iter()
            .filter_map(CarriedObject::object)
            .filter(|&object| self.is_current(object))
            .map(|object| object.slot)
            .collect();
        for entry in self.stack.iter() {
            for r in entry.object_references() {
                if self.is_current(r) {
                    named.insert(r.slot);
                }
            }
        }
        for trigger in self.delayed.iter() {
            for r in trigger.object_references() {
                if self.is_current(r) {
                    named.insert(r.slot);
                }
            }
        }
        named
    }

    /// The slots the abilities that have triggered and wait to be put on the stack name:
    /// the other part.
    pub(crate) fn named_by_waiting_triggers(&self) -> Bitboard<L::Slot> {
        let mut named = Bitboard::EMPTY;
        for trigger in self.triggers.iter() {
            for r in trigger.object_references() {
                if self.is_current(r) {
                    named.insert(r.slot);
                }
            }
        }
        named
    }

    /// The delayed triggered abilities waiting for their moment
    /// (see [CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)).
    #[inline]
    pub fn delayed(&self) -> &[DelayedTrigger<L>] {
        self.delayed.as_slice()
    }

    /// Puts a spell or ability on top of the stack
    /// (see [CR 405.2](https://yawgatog.com/resources/magic-rules/#R4052)): "Each time an object
    /// is put on the stack, it's put on top of all objects already there." A spell's card is
    /// in the stack zone already (see [CR 601.2a](https://yawgatog.com/resources/magic-rules/#R6012a)).
    #[allow(clippy::inline_always)]
    #[inline(always)]
    pub fn put_on_stack(&mut self, sink: &mut Sink<L>, entry: StackEntry<L>) -> Result<(), Full> {
        self.put_on_stack_with_words(sink, entry, None)
    }

    /// Notes on each ability on the stack that `waits` accepts that the event its effect would last
    /// until has happened ([`TriggerModes::until_happened`]). One put on the stack later is not noted.
    #[cold]
    #[inline(never)]
    pub fn note_until_happened(&mut self, waits: &dyn Fn(&StackEntry<L>) -> bool) {
        for entry in self.stack.as_mut_slice() {
            if waits(entry) {
                entry.modes = entry.modes.with_until_happened();
            }
        }
    }

    /// Notes on each ability of the permanent in `slot` that is on the stack that its source became
    /// untapped ([`TriggerModes::source_untapped`]). One activated later is not noted, whatever the
    /// source did before.
    #[cold]
    #[inline(never)]
    pub fn note_source_untapped(&mut self, slot: L::Slot) {
        let source = self.object_ref(slot);
        for entry in self.stack.as_mut_slice() {
            if entry.source() == Some(source) {
                entry.modes = entry.modes.with_source_untapped();
            }
        }
    }

    /// Puts an entry on the stack with its word map already captured, if provided.
    #[allow(clippy::inline_always)]
    #[inline(always)]
    pub fn put_on_stack_with_words(
        &mut self,
        sink: &mut Sink<L>,
        mut entry: StackEntry<L>,
        words: Option<u8>,
    ) -> Result<(), Full> {
        debug_assert!(
            entry
                .spell()
                .is_none_or(|spell| self.spell(spell).is_some()),
            "a spell's entry without its card on the stack"
        );
        if let Some(words) = words {
            entry.words = words;
        } else if self.keeps_words() {
            self.words_on_stack(&mut entry)?;
        }
        self.stack.push(entry)?;
        // A player who passed on a trigger is asked again once anything joins the stack.
        self.forget_yields();
        sink.arrived(|| {
            self.stack
                .as_slice()
                .last()
                .cloned()
                .expect("the entry just put")
        });
        sink.read_through(|| {
            let entry = self.stack.as_slice().last().expect("the entry just put");
            self.entry_words(entry)
        });
        Ok(())
    }

    /// Takes the top of the stack, to resolve it
    /// (see [CR 608.1](https://yawgatog.com/resources/magic-rules/#R6081): "the spell or ability
    /// on top of the stack resolves") or because nothing legal can be chosen for a triggered
    /// ability going on it
    /// (see [CR 603.3d](https://yawgatog.com/resources/magic-rules/#R6033d): "the ability is
    /// simply removed from the stack"). A spell's card stays in the stack zone until the
    /// rules move it. The caller tells the sink which it was ([`Sink::enter_resolution`],
    /// [`Sink::departed`]).
    #[inline]
    pub fn take_top_of_stack(&mut self) -> Option<StackEntry<L>> {
        let entry = self.stack.pop();
        if !self.stack_damage.is_empty() {
            self.take_top_shares();
        }
        if !self.stack.is_empty() {
            self.forget_top_targets();
        }
        entry
    }

    /// After the top entry left, makes gone each target that named it: an entry below names
    /// an ability above it only after an effect changed its target to one (see [CR 115.7a]):
    /// "each target can be changed only to another legal target." The rules read a gone target
    /// as illegal (see [CR 608.2b]): "A target that's no longer in the zone it was in when it
    /// was targeted is illegal." Out of line: a stack with entries left under the top is rare.
    ///
    /// [CR 115.7a]: https://yawgatog.com/resources/magic-rules/#R1157a
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[inline(never)]
    pub(crate) fn forget_top_targets(&mut self) {
        let top = self.stack.len();
        for entry in self.stack.as_mut_slice() {
            for target in entry.targets.as_mut_slice() {
                *target = target.after_removal(top);
            }
        }
    }

    /// The entry of a spell still on the stack. A spell being resolved has already lost
    /// its entry, even though its object is still in the stack zone.
    #[inline]
    pub fn spell_entry(&self, spell: Spell<L>) -> Option<&StackEntry<L>> {
        self.spell_position(spell)
            .map(|position| &self.stack.as_slice()[position])
    }

    #[inline]
    fn spell_position(&self, spell: Spell<L>) -> Option<usize> {
        let object = spell.into();
        self.stack
            .iter()
            .position(|entry| entry.spell() == Some(object))
    }

    /// Takes a spell's entry off the stack, wherever in it the spell is, for the rules to
    /// move its card elsewhere without its resolving: countered, returned to a hand, put
    /// into a library, exiled. Nothing if the spell is not on the stack. The ability targets
    /// of the entries above it are repaired, as [`Target`] says. The entry says where
    /// such a spell goes, which is the rules' to read; its card leaves the stack zone with
    /// the move that must follow. The sink is told it left.
    /// What a waiting ability can read of the departed spell is kept
    /// ([`State::departed_spell`]). [`Full`] if that table has no room.
    #[inline]
    pub fn take_off_stack(
        &mut self,
        t: &GameTable,
        sink: &mut Sink<L>,
        spell: Spell<L>,
    ) -> Result<Option<StackEntry<L>>, Full> {
        let Some(i) = self.spell_position(spell) else {
            return Ok(None);
        };
        // The entry holds the X that a protection from mana values asks of the spell as a source.
        if t.can(Capability::ClassProtection) && t.can(Capability::ReadsSourceStats) {
            self.record_departing_spell(t, spell)?;
        }
        let (entry, shares) = self.remove_from_stack(sink, i, None);
        self.keep_departed_spell(t, spell, &entry, shares)?;
        Ok(Some(entry))
    }

    /// Takes the activated or triggered ability at `place` off the stack, counted from the
    /// bottom, for an effect that counters it (see [CR 701.6a]): "To counter a spell or ability
    /// means to cancel it, removing it from the stack." Nothing if no ability is there. The
    /// sink is told it left. An ability that a trigger on its activation would copy is kept
    /// for that trigger ([`State::departed_ability`]). [`Full`] if that table has no room.
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    #[inline]
    pub fn take_ability_off_stack(
        &mut self,
        sink: &mut Sink<L>,
        place: usize,
    ) -> Result<Option<StackEntry<L>>, Full> {
        let is_ability = |entry: &StackEntry<L>| entry.spell().is_none();
        if !self.stack.as_slice().get(place).is_some_and(is_ability) {
            return Ok(None);
        }
        let copied = self.trigger_acts_on_ability(place);
        let departed = copied.then_some(self.departed_spells.len());
        let (entry, shares) = self.remove_from_stack(sink, place, departed);
        if copied {
            self.keep_departed_ability(&entry, shares)?;
        }
        Ok(Some(entry))
    }

    /// Removes the entry at `i`, wherever in the stack it is, and repairs the ability targets
    /// of the other entries ([`Target::after_removal`]), and the stack places triggers name. A
    /// target that named the removed entry is gone, which the rules read as illegal (see
    /// [CR 608.2b]): "A target that's no longer in the zone it was in when it was targeted is
    /// illegal."
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    fn remove_from_stack(
        &mut self,
        sink: &mut Sink<L>,
        i: usize,
        departed: Option<usize>,
    ) -> (StackEntry<L>, Shares<L>) {
        sink.departed(|| i);
        let removed = self.stack.remove(i);
        let shares = self.remove_stack_shares(i);
        for entry in self.stack.as_mut_slice() {
            for target in entry.targets.as_mut_slice() {
                *target = target.after_removal(i);
            }
        }
        match departed {
            Some(row) => self.repair_removed_ability(i, row),
            None => self.repair_stack_entries(i, false),
        }
        if !self.departed_spells.is_empty() {
            self.repair_departed_targets(i);
        }
        self.settle_captured_words();
        (removed, shares)
    }

    /// Announces the value of X for the spell or ability being cast, the top of the stack
    /// (see CR 601.2b).
    #[inline]
    pub fn announce_x(&mut self, x: L::Count) {
        self.casting_mut().x = x;
    }

    /// Records a paid casting option on the spell at the top of the stack
    /// (see [CR 601.2i](https://yawgatog.com/resources/magic-rules/#R6012i)):
    /// "Once the steps described in 601.2a–h are completed ... the spell becomes cast."
    ///
    /// # Panics
    /// Panics when the top of the stack is not a spell or the index is out of range.
    pub fn record_paid_option(&mut self, index: u8) {
        let StackItem::Spell { costs, .. } = &mut self.casting_mut().item else {
            unreachable!("only a spell has casting options");
        };
        *costs = costs.with(index);
    }

    /// Announces a target of the spell or ability being cast, the top of the stack
    /// (see [CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)): "The player
    /// announces their choice of an appropriate object or player for each target the spell
    /// requires."
    #[inline]
    pub fn announce_target(&mut self, target: Target<L>) -> Result<(), Full> {
        self.casting_mut().targets.push(target)
    }

    /// Records the object a part of the cost of the spell or ability being cast or activated,
    /// the top of the stack, chose, for an effect that reads what the cost took (see CR 608.2k).
    ///
    /// # Panics
    /// Panics when the top of the stack is a triggered ability.
    pub fn record_paid_object(&mut self, object: ObjectRef<L>) {
        match &mut self.casting_mut().item {
            StackItem::Spell { paid, .. } | StackItem::Activated { paid, .. } => {
                *paid = Some(object);
            }
            StackItem::Triggered { .. } => {
                unreachable!("a triggered ability's cost takes nothing")
            }
        }
    }

    pub(crate) fn casting_mut(&mut self) -> &mut StackEntry<L> {
        self.stack
            .as_mut_slice()
            .last_mut()
            .expect("the spell or ability being cast")
    }

    /// Queues a triggered ability waiting for the stack (see [CR 603.3](https://yawgatog.com/resources/magic-rules/#R6033)).
    /// One whose controller has left the game is not queued.
    #[inline]
    pub fn queue_trigger(&mut self, trigger: PendingTrigger<L>) -> Result<(), Full> {
        if self.controller_left(&trigger) {
            return Ok(());
        }
        if L::Batch::SUPPORTED {
            return self.queue_trigger_batched(trigger);
        }
        self.triggers.push(trigger)
    }

    /// Queues a waiting trigger as an entry of its own, never coalescing it into an identical
    /// one, as [`crate::Small`] keeps them. For a game whose table has no batches
    /// ([`crate::GameTable::without_batches`]), so that a [`crate::Large`] game asks about
    /// identical triggers one at a time, as the same game in [`crate::Small`] does.
    #[inline]
    pub fn queue_trigger_apart(&mut self, trigger: PendingTrigger<L>) -> Result<(), Full> {
        if self.controller_left(&trigger) {
            return Ok(());
        }
        self.triggers.push(trigger)
    }

    /// Takes the waiting trigger at `index` among [`State::triggers`] (see CR 603.3b).
    #[inline]
    pub fn take_trigger(&mut self, index: usize) -> PendingTrigger<L> {
        self.triggers.remove(index)
    }

    /// Discards the waiting triggers of the ability of `trigger`, from the same source, that carry
    /// the same amount as it: the other events that one delayed ability could have triggered on.
    #[cold]
    #[inline(never)]
    pub fn discard_triggers_like(&mut self, trigger: &PendingTrigger<L>) {
        self.retain_triggers(|tr| tr.of != trigger.of || tr.info.amount != trigger.info.amount);
    }

    /// Discards the waiting triggers that `ends` accepts, but for the first `kept`, which waited
    /// before the event that `ends` is about.
    #[cold]
    #[inline(never)]
    pub fn discard_triggers_since(
        &mut self,
        kept: usize,
        ends: &dyn Fn(&PendingTrigger<L>) -> bool,
    ) {
        let mut place = 0;
        self.retain_triggers(|trigger| {
            place += 1;
            place <= kept || !ends(trigger)
        });
    }

    /// Whether `trigger`'s controller has left the game, so that it is never put on the stack
    /// (see [CR 800.4d]): "If a triggered ability that would be controlled by a player who has
    /// left the game would be put onto the stack, it isn't put on the stack." Always false in
    /// [`crate::Small`].
    ///
    /// [CR 800.4d]: https://yawgatog.com/resources/magic-rules/#R8004d
    #[inline]
    pub(crate) fn controller_left(&self, trigger: &PendingTrigger<L>) -> bool {
        self.has_departures() && !self.players().contains(trigger.of.controller.seat())
    }

    /// Ends the triggered abilities waiting for the stack and the delayed triggered abilities
    /// that `player` controls, who has left the game (see CR 800.4d).
    #[cold]
    #[inline(never)]
    pub fn discard_triggers_of(&mut self, player: Seat) {
        self.retain_triggers(|tr| tr.of.controller.seat() != player);
        self.delayed.retain(|d| d.of.controller.seat() != player);
    }

    /// See [CR 725.1a](https://yawgatog.com/resources/magic-rules/#R7251a): waiting triggers
    /// cease to exist; delayed abilities keep waiting.
    pub fn discard_waiting_triggers(&mut self) {
        self.triggers.clear();
    }

    /// Fires due delayed triggers in creation order (see [CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)).
    #[inline]
    pub fn fire_delayed(
        &mut self,
        mut due: impl FnMut(&DelayedTrigger<L>) -> bool,
    ) -> Result<(), Full> {
        self.fire_delayed_with(|d| due(d).then_some(d.info), |_| false)
    }

    /// [`State::fire_delayed`], where `due` also says what each due trigger triggered on: what
    /// it carried, or a new incarnation of it. One that `keeps` accepts has a stated duration and
    /// waits on after it fires, for the next time its event happens (see [CR 603.7b]): "A delayed
    /// triggered ability will trigger only once—the next time its trigger event occurs—unless it
    /// has a stated duration".
    ///
    /// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
    #[inline]
    pub fn fire_delayed_with(
        &mut self,
        mut due: impl FnMut(&DelayedTrigger<L>) -> Option<TriggerInfo<L>>,
        keeps: impl Fn(&DelayedTrigger<L>) -> bool,
    ) -> Result<(), Full> {
        let mut i = 0;
        while i < self.delayed.len() {
            let d = self.delayed.as_slice()[i];
            if let Some(info) = due(&d) {
                if keeps(&d) {
                    i += 1;
                } else {
                    self.delayed.remove(i);
                }
                self.triggers.push(PendingTrigger {
                    of: d.of,
                    info,
                    words: None,
                    batch: L::Batch::ONE,
                })?;
            } else {
                i += 1;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
