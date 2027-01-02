//! State-triggered abilities: matching them after the board changes (CR 603.8).
//!
//! Implements: none. Matches state triggers under the rules declared by its parent module.

use vellum_card::{ChosenKind, Condition, Filter, Node};
use vellum_kernel::stacks::TriggerBatch as _;

use crate::card::TriggerEvent;
use crate::filter::Evaluate as _;
use crate::state::{ObjectRef, StackEntry, StackItem};

use super::{
    AbilityController, AbilityIx, AbilityRef, Capability, EventKind, FaceIx, Full, GameTable,
    Layout, PendingTrigger, Queue, State, Trigger, TriggerInfo, TriggeredAbility, Words, away,
    away_controllers, enqueue, of_permanent, waiting_or_on_stack,
};

/// Triggers each state-triggered ability whose condition holds now and that is neither waiting to
/// be put on the stack nor on it ([CR 603.8]): "These abilities trigger as soon as the game state
/// matches the condition. ... A state-triggered ability doesn't trigger again until the ability has
/// resolved, has been countered, or has otherwise left the stack. Then, if the object with the
/// ability is still in the same zone and the game state still matches its trigger condition, the
/// ability will trigger again." Whether one is waiting or on the stack is found there, by its source
/// and ability, so nothing else records it; a source that changed zones is a new object, whose
/// ability is another.
///
/// Checked as state-based actions are, and after each instruction of a spell or ability that
/// resolves from the stack, `resolving`, because the condition may hold only until the next one
/// ([`crate::interpret::Run::carry_out`]). A trigger made then waits until the resolution is over.
/// `resolving` itself counts as on the stack. Both checks are behind the game's
/// [`EventKind::State`] listeners: a game none of whose cards has a state trigger pays one AND, and
/// the rest is out of line.
///
/// The permanents' state triggers are read only when they are due ([`State::states_due`]): after
/// the layer results were stored, or while one of them waits or is on the stack. A condition the
/// kernel calls [`watched`] reads only what marks the layer results stale when it changes, so it
/// cannot begin to hold between two recomputes. One that waits or is on the stack keeps them due,
/// because leaving the stack marks nothing stale and the check after it must trigger the ability
/// again if its condition still holds. A game with a state trigger that is not watched
/// ([`Capability::UnwatchedStateTrigger`]) reads them at every check. So does one whose cards grant
/// a state trigger, as "It gains 'When you don't control a legendary Vampire, exile this
/// creature.'" does: a granted one is matched from the table of grants, for each permanent that has
/// it. In debug builds, a check
/// that skips them asserts that none would have triggered.
///
/// [CR 603.8]: https://yawgatog.com/resources/magic-rules/#R6038
/// [`watched`]: vellum_kernel::static_ability::watched
#[inline]
pub(crate) fn match_states<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
) -> Result<(), Full> {
    if t.listens_anywhere().hears(EventKind::State) {
        match_states_out_of_line(s, t, resolving)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn match_states_out_of_line<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
) -> Result<(), Full> {
    let kind = EventKind::State;
    if t.listens_any().hears(kind) && s.listening().unwrap_or(t.listens_any()).hears(kind) {
        if s.states_due()
            || t.can(Capability::UnwatchedStateTrigger)
            || t.can(Capability::PermanentStateTrigger)
        {
            let mut pending = false;
            let mut known = Known::default();
            for i in 0..s.battlefield().len() {
                let slot = s.battlefield()[i];
                let what = s.definition(slot);
                if !what.may_listen(t).hears(kind) {
                    continue;
                }
                let (card, face) = what.record(t);
                for l in t.listeners(card, face, kind) {
                    if s.has_ability(slot, l.ability) {
                        pending |= state_trigger(
                            s, t, resolving, &mut known, slot, card, face, l.ability, l.trigger,
                        )?;
                    }
                }
            }
            s.set_states_due(pending);
        } else {
            #[cfg(debug_assertions)]
            none_would_trigger(s, t, resolving);
        }
    }
    if t.can(Capability::LendsTriggers) {
        for (of, trigger) in super::other_zones::lent(s, t, kind)? {
            state_trigger_of(s, t, resolving, of, &trigger, None)?;
        }
    }
    if t.listens_granted().hears(kind) && !s.grant_rows().is_empty() {
        super::other_zones::match_granted(s, t, kind, None, &mut |s, trigger, of, words| {
            state_trigger_through(s, t, resolving, of, trigger, words)
        })?;
    }
    if t.listens_away().hears(kind) {
        for &slot in s.in_game_order(t, away(s, t))?.iter() {
            let zone = s.object(slot).zone();
            let (card, face) = s.definition(slot).record(t);
            let source = Some(s.object_ref(slot));
            for controller in away_controllers(s, slot).in_seat_order() {
                for l in t.away_listeners(card, face, kind) {
                    if l.zones.contains(zone)
                        && s.has_ability(slot, l.ability)
                        && !s.lost_abilities_in_graveyard(t, slot)
                    {
                        let ability = TriggeredAbility::own(l.ability);
                        let of = AbilityRef {
                            source,
                            card,
                            face,
                            ability,
                            controller: controller.into(),
                        };
                        state_trigger_of(s, t, resolving, of, l.trigger, None)?;
                    }
                }
            }
        }
    }
    Ok(())
}

/// Asserts that no state trigger on the battlefield would trigger now: [`match_states`] skipped
/// them because nothing marked the layer results stale and none was waiting or on the stack, so
/// a condition that holds now began to hold through a change the kernel does not watch
/// ([`vellum_kernel::static_ability::watched`], [`vellum_kernel::static_ability::Inputs`]).
#[cfg(debug_assertions)]
fn none_would_trigger<L: Layout>(s: &State<L>, t: &GameTable, resolving: Option<&StackEntry<L>>) {
    let kind = EventKind::State;
    for &slot in s.battlefield() {
        let what = s.definition(slot);
        if !what.may_listen(t).hears(kind) {
            continue;
        }
        let (card, face) = what.record(t);
        for l in t.listeners(card, face, kind) {
            if s.has_ability(slot, l.ability) {
                let of = of_permanent(s, slot, card, face, TriggeredAbility::own(l.ability));
                let holds = if let TriggerEvent::State(_) = l.trigger.event {
                    !matches!(due(s, t, resolving, of, l.trigger, &mut None), Due::No)
                } else if let TriggerEvent::PermanentState { filter, condition } = l.trigger.event {
                    let mut any = false;
                    permanent_state_due(s, t, resolving, of, filter, condition, None, &mut |_| {
                        any = true;
                        true
                    });
                    any
                } else {
                    false
                };
                assert!(
                    !holds,
                    "a state trigger began to hold with nothing marking the layer results stale"
                );
            }
        }
    }
}

/// The answers to [`shared`] state-trigger conditions already found in one call of
/// [`match_states`]: the card, face, ability and controller they were found for, and whether
/// the condition holds. It has room for four and does not allocate; once full, later
/// permanents are evaluated without being stored.
#[derive(Default)]
struct Known<L: Layout>([Option<Answer<L>>; 4]);

/// A [`Known`] entry: card, face, ability, controller, and whether the condition holds.
type Answer<L> = (
    <L as Layout>::Card,
    FaceIx,
    AbilityIx,
    AbilityController<L>,
    bool,
);

/// Triggers the state-triggered ability `ability` of the object in `slot`, if its condition
/// holds and it is neither waiting nor on the stack ([`match_states`]). Returns whether it is
/// now waiting or on the stack.
///
/// Permanents with the same card, face, ability and controller get the same answer from a
/// [`shared`] condition, so it is read once and kept in `known`, unless a text change is in
/// force on the permanent: it may change which land type the condition names, so such a
/// permanent is always evaluated on its own and its answer is never stored. Whether the
/// ability is waiting or on the stack is still asked for each permanent.
#[allow(
    clippy::too_many_arguments,
    reason = "the key of the answer, spelled out"
)]
fn state_trigger<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
    known: &mut Known<L>,
    slot: L::Slot,
    card: L::Card,
    face: FaceIx,
    ability: AbilityIx,
    trigger: &Trigger,
) -> Result<bool, Full> {
    let of = of_permanent(s, slot, card, face, TriggeredAbility::own(ability));
    if matches!(trigger.event, TriggerEvent::PermanentState { .. }) {
        return state_trigger_of(s, t, resolving, of, trigger, None);
    }
    let TriggerEvent::State(condition) = trigger.event else {
        unreachable!("a listener of state triggers is a state trigger");
    };
    if !vellum_kernel::static_ability::shared(condition) || s.words_of(slot) != Words::NONE {
        return state_trigger_of(s, t, resolving, of, trigger, None);
    }
    let key = (card, face, ability, of.controller);
    let at = known
        .0
        .iter()
        .flatten()
        .position(|k| key == (k.0, k.1, k.2, k.3));
    let answer = at.and_then(|i| known.0[i].map(|k| k.4));
    let mut asked = answer;
    let result = state_trigger_of(s, t, resolving, of, trigger, Some(&mut asked));
    if let (None, Some(holds)) = (answer, asked)
        && let Some(room) = known.0.iter_mut().find(|k| k.is_none())
    {
        *room = Some((key.0, key.1, key.2, key.3, holds));
    }
    result
}

/// [`state_trigger`] for the ability `of`, whose controller the caller chose: one of the
/// players of [`away_controllers`]. Each player's instance of a card's ability in a shared
/// zone waits or is on the stack apart from the other's. Returns whether it is now waiting or
/// on the stack, or may be: an intervening "if" may still have refused it.
fn state_trigger_of<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
    of: AbilityRef<L, TriggeredAbility>,
    trigger: &Trigger,
    known: Option<&mut Option<bool>>,
) -> Result<bool, Full> {
    if let TriggerEvent::PermanentState { filter, condition } = trigger.event {
        return permanent_state_trigger_through(s, t, resolving, of, filter, condition, None);
    }
    match due(s, t, resolving, of, trigger, known.unwrap_or(&mut None)) {
        Due::Pending => Ok(true),
        Due::Holds(pending) => enqueue(s, t, pending).map(|()| true),
        Due::No => Ok(false),
    }
}

/// [`state_trigger_of`] for an ability that an effect granted, whose text `words` changes where the
/// text that granted it was changed. It keeps them as it triggers.
fn state_trigger_through<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
    of: AbilityRef<L, TriggeredAbility>,
    trigger: &Trigger,
    words: Option<Words>,
) -> Result<(), Full> {
    if let TriggerEvent::PermanentState { filter, condition } = trigger.event {
        permanent_state_trigger_through(s, t, resolving, of, filter, condition, words)?;
        return Ok(());
    }
    if let Due::Holds(mut pending) = due_through(s, t, resolving, of, trigger, &mut None, words) {
        if let Some(words) = words {
            pending.words = Some(s.capture_ability_words(words)?);
        }
        enqueue(s, t, pending)?;
    }
    Ok(())
}

/// Matches a per-object state-triggered ability (`CR 603.8`) against each battlefield permanent
/// matching `filter`, deduplicating per candidate object.
fn permanent_state_trigger_through<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
    of: AbilityRef<L, TriggeredAbility>,
    filter: &'static Filter,
    condition: &'static Condition,
    words: Option<Words>,
) -> Result<bool, Full> {
    let mut fire = Vec::new();
    let mut pending =
        permanent_state_due(s, t, resolving, of, filter, condition, words, &mut |p| {
            fire.push(p);
            true
        });
    for mut p in fire {
        if let Some(words) = words {
            p.words = Some(s.capture_ability_words(words)?);
        }
        enqueue(s, t, p)?;
        pending = true;
    }
    Ok(pending)
}

/// Evaluates a per-object state-triggered ability against each matching permanent on the
/// battlefield, calling `each` for each candidate that triggers and is neither waiting nor on
/// the stack. Returns whether any candidate is already pending or triggered.
#[allow(
    clippy::too_many_arguments,
    reason = "the ability's parts, spelled out"
)]
fn permanent_state_due<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
    of: AbilityRef<L, TriggeredAbility>,
    filter: &'static Filter,
    condition: &'static Condition,
    words: Option<Words>,
    each: &mut impl FnMut(PendingTrigger<L>) -> bool,
) -> bool {
    let controller = of.controller.seat();
    let source = of.source.map(|source| source.slot);
    let on_battlefield = (of.source).is_some_and(|source| s.permanent(source).is_some());
    let resolved_words =
        words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)));
    let mut any_pending = false;
    for i in 0..s.battlefield().len() {
        let candidate = s.battlefield()[i];
        if !filter.matches(s, t, candidate, controller, &resolved_words) {
            continue;
        }
        let candidate_ref = s.object_ref(candidate);
        let same = |other: &AbilityRef<L, TriggeredAbility>, other_info: &TriggerInfo<L>| {
            (other.source, other.card, other.face, other.ability)
                == (of.source, of.card, of.face, of.ability)
                && (on_battlefield || other.controller == of.controller)
                && other_info.object == Some(candidate_ref)
        };
        if is_resolving(resolving, same) || super::waiting::waiting_or_on_stack_for(s, same) {
            any_pending = true;
            continue;
        }
        let info = TriggerInfo::new(Some(candidate_ref), controller, L::Count::default());
        let pending = PendingTrigger {
            of,
            info,
            words: None,
            batch: Default::default(),
        };
        if crate::interpret::holds_through(s, t, &pending, condition, words)
            && !reads_an_unmade_choice(s, t, of.source, condition)
        {
            any_pending |= each(pending);
        }
    }
    any_pending
}

/// Whether `resolving`, which has left the state's stack while its instructions are carried out, is
/// the triggered ability that `is` accepts. By the rules it is still on the stack until it has
/// resolved, so it does not trigger again before then ([`match_states`]).
fn is_resolving<L: Layout>(
    resolving: Option<&StackEntry<L>>,
    is: impl Fn(&AbilityRef<L, TriggeredAbility>, &TriggerInfo<L>) -> bool,
) -> bool {
    resolving.is_some_and(
        |entry| matches!(&entry.item, StackItem::Triggered { of, info } if is(of, info)),
    )
}

/// Where a state-triggered ability stands at a check ([`match_states`]).
enum Due<L: Layout> {
    /// It is waiting, on the stack or resolving, so it does not trigger again (CR 603.8).
    Pending,
    /// Its condition holds and it is neither waiting, on the stack nor resolving: this triggers.
    Holds(PendingTrigger<L>),
    /// Its condition does not hold.
    No,
}

/// Where the state-triggered ability `of`, whose trigger is `trigger`, stands now. A
/// `Some` in `answer` is whether the condition holds, already known; a `None` is replaced
/// by the answer if the condition is read.
fn due<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
    of: AbilityRef<L, TriggeredAbility>,
    trigger: &Trigger,
    answer: &mut Option<bool>,
) -> Due<L> {
    due_through(s, t, resolving, of, trigger, answer, None)
}

/// [`due`] with the condition read through `words`, those of the text that granted the ability, or
/// through its source's if there are none.
fn due_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    resolving: Option<&StackEntry<L>>,
    of: AbilityRef<L, TriggeredAbility>,
    trigger: &Trigger,
    answer: &mut Option<bool>,
    words: Option<Words>,
) -> Due<L> {
    let TriggerEvent::State(condition) = trigger.event else {
        unreachable!("a listener of state triggers is a state trigger");
    };
    // A permanent's ability is the same one after another player gains control of the permanent. In
    // a zone the players share, each player has an instance of a card's ability.
    let on_battlefield = (of.source).is_some_and(|source| s.permanent(source).is_some());
    let same = |other: &AbilityRef<L, TriggeredAbility>| {
        (other.source, other.card, other.face, other.ability)
            == (of.source, of.card, of.face, of.ability)
            && (on_battlefield || other.controller == of.controller)
    };
    if is_resolving(resolving, |of, _| same(of)) || waiting_or_on_stack(s, same) {
        return Due::Pending;
    }
    let info = TriggerInfo::new(None, of.controller.seat(), L::Count::default());
    // Each token in a stack is its own permanent with its own state-triggered ability (CR 603.8).
    // Queue one copy per member with `per_member` set so splitting the stack gives each token its
    // own copy (`State::share_triggers`) and each resolves for one token (`part_one_token`).
    let batch = if L::Batch::SUPPORTED && t.batches() && on_battlefield {
        let members = of.source.map_or(1, |source| s.multiplicity(source.slot));
        L::Batch::of(members, members > 1).unwrap_or_default()
    } else {
        Default::default()
    };
    let pending = PendingTrigger {
        of,
        info,
        words: None,
        batch,
    };
    let holds = *answer
        .get_or_insert_with(|| crate::interpret::holds_through(s, t, &pending, condition, words));
    if holds && !reads_an_unmade_choice(s, t, of.source, condition) {
        Due::Holds(pending)
    } else {
        Due::No
    }
}

/// Whether `condition` reads a value that `source` was to choose as it entered, and `source` never
/// chose one (see [CR 607.5a]): "then the choice is considered to be 'undefined.' If an ability
/// refers to an undefined choice, that part of the ability won't do anything." So the ability
/// doesn't trigger, even if its condition asks for none of something, as on a permanent that became
/// a copy of one with "When you control no permanents of the chosen color". A copy doesn't copy the
/// choice (see CR 707.6).
///
/// [CR 607.5a]: https://yawgatog.com/resources/magic-rules/#R6075a
fn reads_an_unmade_choice<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: Option<ObjectRef<L>>,
    condition: &Condition,
) -> bool {
    if !t.can(Capability::ReadsChosen) {
        return false;
    }
    let mut unmade = false;
    condition.walk(&mut |node| {
        if let Node::Filter(filter) = node
            && filter.reads_chosen()
        {
            let kind = match filter.chosen_kind() {
                // An opponent is remembered as the player it is, and `Players::Chosen` names no
                // kind.
                Some(ChosenKind::Opponent) | None => ChosenKind::Player,
                Some(kind) => kind,
            };
            unmade |= source
                .and_then(|source| s.chosen_by(source, kind))
                .is_none();
        }
    });
    unmade
}
