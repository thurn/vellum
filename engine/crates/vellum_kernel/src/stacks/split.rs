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
        self.split_apart(sink, slot, take, None, false)
    }

    /// [`State::split_token_stack`], placing the split-off tokens immediately before the rest of
    /// their stack on the battlefield, matching the order of tokens that started in separate slots.
    pub fn split_token_first(
        &mut self,
        sink: &mut Sink<L>,
        slot: L::Slot,
        take: u64,
    ) -> Result<L::Slot, Full> {
        self.split_apart(sink, slot, take, None, true)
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
        self.split_apart(sink, slot, 1, Some((of, 1)), false)
    }

    /// Splits `take` tokens off the stack `slot` after their `take` copies of the triggered
    /// ability `of` have already left the stack, placing them immediately before the rest of their
    /// stack on the battlefield. Remaining copies of `of` stay with the tokens that stay.
    pub fn split_tokens_without(
        &mut self,
        sink: &mut Sink<L>,
        slot: L::Slot,
        take: u64,
        of: AbilityRef<L, TriggeredAbility>,
    ) -> Result<L::Slot, Full> {
        self.split_apart(sink, slot, take, Some((of, take)), true)
    }

    /// [`State::split_token_stack`], where the split-off tokens have already had `count` copies of
    /// `had` leave the stack.
    /// When `place_before` is true, the split-off tokens are placed immediately before `slot` on
    /// the battlefield; otherwise they are appended at the end.
    fn split_apart(
        &mut self,
        sink: &mut Sink<L>,
        slot: L::Slot,
        take: u64,
        had: Option<(AbilityRef<L, TriggeredAbility>, u64)>,
        place_before: bool,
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
        let len = self.battlefield.len();
        let last_bf_idx = len - 1;
        self.derived[last_bf_idx] = derived;
        self.split_base_power(old_bf_idx);
        let (from_bf_idx, to_bf_idx) = if place_before {
            // Place the split-off tokens immediately before the rest of their stack, matching the
            // battlefield order of tokens that started in separate slots.
            self.battlefield.as_mut_slice()[old_bf_idx..len].rotate_right(1);
            for i in old_bf_idx..len {
                let at = self.battlefield.as_slice()[i];
                self.object_mut(at).battlefield_index = crate::layout::index::<L>(i);
            }
            self.derived.as_mut_slice()[old_bf_idx..len].rotate_right(1);
            if old_bf_idx < self.base_pt.len() {
                let pt_len = self.base_pt.len();
                self.base_pt.as_mut_slice()[old_bf_idx..pt_len].rotate_right(1);
            }
            (old_bf_idx + 1, old_bf_idx)
        } else {
            (old_bf_idx, last_bf_idx)
        };

        let (from, to) = (self.object_ref(slot), self.object_ref(new_slot));
        let layer_shifts = self.copy_split(from, to)?;
        self.update_grants_after_split(
            from,
            to,
            from_bf_idx,
            to_bf_idx,
            place_before,
            &layer_shifts,
        )?;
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
    fn copy_split(
        &mut self,
        from: ObjectRef<L>,
        to: ObjectRef<L>,
    ) -> Result<Vec<crate::effects::LayerShift>, Full> {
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
            // Found with the layer results; `grants` is updated for the split right after
            // `copy_split` ([`State::update_grants_after_split`]). A permanent that lends an
            // ability or reaches past the battlefield is no stack.
            listening: _,
            replacing: _,
            static_rules: _,
            elsewhere: _,
            grants,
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
            cast_raised: _,
        } = self;
        for known in knowledge.as_mut_slice() {
            if known.contains(from.slot) {
                known.insert(to.slot);
            }
        }
        trackers.clone_slot(from.slot, to.slot);
        let track_layers = !grants.rows.is_empty();
        let (affected, layer_shifts) = effects.split(from, to, track_layers)?;
        let remembers = memos.split(from, to)?;
        let counted = counters.clone_slot(from.slot, to.slot)?;
        if affected || remembers || counted {
            keyed.insert(to.slot);
        }
        self.carry_split(from.slot, to.slot)?;
        self.split_fired_together(from, to)?;
        Ok(layer_shifts)
    }

    /// Renumbers and duplicates rows of the table of grants after `from` splits into `from`
    /// and `to` so that `self.grants` and every permanent's `Derived::granted` match a fresh
    /// recompute of the layers:
    /// - `GrantSource::Effect(old)` shifts to match the entries `Effects::split` inserted,
    ///   and a duplicated entry on `from` gets its own row right after `from`'s for `to`.
    /// - `GrantSource::Permanent(from.slot)` gets a row for `to` placed immediately before
    ///   `from`'s row when `place_before` is true, or after any other permanent with the same
    ///   timestamp that sits later on the battlefield otherwise.
    fn update_grants_after_split(
        &mut self,
        from: ObjectRef<L>,
        to: ObjectRef<L>,
        from_bf_idx: usize,
        to_bf_idx: usize,
        place_before: bool,
        layer_shifts: &[crate::effects::LayerShift],
    ) -> Result<(), Full> {
        use crate::object::{AbilityMask, GrantRow, GrantSource};

        if self.grants.rows.is_empty() {
            return Ok(());
        }

        // First collect any rows to duplicate and renumber `GrantSource::Effect` indices.
        let mut to_insert: Vec<(usize, GrantRow<L>, bool)> = Vec::new();
        for (k, row) in self.grants.rows.as_mut_slice().iter_mut().enumerate() {
            match row.source {
                GrantSource::Effect(old_ix) => {
                    let old: usize = old_ix.into();
                    if let Ok(pos) = layer_shifts.binary_search_by_key(&old, |s| s.old) {
                        let shift = &layer_shifts[pos];
                        let shifted = L::Index::try_from(shift.new).map_err(|_| Full::here())?;
                        row.source = GrantSource::Effect(shifted);
                        if shift.duplicated {
                            let next =
                                L::Index::try_from(shift.new + 1).map_err(|_| Full::here())?;
                            to_insert.push((
                                k,
                                GrantRow {
                                    source: GrantSource::Effect(next),
                                    ..*row
                                },
                                true,
                            ));
                        }
                    }
                }
                GrantSource::Permanent(slot) if slot == from.slot => {
                    let other_has =
                        self.derived.iter().enumerate().any(|(i, d)| {
                            i != from_bf_idx && i != to_bf_idx && d.granted.has_row(k)
                        });
                    to_insert.push((
                        k,
                        GrantRow {
                            source: GrantSource::Permanent(to.slot),
                            ..*row
                        },
                        !other_has,
                    ));
                }
                GrantSource::Permanent(_) | GrantSource::Counter | GrantSource::Sticker(_) => {}
            }
        }

        // Insert from highest source index to lowest so earlier indices remain valid.
        for (src_k, new_row, self_only) in to_insert.into_iter().rev() {
            let insert_at = if place_before {
                src_k
            } else {
                self.grant_row_insert_position(src_k, new_row.source, from.slot, from_bf_idx)
            };
            self.insert_grant_row(src_k, insert_at, new_row, self_only, to_bf_idx)?;
        }
        Ok(())
    }

    /// Computes where a duplicated grant row goes so same-timestamp entries stay in
    /// `Apply::key` battlefield-position tie-break order.
    fn grant_row_insert_position(
        &self,
        src_k: usize,
        new_source: crate::object::GrantSource<L>,
        from_slot: L::Slot,
        old_bf_idx: usize,
    ) -> usize {
        use crate::object::GrantSource;

        let mut insert_at = src_k + 1;
        match new_source {
            GrantSource::Permanent(_) => {
                let from_ts = self.object(from_slot).timestamp();
                while let Some(&row) = self.grants.rows.as_slice().get(insert_at) {
                    if let GrantSource::Permanent(p) = row.source
                        && self.object(p).timestamp() == from_ts
                        && self
                            .battlefield_position(p)
                            .is_some_and(|pos| pos > old_bf_idx)
                    {
                        insert_at += 1;
                    } else {
                        break;
                    }
                }
            }
            GrantSource::Effect(_) => {
                let from_ts_eff = match self.grants.rows.as_slice()[src_k].source {
                    GrantSource::Effect(ix) => self
                        .layer_effects()
                        .nth(ix.into())
                        .map(|(e, _, _)| e.timestamp),
                    GrantSource::Permanent(_) | GrantSource::Counter | GrantSource::Sticker(_) => {
                        None
                    }
                };
                if let Some(ts) = from_ts_eff {
                    while let Some(&row) = self.grants.rows.as_slice().get(insert_at) {
                        if let GrantSource::Effect(other_ix) = row.source
                            && let Some((e, crate::effects::Permanents::One(obj), _)) =
                                self.layer_effects().nth(other_ix.into())
                            && e.timestamp == ts
                            && self
                                .battlefield_position(obj.slot)
                                .is_some_and(|pos| pos > old_bf_idx)
                        {
                            insert_at += 1;
                        } else {
                            break;
                        }
                    }
                }
            }
            GrantSource::Counter | GrantSource::Sticker(_) => {}
        }
        insert_at
    }

    /// Inserts a duplicated grant row at `insert_at`, copies its span, and shifts `mana`
    /// and every permanent's `Derived::granted` mask.
    fn insert_grant_row(
        &mut self,
        src_k: usize,
        insert_at: usize,
        new_row: crate::object::GrantRow<L>,
        self_only: bool,
        new_bf_idx: usize,
    ) -> Result<(), Full> {
        use crate::object::AbilityMask;

        if self.grants.rows.len() >= L::AbilityMask::WIDTH {
            return Err(Full::here());
        }
        let insert_bit = |mask: L::AbilityMask, at: usize| -> L::AbilityMask {
            let bits = mask.bits();
            let low_mask = (1u128 << at) - 1;
            let low = bits & low_mask;
            let high = (bits & !low_mask) << 1;
            L::AbilityMask::from_bits(low | high)
        };
        self.grants.rows.insert(insert_at, new_row)?;
        if !self.grants.spans.is_empty() && src_k < self.grants.spans.len() {
            let span = self.grants.spans.as_slice()[src_k];
            self.grants.spans.insert(insert_at, span)?;
        }
        let had_mana = self.grants.mana.has_row(src_k);
        self.grants.mana = insert_bit(self.grants.mana, insert_at);
        if had_mana {
            self.grants.mana = self
                .grants
                .mana
                .with_row(insert_at)
                .ok_or_else(Full::here)?;
        }
        let src_after = src_k + usize::from(insert_at <= src_k);
        for i in 0..self.battlefield.len() {
            let d = &mut self.derived[i];
            let had = d.granted.has_row(src_k);
            let mut shifted = insert_bit(d.granted, insert_at);
            if had {
                if self_only {
                    if i == new_bf_idx {
                        shifted = shifted
                            .without_row(src_after)
                            .with_row(insert_at)
                            .ok_or_else(Full::here)?;
                    }
                } else {
                    shifted = shifted.with_row(insert_at).ok_or_else(Full::here)?;
                }
            }
            d.granted = shifted;
        }
        Ok(())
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
        let alike_object = {
            let (mut a, mut b) = (self.signature(from.slot), self.signature(to.slot));
            if let (Some((da, _)), Some((db, _))) = (&mut a.1, &mut b.1) {
                // Compare granted masks by ignoring row indices (each token now has its own row
                // for effects and static abilities that belong to it alone).
                da.granted = Default::default();
                db.granted = Default::default();
            }
            a == b
        };
        // Two objects that each have a secret choice are never told to be alike.
        (self.who_chose_secretly(from.slot).is_some() || alike_object)
            && self.memos.name_alike(from, to)
            && self.effects.name_alike(from, to)
            && carried(from) == carried(to)
            && (self.knowledge.iter())
                .all(|known| known.contains(from.slot) == known.contains(to.slot))
    }
}
