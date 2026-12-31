//! Triggered abilities that each token of a stack has or causes for itself, applied once to the
//! whole stack rather than once for each copy.
//!
//! Implements: none. Resolves the batches its parent module declares.

use vellum_card::{Ability, Effect, TriggerEvent};
use vellum_kernel::stacks::{TokenMultiplicity as _, TriggerBatch as _};

use super::{BatchOutcome, finish_batch};
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::resolution::Resolution;
use crate::state::{StackEntry, StackItem, State, TargetPlaces};
use crate::table::GameTable;

/// Resolves a `per_member` self-mutating trigger (such as Prowess):
/// - If `count == multiplicity(source)`, applies the mutation once to the whole stack.
/// - If `count < multiplicity(source)` (e.g., 1 copy was peeled or Stifled), splits `count`
///   tokens off the stack via [`State::split_token_stack`] and applies once to the split stack.
/// - If `count > multiplicity(source)`, applies once to the surviving stack (and keeps the
///   remainder only if the trigger event itself can have multiplicity > 1).
/// - An ability that each token resolves apart ([`grows_apart`]) applies to one token split off, and
///   the other copies stay on the stack.
pub(super) fn resolve_per_member_self<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut entry: StackEntry<L>,
    ability: &'static Ability,
    legal: TargetPlaces<L>,
) -> Result<BatchOutcome, Full> {
    let waiting = entry.batch.count();
    let apart = grows_apart(t, ability);
    let count = if apart { 1 } else { waiting };
    let mut keep_remaining = Some(waiting - count).filter(|&left| left > 0);

    if let Some(source) = entry.source()
        && s.permanent(source).is_some()
    {
        let mult = s.multiplicity(source.slot);
        if count < mult {
            let split_slot = s.split_token_stack_resolving(sink, source.slot, count)?;
            let split_ref = s.object_ref(split_slot);
            if let StackItem::Triggered { ref mut of, .. } = entry.item {
                of.source = Some(split_ref);
            }
        } else if count > mult
            && !ability.trigger().is_some_and(|tr| {
                matches!(
                    tr.event,
                    TriggerEvent::Casts
                        | TriggerEvent::CastsFrom(_)
                        | TriggerEvent::CastUsingTeamwork
                        | TriggerEvent::PlaysFrom { .. }
                        | TriggerEvent::Step(_)
                        | TriggerEvent::Attacks
                        | TriggerEvent::AttacksBattle
                        | TriggerEvent::TurnedFaceUp
                        | TriggerEvent::ClassLevel(_)
                        | TriggerEvent::BecomesMonstrous
                )
                    // A watcher may hear a whole stack of others become renowned.
                    || tr.is_this(TriggerEvent::BecomesRenowned)
            })
        {
            keep_remaining = Some(count - mult);
        }
    }

    resolve_once(s, t, sink, entry, ability, legal, keep_remaining)
}

/// Whether each token of a stack resolves its `ability` apart from the others': a training or evolve
/// ability, in a game with an ability that may trigger as it puts its counter. What triggers then
/// resolves before the next token's ability does (see [CR 405.5]): "When all players pass in
/// succession, the top (last-added) spell or ability on the stack resolves." So the second Renegade
/// Krasis to evolve gives the first a counter, and the first gave the second none.
///
/// [CR 405.5]: https://yawgatog.com/resources/magic-rules/#R4055
fn grows_apart(t: &GameTable, ability: &Ability) -> bool {
    crate::zones::counters::listened(t) && (ability.is_evolve() || ability.is_training())
}

/// Whether each token of a stack triggers `ability` for itself alone (see CR 603.2c), so that what
/// it triggered on is one of them: a permanent that entered, attacked, became tapped or untapped,
/// was tapped by a player, dealt damage, was dealt damage, transformed, became renowned, phased
/// in, fought, changed controllers or got counters. A "one or more" ability triggers once for them all, except that
/// one about counters put on a permanent says "one or more counters", and triggers for each.
pub(crate) fn each_token_triggers(ability: &Ability) -> bool {
    ability.trigger().is_some_and(|trigger| {
        matches!(
            trigger.event,
            TriggerEvent::CountersPut(_)
                | TriggerEvent::CountersPutAnywhere
                | TriggerEvent::CounterThreshold { .. }
        ) || !trigger.batched
            && matches!(
                trigger.event,
                TriggerEvent::Enters
                    | TriggerEvent::Attacks
                    | TriggerEvent::AttacksBattle
                    | TriggerEvent::BecomesTapped
                    | TriggerEvent::BecomesTappedNotAttacking
                    | TriggerEvent::Taps
                    | TriggerEvent::BecomesUntapped
                    | TriggerEvent::DealsDamage { .. }
                    | TriggerEvent::IsDealtDamage { .. }
                    | TriggerEvent::IsDealtDamageAtLeast(_)
                    | TriggerEvent::Transforms
                    | TriggerEvent::BecomesRenowned
                    | TriggerEvent::PhasesIn
                    | TriggerEvent::Fights
                    | TriggerEvent::ControlChanges { .. }
            )
    })
}

/// Takes the source of `entry` off its stack where `ability` says "other" of it, so that the rest
/// of the stack is those others, as [`part_from_others`] does for what an ability triggered on. An
/// activated ability's source was taken off as it was activated.
pub(super) fn part_source_from_others<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    entry: &mut StackEntry<L>,
    ability: &Ability,
) -> Result<(), Full> {
    if L::Multiplicity::SUPPORTED
        && s.has_stacks()
        && let Some(source) = entry.source()
        && s.permanent(source).is_some()
        && s.multiplicity(source.slot) > 1
        && ability.names_others_than_source()
        && let StackItem::Triggered { of, .. } = &mut entry.item
    {
        let split = s.split_token_stack(sink, source.slot, 1)?;
        of.source = Some(s.object_ref(split));
    }
    Ok(())
}

/// Takes the token that `entry` triggered on off its stack where `ability` says "another" or "each
/// other" of it, so that the rest of the stack is those others: they can be chosen, counted and
/// acted on while the token itself is left out.
pub(super) fn part_from_others<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    entry: &mut StackEntry<L>,
    ability: &Ability,
) -> Result<(), Full> {
    if L::Multiplicity::SUPPORTED
        && s.has_stacks()
        && let StackItem::Triggered { info, .. } = &mut entry.item
        && let Some(one) = info.object
        && s.permanent(one).is_some()
        && s.multiplicity(one.slot) > 1
        && each_token_triggers(ability)
        && ability.names_others_than_triggered_on()
    {
        let split = s.split_token_stack(sink, one.slot, 1)?;
        info.object = Some(s.object_ref(split));
    }
    Ok(())
}

/// Whether `ability` only puts counters on the permanent it triggered on, as in "whenever a
/// creature you control deals combat damage, put that many +1/+1 counters on it".
pub(super) fn counts_each_actor(ability: &Ability, effect: &Effect) -> bool {
    each_token_triggers(ability)
        && matches!(
            effect,
            Effect::AddCounters {
                objects: vellum_card::Objects::TriggeredOn,
                ..
            }
        )
}

/// Resolves an ability that acts on the permanent it triggered on ([`counts_each_actor`]) once
/// for the whole stack of tokens that triggered it, which gives
/// each token what its own copy would. The copies of another ability of the same kind stay on the
/// stack. With fewer copies than tokens, as after one was countered, that many tokens are split
/// off.
pub(super) fn resolve_for_each_actor<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut entry: StackEntry<L>,
    ability: &'static Ability,
    legal: TargetPlaces<L>,
) -> Result<BatchOutcome, Full> {
    let count = entry.batch.count();
    let mut keep_remaining = None;
    if let StackItem::Triggered { info, .. } = &mut entry.item
        && let Some(actor) = info.object
        && s.permanent(actor).is_some()
    {
        let tokens = s.multiplicity(actor.slot);
        if count < tokens {
            let split = s.split_token_stack_resolving(sink, actor.slot, count)?;
            info.object = Some(s.object_ref(split));
        } else if count > tokens {
            // Copies whose own token has gone find nothing.
            keep_remaining = Some((count / tokens - 1) * tokens).filter(|&left| left > 0);
        }
    }
    resolve_once(s, t, sink, entry, ability, legal, keep_remaining)
}

/// Resolves `entry` a single time for all its copies but `keep_remaining`, which stay on the
/// stack.
fn resolve_once<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: StackEntry<L>,
    ability: &'static Ability,
    legal: TargetPlaces<L>,
    keep_remaining: Option<u64>,
) -> Result<BatchOutcome, Full> {
    let popped = if let Some(rem) = keep_remaining {
        s.set_top_batch_count(rem);
        sink.enter_resolution(|| s.stack().len() - 1);
        false
    } else {
        let _ = s.pop_resolving_entry(t);
        sink.enter_resolution(|| s.stack().len());
        true
    };

    let mut resolution = Resolution::new(entry, ability, legal, None);
    let mut game = Game::new(s, t, sink);
    crate::coverage::hit(ability);
    let flow = interpret::resolve(&mut game, &mut resolution);
    let paused = interpret::finish(&mut game, flow)?;
    debug_assert!(!paused, "a non-asking per-member trigger paused");
    if game.state.outcome().is_some() {
        return Ok(BatchOutcome::Resolved);
    }
    finish_batch(game.state, t, game.sink, &resolution.entry, popped)?;
    Ok(BatchOutcome::Resolved)
}
