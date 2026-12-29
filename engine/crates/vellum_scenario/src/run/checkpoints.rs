//! Optional oracle assertions at priority after a cast, and at the final snapshot.

use vellum_card::{Ability, Behavior, Effect, Subtypes, Types};
use vellum_engine::chosen::ANOTHER;
use vellum_engine::state::StackEntry;
use vellum_engine::{CardTable, DecisionKind, Layout, Opt, SignedNumber, Step};
use vellum_scenario_types::{SnapshotRef, SpellState};

use super::snapshot::play_snapshot;
use super::{Runner, answer};
use crate::setup::{Slots, with_shared_layout};
use crate::{Action, Assertion, Failure, Scenario};

/// Append the final snapshot, tracking random discards as the oracles choose their own.
/// Keep a failing script unchanged so the trace reports its original failure.
pub(crate) fn with_snapshot(
    table: &'static CardTable,
    scenario: &Scenario,
    checkpoints: bool,
) -> (Scenario, Option<usize>) {
    with_shared_layout(
        table,
        scenario,
        Slots::Dealt,
        scenario,
        |t, s, script| export(Runner::from_shared_position(t, s), script, checkpoints),
        |t, s, script| export(Runner::from_shared_position(t, s), script, checkpoints),
    )
    .unwrap_or((*scenario, None))
}

fn export<L: Layout>(
    mut runner: Runner<L>,
    scenario: &Scenario,
    checkpoints: bool,
) -> Result<(Scenario, Option<usize>), Failure> {
    let mut actions = Vec::new();
    let mut pending = Vec::new();
    let mut final_facts = Vec::new();
    let facts = play_snapshot(&mut runner, scenario, true, |r, step, action| {
        if !checkpoints {
            return;
        }
        if let Step::Decide(d) = step {
            if d.kind == DecisionKind::Priority {
                // A trigger may be above the spell, and another cast may respond to it.
                // Follow the chosen card, even when several spells have the same name.
                let stack = r.s.stack();
                pending.retain(|&slot| {
                    stack
                        .iter()
                        .any(|e| e.spell().is_some_and(|o| o.slot == slot))
                });
                if let Some(top) = stack.last().and_then(StackEntry::spell)
                    && let Some(i) = pending.iter().position(|&slot| slot == top.slot)
                {
                    pending.swap_remove(i);
                    r.checkpoint(&mut actions);
                }
                if let Some(cast @ Action::Cast { .. }) = action
                    && let Some(choice) = answer(&r.t, &r.s, d, &cast)
                    && let Some(Opt::Cast { slot, .. }) = d.candidates.option(choice)
                {
                    pending.push(slot);
                }
            }
            if action.is_none() {
                r.permanent_checks(&mut final_facts);
            }
        }
        actions.extend(action);
    })?;
    if !checkpoints {
        if facts.is_empty() {
            return Ok((*scenario, None));
        }
        actions.reserve(scenario.actions.len() + facts.len());
        actions.extend_from_slice(scenario.actions);
    }
    let snapshot = (!facts.is_empty()).then_some(actions.len());
    actions.extend(facts.into_iter().map(Action::assert));
    actions.extend(final_facts);
    if actions.len() == scenario.actions.len() {
        return Ok((*scenario, None));
    }
    // Scenarios borrow static slices. The dump writes this extended script once.
    Ok((
        Scenario {
            actions: actions.leak(),
            ..*scenario
        },
        snapshot,
    ))
}

fn has_monstrosity(ability: &Ability) -> bool {
    matches!(ability.body(), Behavior::Data(effect)
        if effect.any(&|instruction| matches!(instruction, Effect::Monstrosity(_))))
}

impl<L: Layout> Runner<L> {
    fn checkpoint(&self, actions: &mut Vec<Action>) {
        for (depth, entry) in self.s.stack().iter().rev().enumerate() {
            if let Some(state) = self.spell_state(entry) {
                actions.push(Action::assert(Assertion::SpellState {
                    depth: u16::try_from(depth).expect("a stack index fits in u16"),
                    state,
                }));
            }
        }
        self.permanent_checks(actions);
    }

    pub(super) fn spell_state(&self, entry: &StackEntry<L>) -> Option<SpellState> {
        // Read the actual object, including copies and spells cast face down (see CR 707.10
        // and CR 708.4). The stack entry supplies the chosen face and X (see CR 202.3e).
        let slot = entry.spell()?.slot;
        let s = &self.s;
        let types = s.types(&self.t, slot);
        let (subtypes, all_creature_types) = self.snapshot_subtypes(slot);
        Some(SpellState {
            colors: s.colors(&self.t, slot),
            types,
            subtypes,
            all_creature_types,
            mana_value: u32::try_from(vellum_engine::query::spell_mana_value(&self.t, entry))
                .unwrap_or(u32::MAX),
            pt: types.contains(Types::CREATURE).then(|| {
                (
                    s.power(&self.t, slot).to_i16_saturating(),
                    s.toughness(&self.t, slot).to_i16_saturating(),
                )
            }),
        })
    }

    pub(super) fn snapshot_subtypes(&self, slot: L::Slot) -> (Subtypes, bool) {
        let current = self.s.subtypes_now(&self.t, slot);
        let all = current.has_creature_type(ANOTHER);
        let mut subtypes = current
            .iter(self.t.subtypes())
            .filter(|subtype| {
                !all || !subtype
                    .card_type()
                    .intersects(Types::CREATURE.union(Types::KINDRED))
            })
            .fold(Subtypes::NONE, Subtypes::with);
        if current.every_nonbasic_land_type() {
            for i in 0..vellum_engine::chosen::NONBASIC_LAND_TYPE_COUNT {
                if let Some(subtype) = vellum_engine::chosen::nonbasic_land_type(i) {
                    subtypes = subtypes.with(subtype);
                }
            }
        }
        (subtypes, all)
    }

    fn permanent_checks(&self, out: &mut Vec<Action>) {
        let s = &self.s;
        for &slot in s.battlefield() {
            if s.object(slot).face().is_face_down() {
                continue;
            }
            let first = self.snapshot_ref(slot);
            let value = u8::try_from(s.mana_value(&self.t, slot)).unwrap_or(u8::MAX);
            let tokens = u16::try_from(s.multiplicity(slot)).unwrap_or(u16::MAX);
            out.extend((0..tokens).map(|k| {
                Action::assert(Assertion::ManaValue {
                    object: SnapshotRef {
                        index: first.index.saturating_add(k),
                        ..first
                    },
                    value,
                })
            }));
            // The name-based assertion cannot distinguish copies or a face-down card that
            // a harness counts by its card name. Use the same naming rule as battlefield_facts.
            let card = self.name(slot);
            if first.index == 0
                && !card.is_empty()
                && s.derived(slot).types.contains(Types::CREATURE)
                && s.copiable(slot)
                    .face(&self.t)
                    .abilities
                    .iter()
                    .any(has_monstrosity)
                && self
                    .permanents(first.player, card)
                    .all(|other| !s.object(other).face().is_face_down())
            {
                out.push(Action::assert(Assertion::Monstrous {
                    player: first.player,
                    card,
                    monstrous: s.is_monstrous(slot),
                }));
            }
        }
    }
}
