//! Play a scenario from its start to its end, for a caller that records or watches it.

use vellum_engine::card::Purpose;
use vellum_engine::chance::Chance;
use vellum_engine::event::{Event, Sink, Tag};
use vellum_engine::{CardTable, Decision, DecisionKind, GameTable, Layout, State, Step};

use super::answer::{self, answer, pick_in};
use super::{Runner, convoke_color, convoke_pair, upcoming};
use crate::setup::{Slots, with_shared_layout};
use crate::{Action, Failure, Position, Scenario};

/// Runs a scenario over the cards of `cards`, under the exact profile. The questions with one
/// answer that profile answers silently stop here (`Stops::Forced`), and the runner answers
/// them the same way, so that [`trace`] can record them.
pub fn run(cards: &'static CardTable, scenario: &Scenario) -> Result<(), Failure> {
    trace(cards, scenario).map(|_| ())
}

/// Runs a scenario like [`run`], and returns the position each action began from: what the
/// oracle exporters need to place an action at its turn, step and stack (§17.2).
pub fn trace(cards: &'static CardTable, scenario: &Scenario) -> Result<Vec<Position>, Failure> {
    trace_with(cards, scenario, Slots::Dealt)
}

/// Runs a scenario like [`trace`], with each deck's slots numbered as `slots` says: its
/// assertions must pass and its positions match under every numbering.
pub fn trace_with(
    cards: &'static CardTable,
    scenario: &Scenario,
    slots: Slots,
) -> Result<Vec<Position>, Failure> {
    with_shared_layout(cards, scenario, slots, scenario, trace_from, trace_from)
}

fn trace_from<L: Layout>(
    t: std::sync::Arc<GameTable>,
    s: State<L>,
    scenario: &Scenario,
) -> Result<Vec<Position>, Failure> {
    let mut runner = Runner::from_shared_position(t, s);
    runner.events = Sink::recording_with_automatic_looks();
    runner.record_setup_sources(scenario);
    runner.trace_stack = Some(runner.stack_items().map(|entry| entry.name).collect());
    walk(runner, scenario, &mut |_, _, _| {}, &mut |_, _, _| {})
}

/// Runs a scenario in Small, showing `visit` the table, the state and the open decision
/// at each action other than an assertion. Use [`visit_with_layout`] for scenarios that
/// need Large, including those that can start a subgame.
pub fn visit(
    cards: &'static CardTable,
    scenario: &Scenario,
    mut visit: impl FnMut(&GameTable, &State, &Decision),
) -> Result<(), Failure> {
    walk(
        Runner::new(cards, scenario, Slots::Dealt)?,
        scenario,
        &mut visit,
        &mut |_, _, _| {},
    )
    .map(|_| ())
}

/// Examines scenario decisions in either engine layout.
pub trait DecisionVisitor {
    fn decision<L: Layout>(&mut self, table: &GameTable, state: &State<L>, decision: &Decision<L>);
}

/// Runs a scenario like [`visit`], in the layout of the state that `visit` takes.
pub fn visit_in<L: Layout>(
    cards: &'static CardTable,
    scenario: &Scenario,
    mut visit: impl FnMut(&GameTable, &State<L>, &Decision<L>),
) -> Result<(), Failure> {
    walk(
        Runner::deal(cards, scenario, Slots::Dealt)?,
        scenario,
        &mut visit,
        &mut |_, _, _| {},
    )
    .map(|_| ())
}

/// Runs a scenario with the same layout selection and assertions as [`run`]. The visitor
/// sees the open decision at each action other than an assertion, in the game that asks it.
pub fn visit_with_layout(
    cards: &'static CardTable,
    scenario: &Scenario,
    visitor: &mut impl DecisionVisitor,
) -> Result<(), Failure> {
    with_shared_layout(
        cards,
        scenario,
        Slots::Dealt,
        (scenario, visitor),
        visit_from,
        visit_from,
    )
}

fn visit_from<L: Layout, V: DecisionVisitor>(
    table: std::sync::Arc<GameTable>,
    state: State<L>,
    (scenario, visitor): (&Scenario, &mut V),
) -> Result<(), Failure> {
    walk(
        Runner::from_shared_position(table, state),
        scenario,
        &mut |t, s, d| visitor.decision(t, s, d),
        &mut |_, _, _| {},
    )
    .map(|_| ())
}

/// Runs a scenario like [`run`], showing `watch` the state each action begins from and the
/// events since the action before, and once more what its last action left: for tests that
/// two definitions of a card play the same game.
pub fn watch(
    cards: &'static CardTable,
    scenario: &Scenario,
    watch: impl FnMut(&State, &[Event]),
) -> Result<(), Failure> {
    watch_with(cards, scenario, Slots::Dealt, watch)
}

/// Runs a scenario like [`watch`], with each deck's slots numbered as `slots` says: its events
/// must name the same cards in the same order under every numbering.
pub fn watch_with(
    cards: &'static CardTable,
    scenario: &Scenario,
    slots: Slots,
    mut watch: impl FnMut(&State, &[Event]),
) -> Result<(), Failure> {
    let mut watch = |state: &State, events: &[Event], _: &[Tag]| watch(state, events);
    walk(
        Runner::new(cards, scenario, slots)?,
        scenario,
        &mut |_, _, _| {},
        &mut watch,
    )
    .map(|_| ())
}

/// Runs a scenario like [`watch`], showing `watch` each event's tag too, in step with the
/// events, in the layout of the state that `watch` takes: for tests of what is built from what the
/// events came from.
pub fn watch_tagged<L: Layout>(
    cards: &'static CardTable,
    scenario: &Scenario,
    mut watch: impl FnMut(&State<L>, &[Event<L>], &[Tag<L>]),
) -> Result<(), Failure> {
    walk(
        Runner::deal(cards, scenario, Slots::Dealt)?,
        scenario,
        &mut |_, _, _| {},
        &mut watch,
    )
    .map(|_| ())
}

/// What is shown the state each action begins from: the events since the action before, and
/// each one's tag.
type Watch<'a, L> = &'a mut dyn FnMut(&State<L>, &[Event<L>], &[Tag<L>]);
type Visit<'a, L> = &'a mut dyn FnMut(&GameTable, &State<L>, &Decision<L>);

fn walk<L: Layout>(
    mut runner: Runner<L>,
    scenario: &Scenario,
    visit: Visit<'_, L>,
    watch: Watch<'_, L>,
) -> Result<Vec<Position>, Failure> {
    let fail = |action, message: String| Failure {
        scenario: scenario.name,
        action,
        message,
    };
    runner
        .events
        .set_chance(Some(Chance::tracking_discard_candidates()));
    runner.fix_chance(scenario);
    let mut positions = Vec::with_capacity(scenario.actions.len());
    for (i, &action) in scenario.actions.iter().enumerate() {
        runner.upcoming = upcoming(&scenario.actions[i..]);
        let step = runner.position().map_err(|m| fail(Some(i), m))?;
        if let Step::Decide(d) = &step
            && !matches!(action, Action::Assert { .. })
        {
            visit(&runner.t, &runner.s, d);
        }
        watch(&runner.s, runner.events.events(), runner.events.tags());
        let mut position = runner.describe_position(&step);
        if let Step::Decide(d) = &step
            && matches!(d.prompt.purpose, Purpose::Convoke | Purpose::Target)
            && let Action::Answer { pick, .. } = action
            && let Some(choice) = pick_in(&runner.t, &runner.s, d, pick)
        {
            position.target_ref = runner.target_ref(d, choice);
            position.convoke_color = convoke_color(d, choice);
            position.convoke_pair = convoke_pair(d, choice);
        }
        if let Step::Decide(d) = &step {
            position.cast_from = answer::cast_from(&runner.t, &runner.s, d, &action);
            if matches!(action, Action::Activate { .. }) || d.kind == DecisionKind::TriggerOrder {
                position.source_ref = answer(&runner.t, &runner.s, d, &action)
                    .and_then(|choice| runner.source_ref(d, choice));
            }
            position.cast_owner = answer::cast_owner(&runner.t, &runner.s, d, &action);
        }
        positions.push(position);
        runner.act(action).map_err(|m| fail(Some(i), m))?;
    }
    watch(&runner.s, runner.events.events(), runner.events.tags());
    Ok(positions)
}
