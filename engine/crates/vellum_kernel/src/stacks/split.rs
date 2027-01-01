//! Taking tokens off a stack: the split of one slot into two that are alike.
//!
//! Implements: none. Copies what the state holds about a stack to the tokens that leave it.

use vellum_card::Zone;

use crate::event::{Event, Sink};
use crate::fixed::Full;
use crate::ids::SlotId as _;
use crate::layout::{Layout, Queue as _, Table as _};
use crate::object::Object;
use crate::stack::{AbilityRef, TriggeredAbility};
use crate::state::{ObjectRef, State};

use super::{StackedSet as _, TokenMultiplicity as _};

impl<L: Layout> State<L> {
    /// Splits `take` tokens off the stacked battlefield token in `slot` into a newly allocated
    /// pool slot. The two parts are alike: what the state says of the object in `slot`, and what
    /// it says elsewhere of each token of that stack, it says of the new slot too
    /// ([`State::copy_split`]).
    ///
    /// # Panics
    ///
    /// Panics if `take < 1` or `take >= self.multiplicity(slot)`, or if `slot` is not a
    /// battlefield token.
    pub fn split_token_stack(
        &mut self,
        sink: &mut Sink<L>,
        slot: L::Slot,
        take: u64,
    ) -> Result<L::Slot, Full> {
        self.split_apart(sink, slot, take, None)
    }

    /// Splits off the one token of the stack `slot` whose copy of the triggered ability `of` has just
    /// left the stack without resolving, as a countered one does. What the other copies of that
    /// ability do is for the tokens that stay.
    pub fn split_token_without(
        &mut self,
        sink: &mut Sink<L>,
        slot: L::Slot,
        of: AbilityRef<L, TriggeredAbility>,
    ) -> Result<L::Slot, Full> {
        self.split_apart(sink, slot, 1, Some(of))
    }

    /// [`State::split_token_stack`], where the first of the tokens has had its copy of `had` already.
    fn split_apart(
        &mut self,
        sink: &mut Sink<L>,
        slot: L::Slot,
        take: u64,
        had: Option<AbilityRef<L, TriggeredAbility>>,
    ) -> Result<L::Slot, Full> {
        let current = self.multiplicity(slot);
        assert!(
            take >= 1 && take < current,
            "split_token_stack requires 1 <= take ({take}) < multiplicity ({current})"
        );
        debug_assert!(self.object(slot).on_battlefield() && self.object(slot).is_token());

        let new_slot = L::Slot::pool()
            .find(|&s| self.object(s).zone == Zone::Nowhere)
            .ok_or(Full::here())?;
        let new_incarnation = self
            .object(new_slot)
            .incarnation
            .checked_add(1)
            .ok_or(Full::here())?;

        let remain = current - take;
        let remain_mult = L::Multiplicity::of(remain).ok_or(Full::here())?;
        let take_mult = L::Multiplicity::of(take).ok_or(Full::here())?;

        let old_bf_idx = self
            .battlefield_position(slot)
            .expect("stacked token on battlefield");
        let derived = self.derived[old_bf_idx];

        let mut cloned: Object<L> = self.object(slot).clone();
        cloned.incarnation = new_incarnation;
        cloned.multiplicity = take_mult;
        cloned.battlefield_index = L::OFF_BATTLEFIELD;

        self.object_mut(slot).multiplicity = remain_mult;
        if remain == 1 {
            self.stacked.remove(slot);
        }

        *self.object_mut(new_slot) = cloned;
        if take > 1 {
            self.stacked.insert(new_slot);
        }

        let owner_idx = self.object(new_slot).pile_seat().index();
        self.zones.members[owner_idx][Zone::Battlefield.index()].insert(new_slot);
        self.enter_battlefield(new_slot)?;
        let new_bf_idx = self.battlefield.len() - 1;
        self.derived[new_bf_idx] = derived;
        self.split_base_power(old_bf_idx);

        let (from, to) = (self.object_ref(slot), self.object_ref(new_slot));
        self.copy_split(from, to)?;
        debug_assert!(
            self.is_split_alike(from, to),
            "the tokens split off a stack differ from the rest: {:?} and {:?}",
            self.signature(slot),
            self.signature(new_slot),
        );
        self.share_triggers(from, to, take, current, had)?;

        // Shields that prevented the same damage still refer to all of its sources after a
        // split (see CR 615.5). Keep the first `take` tokens before the rest in their order.
        let parts = &mut sink.reflected_parts;
        if let Some(i) = parts.iter().position(|&(_, part, _)| part == from) {
            let source = parts[i].0;
            parts[i].2 = remain;
            parts.insert(i, (source, to, take));
        }
        sink.note(Event::TokenStackSplit {
            from: self.object_ref(slot),
            to: self.object_ref(new_slot),
            multiplicity: take_mult,
        });
        Ok(new_slot)
    }

    /// Has every store say of the tokens `to`, which have just left the stack `from`, what it says
    /// of that stack. The caller has written the new slot's object, its place on the battlefield
    /// and its layer results.
    ///
    /// The pattern names every field of the state, so a new field doesn't compile until it says
    /// here what a split does with it.
    fn copy_split(&mut self, from: ObjectRef<L>, to: ObjectRef<L>) -> Result<(), Full> {
        let State {
            // Written by `split_token_stack`, one entry for each slot on the battlefield.
            objects: _,
            zones: _,
            battlefield: _,
            derived: _,
            base_pt: _,
            stacked: _,
            // What is kept about the stack.
            knowledge,
            keyed,
            trackers,
            effects,
            memos,
            counters,
            // Copied below: the rows about the stack in a group of objects or an event.
            carried_objects: _,
            fired_together: _,
            // An ability on the stack, or waiting to be put there, names each target alone. The
            // copies that the tokens triggered are shared out once both parts are complete
            // ([`State::share_triggers`]).
            stack: _,
            triggers: _,
            delayed: _,
            stack_damage: _,
            captured_words: _,
            // The open question lists the slots there were as it was asked.
            pending: _,
            // Objects that have left. What they remember of the stack is a memo.
            last_known: _,
            departed_spells: _,
            // Found with the layer results, which a split changes for no object. A permanent that
            // lends an ability or reaches past the battlefield is no stack.
            listening: _,
            replacing: _,
            static_rules: _,
            elsewhere: _,
            grants: _,
            layer_inputs: _,
            states_due: _,
            flags: _,
            // A stack that has phased out is not split.
            phased_out: _,
            // About the players, the turn or the game, and no object.
            turn: _,
            budgets: _,
            outcome: _,
            profile: _,
            rng: _,
            repeats: _,
            turn_plan: _,
            sideboard_taken: _,
            subgame_turns: _,
            restarted_turns: _,
            player_counters: _,
            player_marks: _,
            turns_begun: _,
            seating: _,
            // Mana in a pool may name the permanent that made it, which is one token.
            players: _,
            // Cards in their own zones, which no token is in.
            command: _,
            ante: _,
            // Whole states, of another game or of this one before a cast.
            outer: _,
            before_cast: _,
        } = self;
        for known in knowledge.as_mut_slice() {
            if known.contains(from.slot) {
                known.insert(to.slot);
            }
        }
        trackers.clone_slot(from.slot, to.slot);
        let affected = effects.split(from, to)?;
        let remembers = memos.split(from, to)?;
        let counted = counters.clone_slot(from.slot, to.slot)?;
        if affected || remembers || counted {
            keyed.insert(to.slot);
        }
        self.carry_split(from.slot, to.slot)?;
        self.split_fired_together(from, to)
    }

    /// Whether the tokens `to`, which have just left the stack `from`, are alike with those that
    /// stay: in themselves ([`State::signature`]) and in what memos, effects and groups of objects
    /// say of them. For the check in debug builds.
    fn is_split_alike(&self, from: ObjectRef<L>, to: ObjectRef<L>) -> bool {
        let carried = |object| {
            (self.carried_objects.iter())
                .filter(|row| row.object() == Some(object))
                .count()
        };
        // Two objects that each have a secret choice are never told to be alike.
        (self.who_chose_secretly(from.slot).is_some()
            || self.signature(from.slot) == self.signature(to.slot))
            && self.memos.name_alike(from, to)
            && self.effects.name_alike(from, to)
            && carried(from) == carried(to)
            && (self.knowledge.iter())
                .all(|known| known.contains(from.slot) == known.contains(to.slot))
    }
}
