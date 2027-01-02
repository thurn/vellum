//! Triggered abilities that each token of a stack has or causes for itself, applied once to the
//! whole stack rather than once for each copy.
//!
//! Implements: none. Resolves the batches its parent module declares.

use vellum_card::{Ability, Behavior, Effect, Modification, Subject, TriggerEvent};
use vellum_kernel::event::Listens;
use vellum_kernel::ids::SlotId as _;
use vellum_kernel::stacks::TriggerBatch as _;

use super::{BatchOutcome, finish_batch};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, Sink};
use crate::resolution::Resolution;
use crate::state::{ObjectRef, StackEntry, StackItem, State, TargetPlaces, Zone};
use crate::table::{Capability, GameTable};
use crate::zones::counters;

/// Resolves a `per_member` self-mutating trigger (such as Prowess):
/// - If `count == multiplicity(source)`, applies the mutation once to the whole stack.
/// - If `count < multiplicity(source)` (e.g., 1 copy was peeled or Stifled), splits `count`
///   tokens off the stack via [`State::split_token_stack`] and applies once to the split stack.
/// - If `count > multiplicity(source)`, applies once to the surviving stack (and keeps the
///   remainder unless the event is known to come once for each token, [`comes_once`]).
pub(super) fn resolve_per_member_self<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: StackEntry<L>,
    ability: &'static Ability,
    legal: TargetPlaces<L>,
) -> Result<BatchOutcome, Full> {
    let count = entry.batch.count();
    let mut keep_remaining = None;

    if let Some(source) = entry.source()
        && s.permanent(source).is_some()
    {
        let mult = s.multiplicity(source.slot);
        if count > mult && !ability.trigger().is_some_and(comes_once) {
            keep_remaining = Some(count - mult);
        }
    }

    let acts_on = entry.source();
    resolve_once(s, t, sink, entry, ability, legal, keep_remaining, acts_on)
}

/// Whether an ability with `trigger` triggers once for each token of its source's stack as its event
/// happens, however many objects the event is about. More copies than tokens are then those of tokens
/// that have gone. For any other event they may be further occurrences for the tokens that stay.
fn comes_once(trigger: &vellum_card::Trigger) -> bool {
    matches!(
        trigger.event,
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
        || trigger.is_this(TriggerEvent::BecomesRenowned)
}

/// Whether the abilities that a stack of tokens triggered at once, each of which changes only its own
/// source, resolve one at a time, because something in the game tells that from one change to the
/// whole stack:
/// - An ability may trigger as counters are put, and what triggers then resolves before the next
///   token's ability does (see [CR 405.5]): "When all players pass in succession, the top (last-added)
///   spell or ability on the stack resolves." So the second Renegade Krasis to evolve gives the first a
///   counter, and the first gave the second none.
/// - A permanent sees the others that leave together with it, and not those that left before.
/// - "One or more permanents become tapped" is once for a stack, and once for each token in turn.
/// - A control-change trigger resolves after each token changes control (see [CR 405.5]).
///
/// [CR 405.5]: https://yawgatog.com/resources/magic-rules/#R4055
pub(super) fn changes_apart(t: &GameTable, effect: &Effect) -> bool {
    let heard = t.listens_anywhere();
    let any = |test: &dyn Fn(&Effect) -> bool| effect.any(&|part| test(part));
    any(&|part| matches!(part, Effect::AddCounters { .. }))
        && (counters::listened(t) || heard.hears(EventKind::State))
        || any(&|part| matches!(part, Effect::Tap(_) | Effect::Untap(_)))
            && (heard.hears(EventKind::TappedTogether) || heard.hears(EventKind::State))
        || any(&|part| {
            matches!(
                part,
                Effect::Modify { modifications, .. }
                    if modifications.iter().any(|m| {
                        matches!(m, Modification::Control | Modification::ControlBy(_))
                    })
            )
        }) && (heard.hears(EventKind::ControlChanged) || heard.hears(EventKind::State))
        || effect.removes_a_permanent()
            && (heard.intersects(Listens::LOOKING_BACK) || heard.hears(EventKind::State))
}

/// Has the triggered ability on top of the stack resolve for one token, where its source is a stack
/// of them or it names a stack that it triggered on: that token leaves its stack before anything of
/// the ability is carried out, so whatever the ability does to "this" or to "that creature", whatever
/// its player answers and whatever the game notes about it is one token's. An ability that does
/// the same for any of the tokens needs none of its own ([`ignores_its_source`]).
///
/// Where the entry stands for several copies of each token's ability, as for two events, the token
/// takes all of its own ([`State::split_token_stack`]).
pub(in crate::stack) fn part_one_token<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    ability: Option<&'static Ability>,
) -> Result<(), Full> {
    let Some(ability) = ability else {
        return Ok(());
    };
    let stack_of = |s: &State<L>, object: Option<ObjectRef<L>>| {
        object.filter(|&object| s.permanent(object).is_some() && s.multiplicity(object.slot) > 1)
    };
    let top = |s: &State<L>| {
        let entry = s.stack().last()?;
        let StackItem::Triggered { of, info } = entry.item else {
            return None;
        };
        Some((of.source, info.object, entry.batch))
    };
    let Some((source, object, _)) = top(s) else {
        return Ok(());
    };
    if let Some(stack) = stack_of(s, source)
        && (!ignores_its_source(t, ability)
            // Once a stacked Saga has reached its final chapter, each token is sacrificed after
            // its own chapter trigger leaves the stack (see CR 715.4).
            || (ability.chapter_numbers().is_some()
                && crate::saga::reached_final_chapter(s, t, stack.slot)))
    {
        let about_itself = object == source;
        let one = Some(split_off(s, t, sink, stack)?);
        // The split gave the token its own copies of the abilities that the whole stack triggered,
        // the top of the stack first. Any other ability is of one token, and takes this one.
        if top(s).is_some_and(|(source, ..)| source != one) {
            s.name_token_at(top_place(s), one, None);
        }
        if about_itself && let Some(trigger) = ability.trigger() {
            match trigger.subject {
                Subject::A(_) | Subject::ThisOr(_) => {
                    // Of its own copies, those about itself come first.
                    let copies = top(s).map_or(1, |(.., batch)| batch.count());
                    let tokens = s.multiplicity(stack.slot) + 1;
                    s.part_stack_entry(s.stack().len() - 1, (copies / tokens).max(1))?;
                    s.name_token_at(top_place(s), None, one);
                }
                Subject::This => s.name_token_at(top_place(s), None, one),
                // "Another" is each of those that stay.
                Subject::Another(_)
                | Subject::Carried(_)
                | Subject::AttachedTo
                | Subject::AttackingYouOrYourPlaneswalkers => {}
            }
        }
    }
    let Some((_, object, batch)) = top(s) else {
        return Ok(());
    };
    if let Some(stack) = stack_of(s, object)
        && each_token_triggers(ability)
        && ability.names_triggered_on()
    {
        let tokens = s.multiplicity(stack.slot);
        let one = split_off(s, t, sink, stack)?;
        // The split gave the token its share of each batch with at least `tokens` copies, the top
        // of the stack first. Any smaller top entry still belongs to the stack and takes this one.
        if top(s).is_some_and(|(_, object, _)| object != Some(one)) {
            let copies = (batch.count() / tokens).max(1);
            s.part_stack_entry(top_place(s), copies)?;
            s.name_token_at(top_place(s), None, Some(one));
        }
        name_in_others(s, t, stack, one, tokens)?;
    }
    Ok(())
}

/// The position of the top entry of the stack.
fn top_place<L: Layout>(s: &State<L>) -> usize {
    s.stack().len() - 1
}

/// Gives `one`, a token that has just left `stack`, which held `tokens`, its share of the copies
/// of every other ability below the top that triggered once for each of those tokens. Without that,
/// each such ability would take a token of its own off the stack, and they would not be about the
/// same one.
fn name_in_others<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    stack: ObjectRef<L>,
    one: ObjectRef<L>,
    tokens: u64,
) -> Result<(), Full> {
    let about = |s: &State<L>, place: usize| {
        let StackItem::Triggered { of, info } = s.stack()[place].item else {
            return None;
        };
        (info.object == Some(stack)).then_some((of, info))
    };
    let Some(StackItem::Triggered { of: mine, .. }) = s.stack().last().map(|top| top.item) else {
        return Ok(());
    };
    // The abilities and events already given their share. The top ability has its own.
    let mut seen = Vec::new();
    // From the top down, so that parting an entry moves none still to be read.
    for place in (0..top_place(s)).rev() {
        let Some((of, info)) = about(s, place) else {
            continue;
        };
        let ability = crate::stack::trigger::ability(t, &of);
        if of == mine
            || seen.contains(&(of, info))
            || !each_token_triggers(ability)
            || !ability.names_triggered_on()
        {
            continue;
        }
        seen.push((of, info));
        // One token's triggers may stand in several entries, and `split_off` may already have
        // given `one` its share from any entry with at least `tokens` copies.
        let mut for_one = info;
        for_one.object = Some(one);
        let count_for = |wanted| -> u64 {
            (0..top_place(s))
                .filter(|&below| {
                    matches!(
                        s.stack()[below].item,
                        StackItem::Triggered { of: o, info: i } if o == of && i == wanted
                    )
                })
                .map(|below| s.stack()[below].batch.count())
                .sum()
        };
        let remaining = count_for(info);
        let already = count_for(for_one);
        let desired = ((remaining + already) / tokens).max(1);
        let mut share = desired.saturating_sub(already);
        for below in (0..=place).rev() {
            if share > 0 && about(s, below) == Some((of, info)) {
                let take = s.stack()[below].batch.count().min(share);
                let its = s.part_stack_entry(below, take)?;
                s.name_token_at(its, None, Some(one));
                share -= take;
            }
        }
    }
    Ok(())
}

/// Splits one token off `stack`, merging the alike tokens that nothing names first if the game has no
/// slot left for it.
fn split_off<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    stack: ObjectRef<L>,
) -> Result<ObjectRef<L>, Full> {
    if !L::Slot::pool().any(|slot| s.object(slot).zone() == Zone::Nowhere) {
        crate::zones::tokens::reclaim_token_slots(s, t, sink, Bitboard::single(stack.slot))?;
    }
    let one = s.split_token_first(sink, stack.slot, 1)?;
    Ok(s.object_ref(one))
}

/// Whether `ability` resolves the same whichever token of a stack is its source
/// ([`Effect::is_same_for_any_source`]), so that alike abilities of several tokens may share one entry
/// and one source.
pub(crate) fn ignores_its_source(t: &GameTable, ability: &Ability) -> bool {
    if matches!(
        ability.designation(),
        vellum_card::Designation::LevelUp(_) | vellum_card::Designation::ToSolve
    ) {
        return false;
    }
    let effects_ignore = match ability.modes() {
        Some(modal) => {
            modal.shared.is_none_or(Effect::is_same_for_any_source)
                && modal
                    .modes
                    .iter()
                    .all(|m| m.effect.is_same_for_any_source())
        }
        None => matches!(ability.body(), Behavior::Data(effect) if effect.is_same_for_any_source()),
    };
    effects_ignore
        && !ability.names_others_than_source()
        // Each token created remembers which token created it.
        && !t.can(Capability::LinksCreatedTokens)
        && !t.can(Capability::NamesCreator)
}

/// Whether each token of a stack triggers `ability` for itself alone (see CR 603.2c), so that what
/// it triggered on is one of them ([`TriggerEvent::names_one_permanent`]). A "one or more" ability
/// triggers once for them all, except that one about counters put on a permanent says "one or more
/// counters", and triggers for each.
pub(crate) fn each_token_triggers(ability: &Ability) -> bool {
    ability.trigger().is_some_and(|trigger| {
        trigger.event.names_one_permanent()
            && (!trigger.batched
                || matches!(
                    trigger.event,
                    TriggerEvent::CountersPut(_)
                        | TriggerEvent::CountersPutAnywhere
                        | TriggerEvent::CounterThreshold { .. }
                ))
    })
}

/// Whether `ability` only puts counters on the permanent it triggered on, as in "whenever a
/// creature you control deals combat damage, put that many +1/+1 counters on it".
/// Not where an ability may trigger as the counters are put ([`changes_apart`]).
pub(super) fn counts_each_actor(t: &GameTable, ability: &Ability, effect: &Effect) -> bool {
    each_token_triggers(ability)
        && !changes_apart(t, effect)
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
    entry: StackEntry<L>,
    ability: &'static Ability,
    legal: TargetPlaces<L>,
) -> Result<BatchOutcome, Full> {
    let count = entry.batch.count();
    let mut keep_remaining = None;
    let mut acts_on = None;
    if let StackItem::Triggered { info, .. } = &entry.item
        && let Some(actor) = info.object
        && s.permanent(actor).is_some()
    {
        let tokens = s.multiplicity(actor.slot);
        acts_on = Some(actor);
        if count > tokens {
            // Copies whose own token has gone find nothing.
            keep_remaining = Some((count / tokens - 1) * tokens).filter(|&left| left > 0);
        }
    }
    resolve_once(s, t, sink, entry, ability, legal, keep_remaining, acts_on)
}

/// Resolves `entry` a single time for all its copies but `keep_remaining`, which stay on the
/// stack. It acts on `acts_on`, its source or what it triggered on. Where that is a stack of more
/// tokens than the entry has copies, as many tokens leave it once the entry has left the stack.
#[allow(
    clippy::too_many_arguments,
    reason = "the entry with what the caller found of it"
)]
fn resolve_once<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut entry: StackEntry<L>,
    ability: &'static Ability,
    legal: TargetPlaces<L>,
    keep_remaining: Option<u64>,
    acts_on: Option<ObjectRef<L>>,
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

    let copies = entry.batch.count();
    if let Some(stack) = acts_on
        && s.permanent(stack).is_some()
        && copies < s.multiplicity(stack.slot)
        && let StackItem::Triggered { of, info } = &mut entry.item
    {
        // When resolving a popped entry of the stack's own ability, those `copies` tokens have
        // already had their copies of `of` leave the stack, so remaining copies stay with the rest.
        let part = if popped && of.source == acts_on {
            s.split_tokens_without(sink, stack.slot, copies, *of)?
        } else {
            s.split_token_stack(sink, stack.slot, copies)?
        };
        let part = Some(s.object_ref(part));
        if of.source == acts_on {
            of.source = part;
        }
        if info.object == acts_on {
            info.object = part;
        }
    }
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
