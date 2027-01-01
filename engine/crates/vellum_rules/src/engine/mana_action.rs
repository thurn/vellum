//! Replays an explicit action when its mana production asks for a replacement order, or a discard
//! that it pays or that the cleanup step makes asks which of two madness abilities applies, or
//! damage that its mana ability deals asks which cards are exiled for its prevention, or a permanent
//! that it puts into a graveyard asks whether it goes on top of a library instead, or a die that it
//! rolls asks which roll is ignored or whether to change its result, or a permanent that is turned face
//! up as it attacks, is tapped or is dealt combat damage asks for its form.
//!
//! Implements: none. Uses the same answer recording as paused spells and turn actions.

use crate::continuous::{ability_cost_part, layers};
use crate::decision::{Answers, Choice, Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::keywords::madness;
use crate::layout::{Layout, Queue};
use crate::objects::face_down;
use crate::replacement::event::Tagged;
use crate::replacement::run_asks;
use crate::scratch::Scratch;
use crate::state::{ColorForLife, ManaAction, ManaActionStart, Pending, State};
use crate::table::GameTable;

use super::{perform_priority, perform_unpaused, questions, resolve};

/// Performs a choice of or during an action whose mana may ask a question as it is made, or none
/// where the choice is no such action's. Out of line: only a game with a card that makes it ask
/// comes here.
#[cold]
#[inline(never)]
pub(super) fn perform_if_asked<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    d: &Decision<L>,
    c: Choice,
) -> Option<Result<(), Full>> {
    if let Pending::ManaAction(action) = s.pending() {
        let mut action = action.clone();
        let recorded =
            crate::resolution::record_choice(d, c, false, |word| action.record.push(word));
        return Some(recorded.and_then(|()| perform(s, t, x, a, action)));
    }
    if !s.has_mana_changes()
        && !crate::mana::asks_as_it_runs(s, t, d.candidates.option(c))
        && !payment_may_ask(s, t, d.player)
    {
        return None;
    }
    start(s, t, d, c).map(|start| perform(s, t, x, a, start))
}

/// The explicit actions that can encounter a mana replacement question, or any action that may
/// discard a card of a player or deal damage to one for whom that asks a question
/// ([`payment_may_ask`]).
pub(super) fn start<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    d: &Decision<L>,
    choice: Choice,
) -> Option<ManaAction<L>> {
    let pending = s.pending();
    let option = d.candidates.option(choice);
    let asks = payment_may_ask(s, t, d.player);
    let start = if d.kind == DecisionKind::Priority {
        let option = option?;
        let pays = asks
            && matches!(
                option,
                Opt::Cast { .. } | Opt::Activate { .. } | Opt::PayLifeForMana { .. }
            );
        if !pays
            && !matches!(option, Opt::Mana { .. })
            && !matches!(option, Opt::Activate { slot, ability }
                if crate::mana::is_instant(s, t, slot, ability))
        {
            return None;
        }
        ManaActionStart::Priority(d.player, option)
    } else if let Pending::ManaType(choosing) = pending
        && crate::mana::others_may_tap(t)
    {
        // The controller of a land that another player tapped may add mana of a type they choose
        // once this player has chosen.
        ManaActionStart::Type(*choosing)
    } else if asks
        || (matches!(
            d.kind,
            DecisionKind::ManaPayment | DecisionKind::PaymentPlan
        ) && matches!(option, Some(Opt::Mana { .. } | Opt::Activate { .. })))
        || matches!(
            pending,
            Pending::ManaPrice { .. } | Pending::ColorForLife(ColorForLife::Price { .. })
        )
        || matches!(pending, Pending::ManaColor { .. } | Pending::Outlet { .. })
        || matches!(pending, Pending::Casting(c) if matches!(c.step, crate::state::CastStep::Outlet { .. }))
    {
        let start = ManaActionStart::of(pending)?;
        // Of what may ask here, only a creature turned face up can in a declaration or a division.
        if start.is_combat() && !face_down::use_may_ask(s, t) {
            return None;
        }
        start
    } else {
        return None;
    };
    let Choice::Index(choice) = choice else {
        return None;
    };
    Some(ManaAction {
        start,
        choice,
        record: Default::default(),
        random: Default::default(),
        random_slots: Default::default(),
    })
}

/// Whether what `player` does to pay a cost may ask them something: a discard, which of two madness
/// abilities applies ([`madness::discard_may_ask`]), or damage that a mana ability deals to them
/// or life it has them gain, what its replacement asks ([`run_asks::replaced_payment_may_ask`]). Or that damage
/// may have another player asked whether to prevent it ([`run_asks::prevention_may_ask`]). Or a
/// permanent sacrificed for the cost, or put into a graveyard for the legend rule, may go on top of
/// a library instead ([`run_asks::death_may_ask`]). Or a die rolled for the cost may be ignored or
/// changed ([`run_asks::roll_may_ask`]). Or which permanents are sacrificed for what another
/// permanent adds to an ability's cost (`casting::added_part`). Or a permanent turned face up as it is
/// tapped or dealt damage may ask its form ([`face_down::use_may_ask`]).
#[inline]
pub(super) fn payment_may_ask<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    ability_cost_part::possible(t)
        || madness::discard_may_ask(s, t, player)
        || run_asks::replaced_payment_may_ask(s, t, player)
        || run_asks::prevention_may_ask(s, t)
        || run_asks::death_may_ask(s, t)
        || run_asks::roll_may_ask(s, t)
        || face_down::use_may_ask(s, t)
}

pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    mut action: ManaAction<L>,
) -> Result<(), Full> {
    loop {
        let mut projected = s.clone();
        x.counts.copied();
        let mark = x.events.len();
        match run(&mut projected, t, x, &action) {
            Ok(None) => {
                *s = projected;
                return Ok(());
            }
            Ok(Some(question)) => {
                x.events.truncate(mark);
                // A die rolled before the question stays as it fell.
                (action.record, action.random) = x.events.asking.take_record();
                action.random_slots = x.events.asking.random_slots();
                if !a.inline() {
                    s.ask(Pending::ManaAction(action));
                    return Ok(());
                }
                let mut paused = Game::new(&mut projected, t, &mut x.events);
                let Some(answer) = resolve::answer_inline(s, &mut paused, a, &question)? else {
                    return Ok(());
                };
                crate::resolution::record_choice(&question, answer, false, |word| {
                    action.record.push(word)
                })?;
            }
            Err(full) => {
                x.events.truncate(mark);
                return Err(full);
            }
        }
    }
}

fn run<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    action: &ManaAction<L>,
) -> Result<Option<Decision<L>>, Full> {
    let pending = action.start.pending();
    if matches!(pending, Pending::None) {
        s.settle_question();
    } else {
        s.ask(pending);
    }
    (x.events.asking).begin_replaying(action.record.as_slice(), &action.random, true)?;
    let scopes = x.events.save_scopes();
    let mut external = crate::decision::Replay;
    let done = if let ManaActionStart::Priority(player, option) = action.start {
        perform_priority(s, t, x, &mut external, player, option)
    } else {
        questions::decision(s, t, &mut x.events).and_then(|d| {
            perform_unpaused(
                s,
                t,
                x,
                &mut external,
                &d,
                crate::decision::Choice(action.choice),
            )
        })
    };
    let stopped = x.events.asking.end();
    let _ = x.events.asking.take_hidden();
    let _ = x.events.asking.take_enter_as_copy();
    if done.is_err() {
        x.events.restore_scopes(scopes);
        x.events.chosen.clear();
        x.events.chosen_secretly.clear();
        x.events.copies.clear();
        x.events.copied_counters.clear();
        x.events.exiled_by.clear();
        x.events.returned_later.clear();
        x.events.exiled_instead_by.clear();
        x.events.entered_once.clear();
    }
    match stopped {
        Some(question) => Ok(Some(question)),
        None => done.map(|()| None),
    }
}

pub(super) fn replay<'a, L: Layout>(
    s: &State<L>,
    t: &GameTable,
    x: &'a mut Scratch<L>,
    action: &ManaAction<L>,
    seen: Option<&mut Vec<Tagged<L>>>,
) -> Result<&'a State<L>, Full> {
    let mut state = s.clone();
    let mark = x.events.len();
    // The question may be asked before the engine's loop refreshes the layers, and a viewer reads
    // characteristics and rules from this position.
    let ran =
        run(&mut state, t, x, action).and_then(|_| layers::refresh(&mut state, t, &mut x.events));
    match seen {
        Some(seen) => seen.extend(x.events.take_from(mark)),
        None => x.events.truncate(mark),
    }
    ran?;
    Ok(x.copy_to_spare(&state).0)
}

/// A replacement choice is rebuilt from the action and its answers, as it was first asked.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    action: &ManaAction<L>,
) -> Result<Decision<L>, Full> {
    let mut projected = s.clone();
    let mut scratch = Scratch::new();
    run(&mut projected, t, &mut scratch, action)
        .map(|question| question.expect("the action still waits for its replacement choice"))
}
