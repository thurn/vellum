//! The strict runner: plays a scenario through the public engine API (architecture §17.1).

use vellum_engine::card::{AbilityKind, ManaColor, Purpose};
use vellum_engine::chance::Chance;
use vellum_engine::event::{Cause, Event, Reason, Sink, StackIx, Tag};
use vellum_engine::stacks::TriggerBatch as _;
use vellum_engine::state::{ObjectRef, Pending};
use vellum_engine::{
    Bitboard, Breakpoint, CardTable, Choice, Decision, DecisionKind, GameTable, Layout, Opt,
    Profile, Replay, Scratch, Seat, State, Step, Stops, Zone, ZoneKey, apply, concede, next,
};

pub(crate) mod answer;
mod assertion;
mod checkpoints;
mod deterministic;
mod layouts;
mod live;
mod snapshot;
mod trace_position;

use crate::setup::{Slots, setup_shared, with_shared_layout};
use crate::{Action, AutomaticTake, Failure, Forced, Pick, Position, Scenario};
pub use answer::{answer, describe};
use answer::{option_index, pick_in, taking};
pub(crate) use checkpoints::with_snapshot;
pub use deterministic::outcome_if_deterministic;
pub use layouts::{
    Batching, LayoutComparison, plays_alike_in_both_layouts, plays_alike_with_batches,
};
pub use live::Live;
pub use snapshot::{mana_activation, outcome, outcome_with};

/// The exact profile, except that a question with one answer stops too: the runner answers it
/// as the engine would have silently, and the trace records the answer.
pub const TRACED: Profile = Profile {
    stops: Stops::Forced,
    ..Profile::EXACT
};

thread_local! {
    /// Whether the runner has the engine check itself at each position, which
    /// [`without_engine_checks`] turns off.
    static CHECKS_ENGINE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Runs `body`, in which this thread's scenarios are played without the engine's checks of
/// itself: its slow reference implementations ([`vellum_engine::check_references`]), and the
/// invariants that debug builds of `next` and `apply` check. They change nothing a scenario
/// does, and they cost several times what the play does. This is for work that plays scenarios
/// to learn what they show, as listing the oracle checks does, where another check already
/// plays the same scenarios with the engine's checks on.
pub fn without_engine_checks<R>(body: impl FnOnce() -> R) -> R {
    /// Restores the setting even when `body` panics, as a mutant's play may.
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            CHECKS_ENGINE.set(self.0);
        }
    }
    let _restore = Restore(CHECKS_ENGINE.replace(false));
    body()
}

mod checks;

pub use checks::{CheckedPositions, check_references, checking_positions_once};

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

fn convoke_color<L: Layout>(d: &Decision<L>, choice: Choice) -> Option<ManaColor> {
    match d.candidates.option(choice) {
        Some(Opt::Mana { color, .. }) if d.prompt.purpose == Purpose::Convoke => Some(color),
        _ => None,
    }
}

fn convoke_pair<L: Layout>(d: &Decision<L>, choice: Choice) -> Option<u8> {
    match d.candidates.option(choice) {
        Some(Opt::ConvokeHybrid { pair, .. }) => Some(pair),
        _ => None,
    }
}

/// The first of `actions` that is not an assertion: the one whose kind decides where the
/// game stops before it.
fn upcoming(actions: &[Action]) -> Option<Action> {
    actions
        .iter()
        .copied()
        .find(|a| !matches!(a, Action::Assert { .. }))
}

/// Whether a game has held one record that stands for several identical objects, as only a
/// `Large` game does ([`plays_alike_with_batches`]).
#[derive(Clone, Copy, Default)]
struct Held {
    /// A token stack.
    stack: bool,
    /// A stack entry that stands for several identical triggers or spell copies.
    batch: bool,
}

struct Runner<L: Layout = vellum_engine::Small> {
    t: std::sync::Arc<GameTable>,
    s: State<L>,
    events: Sink<L>,
    /// The large game that follows this runner in the layout comparison test.
    comparison: Option<Box<LayoutComparison>>,
    /// The next action that is not an assertion, if any, which decides where the game stops
    /// before it.
    upcoming: Option<Action>,
    /// The player who keeps priority after a standalone mana activation or its mana choice.
    mana_priority: Option<Seat>,
    /// What the game has held so far that stands for several objects.
    held: Held,
    /// What `next` returned for the current state, or `None` after an `apply`.
    position: Option<Step<L>>,
    /// Whether the open decision is an entry copy choice, for [`trace`].
    enter_as_copy: bool,
    /// The forced answers since the last position, each with the event count at its question.
    forced: Vec<(usize, Forced)>,
    /// The stack before the recorded events, by source name, when exporting a trace.
    trace_stack: Option<Vec<&'static str>>,
    /// The original objects for the setup entries an oracle can alias.
    setup_sources: Vec<(ObjectRef<L>, crate::SetupSource)>,
    /// The permanents on the battlefield at the last position, by name: a tapped one that
    /// has since left, as a Treasure sacrificed for mana, is named as it was.
    permanents: Vec<(ObjectRef<L>, &'static str)>,
    /// Each permanent that made mana in the game so far, for the snapshot: one that has since
    /// left the battlefield may have paid where an oracle tapped another source, which is
    /// still tapped.
    made_mana: Vec<ObjectRef<L>>,
    /// Whether a copy was tapped in the game so far, for the snapshot: an oracle replays a
    /// payment's taps by name, and a copy has the name of what it copies, so it may tap the
    /// copy where Vellum tapped the original, or the other way round.
    copy_tapped: bool,
    /// How many of the recorded events [`Runner::made_mana`] has read.
    events_read: usize,
    /// How many of the outcomes chance recorded the trace has read for their die rolls: a
    /// paused resolution's events are dropped until it finishes, but its roll is recorded once,
    /// as it is first made.
    outcomes_read: usize,
}

/// A copy at the same position, with fresh working memory: a [`Scratch`] is never copied
/// with the state it works on.
impl<L: Layout> Clone for Runner<L> {
    fn clone(&self) -> Self {
        // Keep the fixed die rolls and throws the scenario has not used yet.
        let mut events = Sink::recording();
        events.set_chance(self.events.chance.as_deref().cloned());
        Runner {
            t: std::sync::Arc::clone(&self.t),
            s: self.s.clone(),
            events,
            comparison: None,
            upcoming: self.upcoming,
            mana_priority: self.mana_priority,
            held: self.held,
            position: self.position.clone(),
            enter_as_copy: self.enter_as_copy,
            forced: self.forced.clone(),
            trace_stack: self.trace_stack.clone(),
            setup_sources: self.setup_sources.clone(),
            permanents: self.permanents.clone(),
            made_mana: self.made_mana.clone(),
            copy_tapped: self.copy_tapped,
            events_read: 0,
            outcomes_read: self.outcomes_read,
        }
    }
}

thread_local! {
    /// Per-thread reusable [`Scratch`] instances (small checked, small unchecked, large checked,
    /// large unchecked) so creating or cloning a [`Runner`] does not allocate a fresh `Box<State>`.
    static SCRATCHES: std::cell::RefCell<[Option<Box<dyn std::any::Any>>; 4]> =
        const { std::cell::RefCell::new([None, None, None, None]) };
}

struct RestoreEvents<'a, L: Layout> {
    events: &'a mut Sink<L>,
    scratch: &'a mut Scratch<L>,
}

impl<L: Layout> Drop for RestoreEvents<'_, L> {
    fn drop(&mut self) {
        std::mem::swap(&mut self.scratch.events, self.events);
    }
}

pub(super) fn with_scratch<L: Layout + 'static, R>(
    events: &mut Sink<L>,
    f: impl FnOnce(&mut Scratch<L>) -> R,
) -> R {
    let checked = CHECKS_ENGINE.get();
    let idx =
        usize::from(std::any::TypeId::of::<L>() != std::any::TypeId::of::<vellum_engine::Small>())
            * 2
            + usize::from(!checked);
    SCRATCHES.with(|cell| {
        let mut slots = cell.borrow_mut();
        let entry = slots[idx].get_or_insert_with(|| {
            let scratch = if checked {
                Scratch::<L>::new()
            } else {
                Scratch::<L>::unchecked()
            };
            Box::new(scratch)
        });
        let scratch = entry
            .downcast_mut::<Scratch<L>>()
            .expect("slot matches layout");
        std::mem::swap(&mut scratch.events, events);
        let guard = RestoreEvents { events, scratch };
        f(guard.scratch)
    })
}

struct LibraryLook<L: Layout> {
    entry: StackIx,
    source: &'static str,
    player: Seat,
    remaining: Bitboard<L::Slot>,
    cards: Vec<&'static str>,
}

impl Runner {
    fn new(
        cards: &'static CardTable,
        scenario: &Scenario,
        slots: Slots,
    ) -> Result<Runner, Failure> {
        Self::deal(cards, scenario, slots)
    }
}

impl<L: Layout> Runner<L> {
    /// Fix the throws and die rolls before the first action. Even without fixed
    /// results, the trace records the rolls so an oracle can use the same values.
    fn fix_chance(&mut self, scenario: &Scenario) {
        let chance = self.events.take_chance().unwrap_or_default();
        let chance = chance
            .with_rolls(scenario.setup.rolls)
            .with_throws(scenario.setup.throws);
        if let Some(comparison) = &mut self.comparison {
            comparison.set_chance(chance.clone());
        }
        self.events.set_chance(Some(chance));
    }

    /// The setup of `scenario` in layout `L`.
    fn deal(cards: &'static CardTable, scenario: &Scenario, slots: Slots) -> Result<Self, Failure> {
        let (t, s) = setup_shared(cards, scenario, slots)?;
        Ok(Self::from_shared_position(t, s))
    }

    fn from_position(t: GameTable, s: State<L>) -> Self {
        Self::from_shared_position(std::sync::Arc::new(t), s)
    }

    fn from_shared_position(t: std::sync::Arc<GameTable>, s: State<L>) -> Self {
        Self {
            t,
            s,
            comparison: None,
            events: Sink::recording(),
            upcoming: None,
            mana_priority: None,
            held: Held::default(),
            position: None,
            enter_as_copy: false,
            forced: Vec::new(),
            trace_stack: None,
            setup_sources: Vec::new(),
            permanents: Vec::new(),
            made_mana: Vec::new(),
            copy_tapped: false,
            events_read: 0,
            outcomes_read: 0,
        }
    }

    /// The current position: the open decision or the end of the game. When the next action
    /// that answers decisions is an advance, its target is a breakpoint, so the game stops
    /// there even where the engine would pass silently; when it is a resolution, the current
    /// step is, so the game stops as soon as the active player has priority again. Every new
    /// position must keep the state's invariants (§17.4), which debug builds of `next` and
    /// `apply` check, so a setup or a rules path that breaks one panics here, and agree with
    /// the reference implementations, which fails here except under
    /// [`without_engine_checks`].
    fn position(&mut self) -> Result<Step<L>, String> {
        if let Some(step) = &self.position
            && !self.hides_mana(step)
        {
            return Ok(step.clone());
        }
        let breakpoint = match self.upcoming {
            Some(Action::AdvanceTo { turn, step }) => Some(Breakpoint { turn, step }),
            // The active player's next priority in this step, after the resolution.
            Some(Action::Resolve | Action::Concede { .. }) => {
                let now = self.s.turn();
                Some(Breakpoint {
                    turn: now.number(),
                    step: now.step(),
                })
            }
            _ => None,
        };
        let taps_mana = self.activates_mana();
        let mana_priority = self.mana_priority.take();
        self.set_profile(Profile {
            breakpoint,
            taps_mana: vellum_engine::PlayerSet::of(taps_mana),
            // `only_idle` passes a priority whose only non-pass options are standalone mana
            // abilities, so a scenario activating one with nothing else to do holds priority.
            // Also stop after a standalone activation or its mana choice, before stepping
            // past the mana an assertion or the next action can use.
            full_control: vellum_engine::PlayerSet::of(taps_mana.or(mana_priority)),
            ..TRACED
        });
        loop {
            let step = with_scratch(&mut self.events, |x| {
                next(&mut self.s, &self.t, x, &mut Replay)
            });
            self.held.stack |= self.s.has_stacks();
            self.held.batch |= self.s.stack().iter().any(|entry| entry.batch.count() > 1);
            if let Some(comparison) = &mut self.comparison {
                comparison.check_next(&self.s, &step)?;
            }
            // A land being played asks what to copy before it enters, as a question of its own.
            self.enter_as_copy = self.events.asking.take_enter_as_copy()
                || matches!(
                    self.s.pending(),
                    vellum_engine::state::Pending::EnterCopying { .. }
                );
            if CHECKS_ENGINE.get() {
                check_references(&self.s, &self.t)?;
            }
            match step {
                // A question with one answer, which the exact profile answers silently.
                Step::Decide(d) if d.len() == 1 && d.kind != DecisionKind::Priority => {
                    // The only answer, where the scenario vocabulary can name it.
                    if let Some(pick) = self.pick_for(&d, Choice(0)) {
                        self.record_forced(&d, pick);
                    }
                    self.answer(Choice(0));
                }
                _ => {
                    self.position = Some(step.clone());
                    return Ok(step);
                }
            }
        }
    }

    /// Follow the causes through stack changes so a move can only complete a look by the
    /// same resolving spell or ability.
    fn automatic_takes(&mut self) -> Vec<AutomaticTake> {
        let mut result = Vec::new();
        let Some(stack) = &mut self.trace_stack else {
            return result;
        };
        let mut look: Option<LibraryLook<L>> = None;
        let events = &self.events;
        for (i, (event, tag)) in events.events().iter().zip(events.tags()).enumerate() {
            match event {
                Event::StackArrival { entry } => {
                    stack.push(self.t.def(entry.card()).face_name(entry.face()));
                }
                Event::StackDeparture { entry } => {
                    if entry.index() < stack.len() {
                        stack.remove(entry.index());
                    }
                    look = None;
                }
                Event::GameRestarted => {
                    stack.clear();
                    look = None;
                }
                Event::LookedAt(seen) if seen.automatic => {
                    let Cause::Effect { entry } = tag.cause else {
                        look = None;
                        continue;
                    };
                    if seen.first {
                        look = stack.get(entry.index()).map(|&source| LibraryLook {
                            entry,
                            source,
                            player: seen.viewer,
                            remaining: Bitboard::EMPTY,
                            cards: Vec::new(),
                        });
                    }
                    if let Some(look) = &mut look
                        && look.entry == entry
                        && look.player == seen.viewer
                    {
                        look.remaining.insert(seen.slot);
                        look.cards.push(self.t.def(seen.card).face_name(seen.face));
                    }
                }
                Event::ZoneChange {
                    object,
                    from: Zone::Library,
                    to,
                    reason,
                    ..
                } if let Some(pending) = &mut look
                    && pending.remaining.contains(object.slot) =>
                {
                    if !matches!(tag.cause, Cause::Effect { entry } if entry == pending.entry)
                        || *to != Zone::Hand
                        || *reason != Reason::Effect
                    {
                        look = None;
                        continue;
                    }
                    pending.remaining.remove(object.slot);
                    if pending.remaining.is_empty() {
                        result.push(AutomaticTake {
                            source: pending.source,
                            player: pending.player,
                            cards: std::mem::take(&mut pending.cards),
                            after_forced: self.forced.partition_point(|(at, _)| *at <= i),
                        });
                        look = None;
                    }
                }
                _ => {}
            }
        }
        result
    }

    fn set_profile(&mut self, profile: Profile) {
        self.s.set_profile(profile);
        if let Some(comparison) = &mut self.comparison {
            comparison.set_profile(profile);
        }
    }

    fn decision(&mut self) -> Result<Decision<L>, String> {
        match self.position()? {
            Step::Decide(d) => Ok(d),
            Step::Over(o) => Err(format!("the game is over ({o:?})")),
        }
    }

    fn answer(&mut self, c: Choice) {
        if matches!(
            self.s.pending(),
            Pending::ManaColor { .. } | Pending::ManaType(_)
        ) || matches!(
            self.s.pending(),
            Pending::ManaAction(action) if matches!(
                action.start,
                vellum_engine::state::ManaActionStart::Priority(..)
                    | vellum_engine::state::ManaActionStart::ChangingColor(..)
                    | vellum_engine::state::ManaActionStart::Outlet(..)
                    | vellum_engine::state::ManaActionStart::Price(..)
                    | vellum_engine::state::ManaActionStart::ColorForLife(..)
            )
        ) {
            self.mana_priority = Some(self.s.turn().priority());
        }
        with_scratch(&mut self.events, |x| {
            apply(&mut self.s, &self.t, x, &mut Replay, c);
        });
        self.note_mana_sources();
        if let Some(comparison) = &mut self.comparison {
            comparison.apply(c);
        }
        self.position = None;
    }

    fn act(&mut self, action: Action) -> Result<(), String> {
        match action {
            action @ (Action::PlayLand { player, .. }
            | Action::Cast { player, .. }
            | Action::Activate { player, .. }
            | Action::TurnFaceUp { player, .. }
            | Action::Unlock { player, .. }
            | Action::PlotTop { player, .. }
            | Action::CancelDelayed { player, .. }
            | Action::EndEffect { player, .. }
            | Action::PayLifeForMana { player, .. }
            | Action::Companion { player }) => {
                let what = taking(&action);
                self.priority_option(player, &what, &action)?;
            }
            Action::Resolve => {
                // Waiting triggers go on the stack first.
                self.decision()?;
                let game_depth = self.s.subgame_depth();
                let depth = self.s.stack().len();
                let Some(top) = self.s.stack().last().cloned() else {
                    return Err("nothing on the stack to resolve".to_string());
                };
                loop {
                    // A resolution that ends the game is done.
                    let Step::Decide(d) = self.position()? else {
                        return Ok(());
                    };
                    let stack = self.s.stack();
                    if self.s.subgame_depth() != game_depth
                        || stack.len() < depth
                        || stack[depth - 1] != top
                    {
                        return Ok(());
                    }
                    if d.kind != DecisionKind::Priority {
                        return Ok(());
                    }
                    let pass = option_index(&d, |o| o == Opt::Pass).expect("passing is offered");
                    self.answer(pass);
                }
            }
            Action::Concede { player } => {
                if self.s.outcome().is_some() {
                    return Err("the active game has already ended".to_owned());
                }
                if let Some(comparison) = &mut self.comparison {
                    comparison.concede(player);
                }
                with_scratch(&mut self.events, |x| {
                    concede(&mut self.s, &self.t, x, player);
                });
                self.position = None;
            }
            Action::Answer { player, kind, pick } => {
                let d = self.expect(player, kind)?;
                let c = self
                    .pick(&d, pick)
                    .ok_or_else(|| format!("{pick:?} is not offered: {}", self.describe(&d)))?;
                self.answer(c);
            }
            Action::AdvanceTo { turn, step } => loop {
                let d = self.decision()?;
                let now = self.s.turn();
                let here = self.s.compare_named_step(turn, step);
                if here.is_gt()
                    && !(now.number() == turn
                        && self.s.has_turn_plan()
                        && self
                            .s
                            .later_steps(self.t.format())
                            .any(|(later, _)| later == step))
                {
                    return Err(format!(
                        "the game passed turn {turn} {step:?} without stopping there; now {}",
                        self.describe(&d)
                    ));
                }
                if d.kind != DecisionKind::Priority {
                    return Err(format!("unscripted decision: {}", self.describe(&d)));
                }
                if here.is_eq() && d.player == now.active() {
                    // Stopped: keep the decision, and stop no more.
                    self.set_profile(TRACED);
                    return Ok(());
                }
                let pass = option_index(&d, |o| o == Opt::Pass).expect("passing is offered");
                self.answer(pass);
            },
            Action::Assert { assertion } => {
                let position = self.position()?;
                self.check(&position, assertion)?;
            }
        }
        Ok(())
    }

    /// Answers `player`'s priority decision as `action` asks, or fails saying that `what` is not
    /// offered.
    fn priority_option(&mut self, player: Seat, what: &str, action: &Action) -> Result<(), String> {
        let d = self.expect(player, DecisionKind::Priority)?;
        let c = answer(&self.t, &self.s, &d, action)
            .ok_or_else(|| format!("{what} is not offered: {}", self.describe(&d)))?;
        let activates_mana = match d.candidates.option(c) {
            Some(Opt::Mana { .. } | Opt::PayLifeForMana { .. }) => true,
            Some(Opt::Activate { slot, ability }) => self
                .s
                .abilities(&self.t, slot)
                .any(|(id, a)| id == ability && a.kind() == AbilityKind::Mana),
            _ => false,
        };
        self.answer(c);
        if activates_mana {
            self.mana_priority = Some(d.player);
        }
        Ok(())
    }

    /// The open decision, which `player` must answer and of `kind`: a scenario's actions are
    /// those of the player who answers, who controls the player it belongs to while one
    /// player controls another (CR 724.5), as in `XMage`'s tests.
    fn expect(&mut self, player: Seat, kind: DecisionKind) -> Result<Decision<L>, String> {
        let d = self.decision()?;
        if d.decider == player && d.kind == kind {
            Ok(d)
        } else {
            Err(format!(
                "unscripted decision: {}, where the scenario has player {player} answer {kind:?}",
                self.describe(&d)
            ))
        }
    }

    fn name(&self, slot: L::Slot) -> &'static str {
        self.s.name(&self.t, slot)
    }

    /// The candidate `c` of `d` as a pick, where the scenario vocabulary can name it. The pick
    /// may name an earlier candidate too, of the same name.
    fn pick_for(&self, d: &Decision<L>, c: Choice) -> Option<Pick> {
        crate::script::pick(&self.t, &self.s, d, c)
    }

    /// The candidate of `d` that `pick` names.
    fn pick(&self, d: &Decision<L>, pick: Pick) -> Option<Choice> {
        pick_in(&self.t, &self.s, d, pick)
    }

    /// The permanents named `card` that `player` controls, in the order they entered.
    fn permanents<'b>(&'b self, player: Seat, card: &'b str) -> impl Iterator<Item = L::Slot> + 'b {
        self.s
            .battlefield()
            .iter()
            .copied()
            .filter(move |&slot| self.s.controller(slot) == player && self.name(slot) == card)
    }

    /// The first permanent named `card` that `player` controls.
    fn permanent(&self, player: Seat, card: &str) -> Result<L::Slot, String> {
        self.permanents(player, card)
            .next()
            .ok_or_else(|| format!("player {player} controls no {card}"))
    }

    /// The first object named `card` in `zone`: a permanent `player` controls, a spell they
    /// control, or a card they own elsewhere.
    fn object_in(&self, player: Seat, zone: Zone, card: &str) -> Result<L::Slot, String> {
        let s = &self.s;
        let found = match zone {
            Zone::Battlefield => return self.permanent(player, card),
            Zone::Stack => (s.stack().iter())
                .filter_map(|entry| entry.spell().map(|spell| spell.slot))
                .find(|&slot| s.controller(slot) == player && self.name(slot) == card),
            // Zones that every player shares, in which each card keeps its owner.
            Zone::Command => (s.command_zone())
                .filter(|slot| s.object(slot).owner() == Some(player) && self.name(slot) == card)
                .min(|slot| slot),
            Zone::Ante => (s.ante_zone())
                .filter(|slot| s.object(slot).owner() == Some(player) && self.name(slot) == card)
                .min(|slot| slot),
            _ => s
                .zone(ZoneKey::Of(player, zone))
                .filter(|slot| self.name(slot) == card)
                .min(|slot| slot),
        };
        found.ok_or_else(|| format!("player {player} has no {card} in {zone:?}"))
    }

    fn describe(&self, d: &Decision<L>) -> String {
        describe(&self.t, &self.s, d)
    }
}
