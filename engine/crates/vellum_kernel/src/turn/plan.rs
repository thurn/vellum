//! The remaining steps of a turn whose structure can change.
//!
//! Implements: CR 500.8, CR 500.9, CR 500.10, CR 500.11, CR 505.1a

use std::hash::{Hash, Hasher};

use vellum_card::{TurnPhase, TurnStep};

use crate::event::Event;
use crate::fixed::Full;
use crate::format::Format;
use crate::layout::{Layout, Queue, Small};
use crate::state::State;
use crate::table::GameTable;

/// A step's place in its turn. A planned turn counts steps as played. An ordinary
/// turn uses the format's fixed positions, with each repeated cleanup numbered after them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepPosition {
    pub turn: u16,
    pub ordinal: u32,
}

/// The beginning of the combat a simulation is following.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CombatPosition(StepPosition);

/// A scheduled step, stable when steps ahead of it are inserted or removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepTarget {
    Standard(StepPosition),
    Scheduled { turn: u16, id: u32 },
}

/// Where an insertion goes relative to its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Placement {
    Before,
    After,
}

/// An edit to a turn's remaining steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TurnChange {
    InsertStep(TurnStep),
    InsertPhase(TurnPhase),
    RemoveStep(TurnStep),
    RemovePhase(TurnPhase),
    CutToCleanup,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlannedStep {
    // Storing the ID as bytes keeps each of the 24 entries in Small at six
    // bytes, without reducing the range of IDs available in a turn.
    id: [u8; 4],
    step: Option<TurnStep>,
    starts_phase: bool,
}

impl PlannedStep {
    fn id(self) -> u32 {
        u32::from_ne_bytes(self.id)
    }

    fn name(self) -> TurnStep {
        self.step.expect("an entry in the turn plan has a step")
    }
}

impl Hash for PlannedStep {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Preserve the hash of an existing plan across the layout change.
        self.id().hash(state);
        self.step.hash(state);
        self.starts_phase.hash(state);
    }
}

/// The queue fits a normal turn plus two extra combats in Small.
const CAPACITY: usize = 24;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct TurnPlan<L: Layout> {
    remaining: L::Queue<PlannedStep, CAPACITY>,
    ordinal: u32,
    phase: u32,
    next_id: u32,
    played: u16,
}

impl Copy for TurnPlan<Small> {}

impl<L: Layout> TurnPlan<L> {
    pub(crate) fn is_unused(&self) -> bool {
        self.next_id == 0 && self.ordinal == 0
    }

    /// Whether layout `M` has room for the steps left in the turn.
    pub(crate) fn fits<M: Layout>(&self) -> Result<(), crate::Misfit> {
        crate::fit::room(
            "the steps left in the turn",
            self.remaining.len(),
            M::Queue::<PlannedStep, CAPACITY>::CAPACITY,
        )
    }

    pub(crate) fn relayout<M: Layout>(&self) -> TurnPlan<M> {
        TurnPlan {
            remaining: crate::relayout::queue(self.remaining.as_slice(), |&step| step),
            ordinal: self.ordinal,
            phase: self.phase,
            next_id: self.next_id,
            played: self.played,
        }
    }

    fn insert(&mut self, index: usize, steps: &[TurnStep], starts_phase: bool) -> Result<(), Full> {
        if steps.len() > L::Queue::<PlannedStep, CAPACITY>::CAPACITY - self.remaining.len() {
            return Err(Full::here());
        }
        let added = u32::try_from(steps.len()).map_err(|_| Full::here())?;
        self.next_id.checked_add(added).ok_or(Full::here())?;
        for (offset, &step) in steps.iter().enumerate() {
            self.next_id += 1;
            self.remaining.insert(
                index + offset,
                PlannedStep {
                    id: self.next_id.to_ne_bytes(),
                    step: Some(step),
                    starts_phase: starts_phase && offset == 0,
                },
            )?;
        }
        Ok(())
    }

    /// Inserts `phases` in order from `index`, which is where a phase ends, and gives the number of
    /// the first step inserted. Checks that all of them fit before changing the plan.
    fn insert_phases(&mut self, mut index: usize, phases: &[TurnPhase]) -> Result<u32, Full> {
        let added = phases.iter().try_fold(0usize, |count, phase| {
            count.checked_add(phase.steps().len()).ok_or(Full::here())
        })?;
        if added > L::Queue::<PlannedStep, CAPACITY>::CAPACITY - self.remaining.len() {
            return Err(Full::here());
        }
        self.next_id
            .checked_add(u32::try_from(added).map_err(|_| Full::here())?)
            .ok_or(Full::here())?;
        let first = self.next_id + 1;
        for phase in phases {
            let steps = phase.steps();
            self.insert(index, steps, true)?;
            index += steps.len();
        }
        Ok(first)
    }

    // The low bits of `played` record the step names. This bit records whether the
    // step just taken was already played this turn.
    const REPEATED: u16 = 1 << 15;

    // Records that a second combat phase has begun this turn.
    const LATER_COMBAT: u16 = 1 << 14;

    /// Whether the step numbered `id` still lies ahead.
    pub(crate) fn schedules(&self, id: u32) -> bool {
        self.remaining.iter().any(|entry| entry.id() == id)
    }

    fn has_played(&self, step: TurnStep) -> bool {
        self.played & (1 << step.index()) != 0
    }

    fn phase_end(&self, index: usize) -> usize {
        let rest = self.remaining.as_slice();
        (index..rest.len())
            .find(|&i| rest[i].starts_phase)
            .unwrap_or(rest.len())
    }

    fn remove(&mut self, index: usize) -> TurnStep {
        let removed = self.remaining.remove(index);
        if removed.starts_phase
            && let Some(next) = self.remaining.as_mut_slice().get_mut(index)
        {
            next.starts_phase = true;
        }
        removed.name()
    }
}

impl<L: Layout> State<L> {
    /// Identifies the current step independently of its name.
    pub fn step_position(&self) -> StepPosition {
        let step = self.turn.step;
        let ordinal = if self.turn_plan.next_id > 0 {
            self.turn_plan.ordinal
        } else {
            u32::try_from(step.index()).expect("a standard step fits in u32")
                + 1
                + if step == TurnStep::Cleanup {
                    self.turn_plan.ordinal
                } else {
                    0
                }
        };
        StepPosition {
            turn: self.turn.number,
            ordinal,
        }
    }

    /// Whether the current step is the first occurrence of its name in this turn.
    pub fn current_step_is_first(&self) -> bool {
        if self.has_turn_plan() {
            self.turn_plan.played & TurnPlan::<L>::REPEATED == 0
        } else {
            self.turn.step != TurnStep::Cleanup || self.turn_plan.ordinal == 0
        }
    }

    /// Whether the current phase or step is the first of its kind this turn: a combat phase for
    /// [`TurnStep::BeginningOfCombat`], in any of its steps, and otherwise the step itself. An
    /// ordinary turn has one of each, and an effect that adds one plans the turn.
    pub fn is_first_of_turn(&self, kind: TurnStep) -> bool {
        if kind == TurnStep::BeginningOfCombat {
            TurnPhase::of(self.turn.step) == TurnPhase::Combat
                && self.turn_plan.played & TurnPlan::<L>::LATER_COMBAT == 0
        } else {
            self.turn.step == kind && self.current_step_is_first()
        }
    }

    /// Whether this turn has a plan.
    pub fn has_turn_plan(&self) -> bool {
        self.turn_plan.next_id != 0
    }

    /// The names of the remaining steps, each with a target for its occurrence.
    pub fn later_steps(&self, format: Format) -> impl Iterator<Item = (TurnStep, StepTarget)> + '_ {
        let turn = self.turn.number;
        let planned = self.has_turn_plan();
        let steps = format.turn();
        let index = self.turn.step.index();
        // Fast path when the format's turn steps match `TurnStep`'s declaration order.
        let at = if steps.get(index) == Some(&self.turn.step) {
            index + 1
        } else {
            steps
                .iter()
                .position(|&step| step == self.turn.step)
                .map_or(steps.len(), |i| i + 1)
        };
        let rest = &steps[at..];
        self.turn_plan
            .remaining
            .iter()
            .scan(
                self.turn_plan.has_played(TurnStep::PrecombatMain),
                move |had_main, entry| {
                    let step = main_phase_name(entry.name(), *had_main);
                    *had_main |= step == TurnStep::PrecombatMain;
                    Some((
                        step,
                        StepTarget::Scheduled {
                            turn,
                            id: entry.id(),
                        },
                    ))
                },
            )
            .chain(rest.iter().filter(move |_| !planned).map(move |&step| {
                let ordinal = u32::try_from(step.index()).expect("a standard step fits in u32") + 1;
                (step, StepTarget::Standard(StepPosition { turn, ordinal }))
            }))
    }

    /// Compares a named milestone with the current position. In a planned turn, a
    /// milestone is reached at the first occurrence of its name.
    pub fn compare_named_step(&self, turn: u16, step: TurnStep) -> std::cmp::Ordering {
        self.turn.number.cmp(&turn).then_with(|| {
            if !self.has_turn_plan() {
                return self.turn.step.index().cmp(&step.index());
            }
            if self.turn.step == step {
                std::cmp::Ordering::Equal
            } else if self.turn_plan.has_played(step) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Less
            }
        })
    }

    /// Whether a target still lies ahead in the schedule.
    pub fn before_step(&self, target: StepTarget) -> bool {
        match target {
            StepTarget::Standard(position) => self.step_position() < position,
            StepTarget::Scheduled { turn, id } => {
                self.turn.number < turn
                    || (self.turn.number == turn && self.turn_plan.schedules(id))
            }
        }
    }

    /// Identifies the current combat for a caller playing through its end.
    pub fn combat_position(&self) -> CombatPosition {
        CombatPosition(StepPosition {
            turn: self.turn.number,
            ordinal: self.turn_plan.phase,
        })
    }

    /// Whether the specified combat has reached its end step or already ended.
    pub fn reached_end_of_combat(&self, combat: CombatPosition) -> bool {
        self.combat_position() != combat
            || self.turn.step == TurnStep::EndOfCombat
            || TurnPhase::of(self.turn.step) != TurnPhase::Combat
    }

    /// Starts the turn's queue with the format's steps. The rules may skip an entry
    /// before playing the first step.
    pub fn plan_turn(&mut self, format: Format) -> Result<(), Full> {
        self.turn_plan = TurnPlan::default();
        for &step in format.turn() {
            let starts_phase = matches!(
                step,
                TurnStep::Untap
                    | TurnStep::PrecombatMain
                    | TurnStep::BeginningOfCombat
                    | TurnStep::PostcombatMain
                    | TurnStep::End
            );
            let index = self.turn_plan.remaining.len();
            self.turn_plan.insert(index, &[step], starts_phase)?;
        }
        Ok(())
    }

    /// Reconstructs the ordinary remainder of a turn for a scenario placed directly in
    /// a step. No earlier turn-based actions are performed.
    pub fn plan_from_current_step(&mut self, t: &GameTable) -> Result<(), Full> {
        self.plan_turn(t.format())?;
        let current = self.turn.step;
        let first = self.turn.number == 1;
        if first && current != TurnStep::Draw {
            let _skipped = self.remove_step(TurnStep::Draw);
        }
        while self
            .take_planned_step(t)
            .is_some_and(|step| step != current)
        {}
        Ok(())
    }

    /// The first remaining entry, and whether it starts a new phase.
    pub fn planned_next_step(&self) -> Option<(TurnStep, bool)> {
        self.turn_plan
            .remaining
            .as_slice()
            .first()
            .map(|entry| (entry.name(), entry.starts_phase))
    }

    /// Takes the next entry, recording its place in the turn. Under [CR 505.1a],
    /// "Only the first main phase of the turn is a precombat main phase."
    ///
    /// [CR 505.1a]: https://yawgatog.com/resources/magic-rules/#R5051a
    pub fn take_planned_step(&mut self, t: &GameTable) -> Option<TurnStep> {
        let plan = &mut self.turn_plan;
        let entry = *plan.remaining.as_slice().first()?;
        plan.remaining.remove(0);
        plan.ordinal += 1;
        if entry.starts_phase {
            plan.phase = plan.ordinal;
        }
        let step = main_phase_name(entry.name(), plan.has_played(TurnStep::PrecombatMain));
        let repeated = plan.has_played(step);
        plan.played &= !TurnPlan::<L>::REPEATED;
        plan.played |= 1 << step.index();
        if repeated {
            plan.played |= TurnPlan::<L>::REPEATED;
            if step == TurnStep::BeginningOfCombat {
                plan.played |= TurnPlan::<L>::LATER_COMBAT;
            }
        }
        if step == TurnStep::Draw {
            use crate::layout::Number as _;
            let count = crate::trackers::Count::DrewInDrawStep;
            if let Some(place) = t.tally_place(count, vellum_card::Span::ThisTurn) {
                for player in self.active_players().in_seat_order() {
                    (self.trackers).set_place(usize::from(place), player, L::Count::ZERO);
                }
            }
        }
        Some(step)
    }

    /// Records a cleanup step the rules repeat after giving players priority.
    pub fn repeat_cleanup(&mut self) {
        self.turn_plan.ordinal += 1;
        if self.has_turn_plan() {
            self.turn_plan.played |= TurnPlan::<L>::REPEATED;
        }
    }

    /// Starts the first cleanup of an ordinary turn.
    pub fn reset_cleanup(&mut self) {
        self.turn_plan.ordinal = 0;
    }

    /// Inserts one step in the anchor's phase. An after-anchor can be the current step.
    /// Otherwise the first future step of that name is the anchor.
    ///
    /// Under [CR 500.9], "If multiple extra steps are created after the same step, the
    /// most recently created step will occur first."
    ///
    /// [CR 500.9]: https://yawgatog.com/resources/magic-rules/#R5009
    pub fn insert_step(
        &mut self,
        anchor: TurnStep,
        placement: Placement,
        step: TurnStep,
    ) -> Result<Option<Event<L>>, Full> {
        assert!(self.has_turn_plan());
        assert_eq!(TurnPhase::of(anchor), TurnPhase::of(step));
        let plan = &mut self.turn_plan;
        let index =
            if placement == Placement::After && plan.ordinal != 0 && self.turn.step == anchor {
                0
            } else if let Some(index) = plan
                .remaining
                .iter()
                .position(|entry| entry.name() == anchor)
            {
                index + usize::from(placement == Placement::After)
            } else {
                return Ok(None);
            };
        let starts =
            placement == Placement::Before && plan.remaining.as_slice()[index].starts_phase;
        plan.insert(index, &[step], starts)?;
        if starts {
            plan.remaining.as_mut_slice()[index + 1].starts_phase = false;
        }
        Ok(Some(Event::TurnPlanChanged(TurnChange::InsertStep(step))))
    }

    /// Inserts a phase at the boundary of the named phase. An after-anchor can be
    /// the current phase. Otherwise the first future phase of that kind is the anchor.
    ///
    /// Under [CR 500.8], "If multiple extra phases are created after the same phase, the
    /// most recently created phase will occur first."
    ///
    /// [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
    pub fn insert_phase(
        &mut self,
        anchor: TurnPhase,
        placement: Placement,
        phase: TurnPhase,
    ) -> Result<Option<Event<L>>, Full> {
        assert!(self.has_turn_plan());
        let plan = &mut self.turn_plan;
        let index = if placement == Placement::After
            && plan.ordinal != 0
            && TurnPhase::of(self.turn.step) == anchor
        {
            plan.phase_end(0)
        } else if let Some(index) = plan
            .remaining
            .iter()
            .position(|entry| entry.starts_phase && TurnPhase::of(entry.name()) == anchor)
        {
            match placement {
                Placement::Before => index,
                Placement::After => plan.phase_end(index + 1),
            }
        } else {
            return Ok(None);
        };
        plan.insert(index, phase.steps(), true)?;
        Ok(Some(Event::TurnPlanChanged(TurnChange::InsertPhase(phase))))
    }

    /// Adds `phases` in order after the current phase, if it is `after`, and gives the number
    /// of the first step added, which [`StepTarget::Scheduled`] names. None if none was.
    ///
    /// Under [CR 500.8], "They do this by adding the phases directly after the specified phase."
    /// A later insertion at the same boundary precedes the entire earlier insertion.
    /// Checks that the whole sequence fits before changing the plan.
    ///
    /// [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
    pub fn insert_phases_after_current(
        &mut self,
        after: TurnPhase,
        phases: &[TurnPhase],
    ) -> Result<Option<u32>, Full> {
        if phases.is_empty() || TurnPhase::of(self.turn.step) != after {
            return Ok(None);
        }
        assert!(self.has_turn_plan());
        self.turn_plan
            .insert_phases(self.turn_plan.phase_end(0), phases)
            .map(Some)
    }

    /// Adds `phases` in order after the turn's second main phase, and gives the number of the first
    /// step added. None if none was, because that phase has ended or the turn will have none.
    ///
    /// The second main phase is the first postcombat one, even when no combat phase comes before it
    /// ([CR 505.1a]): "Only the first main phase of the turn is a precombat main phase. All other
    /// main phases are postcombat main phases." It may be the current phase or still to come. Each
    /// later insertion comes before the earlier ones (see CR 500.8). Checks that the whole sequence
    /// fits before changing the plan.
    ///
    /// [CR 505.1a]: https://yawgatog.com/resources/magic-rules/#R5051a
    pub fn insert_phases_after_second_main(
        &mut self,
        phases: &[TurnPhase],
    ) -> Result<Option<u32>, Full> {
        if phases.is_empty() {
            return Ok(None);
        }
        assert!(self.has_turn_plan());
        let plan = &self.turn_plan;
        let index = if plan.has_played(TurnStep::PostcombatMain) {
            if self.turn.step != TurnStep::PostcombatMain
                || plan.played & TurnPlan::<L>::REPEATED != 0
            {
                return Ok(None);
            }
            plan.phase_end(0)
        } else {
            let before = usize::from(!plan.has_played(TurnStep::PrecombatMain));
            let second = (plan.remaining.iter().enumerate())
                .filter(|(_, entry)| TurnPhase::of(entry.name()) == TurnPhase::Main)
                .nth(before);
            let Some((index, _)) = second else {
                return Ok(None);
            };
            plan.phase_end(index + 1)
        };
        self.turn_plan.insert_phases(index, phases).map(Some)
    }

    /// Adds `phases` in order after the turn's first combat phase, and gives the number of the first
    /// step added. None if none was, because that phase has ended or the turn will have none.
    ///
    /// The first combat phase may be the current phase or still to come. Each later insertion comes
    /// before the earlier ones ([CR 500.8]): "If multiple extra phases are created after the same
    /// phase, the most recently created phase will occur first." Checks that the whole sequence
    /// fits before changing the plan.
    ///
    /// [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
    pub fn insert_phases_after_first_combat(
        &mut self,
        phases: &[TurnPhase],
    ) -> Result<Option<u32>, Full> {
        if phases.is_empty() {
            return Ok(None);
        }
        assert!(self.has_turn_plan());
        let plan = &self.turn_plan;
        // A combat phase whose first step was skipped has still begun.
        let begun = (TurnPhase::Combat.steps().iter()).any(|&step| plan.has_played(step));
        let index = if begun {
            if TurnPhase::of(self.turn.step) != TurnPhase::Combat
                || plan.played & TurnPlan::<L>::LATER_COMBAT != 0
            {
                return Ok(None);
            }
            plan.phase_end(0)
        } else {
            let first = (plan.remaining.iter())
                .position(|entry| TurnPhase::of(entry.name()) == TurnPhase::Combat);
            let Some(index) = first else {
                return Ok(None);
            };
            plan.phase_end(index + 1)
        };
        self.turn_plan.insert_phases(index, phases).map(Some)
    }

    /// The number of the first step of the last `phases` phases added to the turn, if they start with
    /// a combat phase, which [`State::step_lies_ahead`] follows. Asked of phases an effect has just
    /// added: their steps have the plan's highest numbers, and none of them has been played.
    pub fn first_step_of_added_combat(&self, phases: u32) -> Option<u32> {
        let plan = &self.turn_plan;
        let steps = plan.remaining.as_slice();
        let last = steps.iter().position(|step| step.id() == plan.next_id)?;
        let nth = usize::try_from(phases.checked_sub(1)?).ok()?;
        let first = (steps[..=last].iter().rev())
            .filter(|step| step.starts_phase)
            .nth(nth)?;
        (first.name() == TurnStep::BeginningOfCombat).then(|| first.id())
    }

    /// Whether the step numbered `id` in this turn's plan is still to come: it has been neither
    /// played nor skipped.
    pub fn step_lies_ahead(&self, id: u32) -> bool {
        self.turn_plan.schedules(id)
    }

    /// Adds `count` of `step` after the current phase, each in a phase of its own, and says
    /// whether it added any ([CR 500.10]): "In that case, that effect first creates the phase
    /// which normally contains that step directly after the specified phase. Any other steps that
    /// phase would normally have are skipped". As phases, they come before the phases added
    /// earlier after the same one (see CR 500.8). Checks that all of them fit before changing the
    /// plan.
    ///
    /// [CR 500.10]: https://yawgatog.com/resources/magic-rules/#R50010
    pub fn insert_step_phases_after_current(
        &mut self,
        step: TurnStep,
        count: u16,
    ) -> Result<bool, Full> {
        if count == 0 {
            return Ok(false);
        }
        assert!(self.has_turn_plan());
        let plan = &mut self.turn_plan;
        let added = usize::from(count);
        if added > L::Queue::<PlannedStep, CAPACITY>::CAPACITY - plan.remaining.len() {
            return Err(Full::here());
        }
        plan.next_id
            .checked_add(u32::from(count))
            .ok_or(Full::here())?;
        let first = plan.phase_end(0);
        for index in first..first + added {
            plan.insert(index, &[step], true)?;
        }
        Ok(true)
    }

    /// Removes the first remaining step of this name.
    ///
    /// Under [CR 500.11], "To skip a step, phase, or turn is to proceed past it as though
    /// it didn’t exist."
    ///
    /// [CR 500.11]: https://yawgatog.com/resources/magic-rules/#R50011
    pub fn remove_step(&mut self, step: TurnStep) -> Option<Event<L>> {
        let plan = &mut self.turn_plan;
        let index = plan
            .remaining
            .iter()
            .position(|entry| entry.name() == step)?;
        plan.remove(index);
        Some(Event::TurnPlanChanged(TurnChange::RemoveStep(step)))
    }

    /// Removes the first remaining phase of this kind.
    pub fn remove_phase(&mut self, phase: TurnPhase) -> Option<Event<L>> {
        let plan = &mut self.turn_plan;
        let index = plan
            .remaining
            .iter()
            .position(|entry| entry.starts_phase && TurnPhase::of(entry.name()) == phase)?;
        let end = plan.phase_end(index + 1);
        for _ in index..end {
            plan.remaining.remove(index);
        }
        Some(Event::TurnPlanChanged(TurnChange::RemovePhase(phase)))
    }

    /// Leaves a single cleanup step in the queue (see [CR 725.1d]):
    /// "The game skips straight to the cleanup step".
    ///
    /// [CR 725.1d]: https://yawgatog.com/resources/magic-rules/#R7251d
    pub fn cut_to_cleanup(&mut self) -> Result<Event<L>, Full> {
        assert!(self.has_turn_plan());
        self.turn_plan.next_id.checked_add(1).ok_or(Full::here())?;
        self.turn_plan.remaining.clear();
        self.turn_plan.insert(0, &[TurnStep::Cleanup], true)?;
        Ok(Event::TurnPlanChanged(TurnChange::CutToCleanup))
    }
}

/// The first main phase actually played is precombat, even if the plan was edited.
fn main_phase_name(step: TurnStep, had_main: bool) -> TurnStep {
    if TurnPhase::of(step) == TurnPhase::Main {
        if had_main {
            TurnStep::PostcombatMain
        } else {
            TurnStep::PrecombatMain
        }
    } else {
        step
    }
}
