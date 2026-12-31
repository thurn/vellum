//! Compare the engine's two state layouts as they play the same game.

use vellum_engine::large::{apply, next};
use vellum_engine::state::Flag;
use vellum_engine::{
    CardTable, Choice, Decision, GameTable, Large, Layout, Profile, Relayout, Replay, Scratch,
    Seat, State, Step, concede,
};

use super::{Runner, upcoming, without_engine_checks};
use crate::setup::{Slots, with_layout};
use crate::{Assertion, Failure, Scenario};

/// Runs every action of a scenario, comparing the widened state and the decision with
/// those reached by playing the same choices in Large. A deal too big for Small plays
/// in Large alone, where the script and its assertions still have to pass.
pub fn plays_alike_in_both_layouts(
    cards: &'static CardTable,
    scenario: &Scenario,
) -> Result<(), Failure> {
    with_layout(
        cards,
        scenario,
        Slots::Dealt,
        scenario,
        |t, s, scenario| {
            let comparison = Box::new(LayoutComparison::new(&s, &t));
            let mut runner = Runner::from_position(t, s);
            runner.comparison = Some(comparison);
            play_actions(&mut runner, scenario)
        },
        |t, s, scenario| play_actions(&mut Runner::from_position(t, s), scenario),
    )
}

/// What came of playing a scenario in Large with and without batching.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Batching {
    /// The batching game never held a token stack.
    NoStacks,
    /// The batching game held a token stack, and both games ended alike.
    Alike,
    /// A batched stack entry (identical triggers or spell copies) resolved as one where the
    /// script answers for each, so the two games' ends say nothing about each other.
    ScriptDiverges,
}

/// Plays a scenario in Large twice, once keeping identical tokens as token stacks and
/// identical spell copies as one batched stack entry, as every Large game does, and once making
/// each in a slot of its own, as the layout comparison does. Both games must pass the
/// scenario's assertions and end with the same life, zones and stack, and the same permanents
/// one by one, with their counters, as a player sees them.
pub fn plays_alike_with_batches(
    cards: &'static CardTable,
    scenario: &Scenario,
) -> Result<Batching, Failure> {
    with_layout(
        cards,
        scenario,
        Slots::Dealt,
        scenario,
        |t, s, scenario| batches_alike(t, s.widen(), scenario),
        batches_alike,
    )
}

fn batches_alike(t: GameTable, s: State<Large>, scenario: &Scenario) -> Result<Batching, Failure> {
    let single = t.without_batches();
    let mut runner = Runner::from_position(t.clone(), s.clone());
    // Most scenarios hold no stack, and the layout comparison has made the engine's checks of
    // itself on those positions already.
    match without_engine_checks(|| play_actions(&mut runner, scenario)) {
        Err(_) if runner.held.batch => return Ok(Batching::ScriptDiverges),
        Err(failure) if !runner.held.stack => return Err(failure),
        Ok(()) if !runner.held.stack => return Ok(Batching::NoStacks),
        _ => {}
    }
    runner = Runner::from_position(t, s.clone());
    play_actions(&mut runner, scenario)?;
    let mut apart = Runner::from_position(single, s);
    play_actions(&mut apart, scenario)?;
    if runner.held.batch && !(runner.s.stack().is_empty() && apart.s.stack().is_empty()) {
        return Ok(Batching::ScriptDiverges);
    }
    let end = |runner: &mut Runner<Large>| {
        runner.snapshot().map_err(|message| Failure {
            scenario: scenario.name,
            action: None,
            message,
        })
    };
    let (batched, without) = (end(&mut runner)?, end(&mut apart)?);
    let batched = facts(&batched, &runner);
    let without = facts(&without, &apart);
    if batched == without {
        return Ok(Batching::Alike);
    }
    let only = |these: &[String], those: &[String]| {
        let mut rest = those.to_vec();
        let mut only = these.to_vec();
        only.retain(|fact| match rest.iter().position(|other| other == fact) {
            Some(i) => {
                rest.swap_remove(i);
                false
            }
            None => true,
        });
        only.join("; ")
    };
    Err(Failure {
        scenario: scenario.name,
        action: None,
        message: format!(
            "the game ends otherwise where identical tokens share a slot. Only with shared \
             slots: [{}]. Only with a slot each: [{}]",
            only(&batched, &without),
            only(&without, &batched),
        ),
    })
}

/// The facts of a final `snapshot` and each permanent of `runner`'s game, in a fixed order that
/// says nothing of which permanent has which slot. A token stack counts as that many permanents,
/// and each permanent is listed with its counters, which the snapshot gives only for one that
/// shares its name with no other.
fn facts(snapshot: &[Assertion], runner: &Runner<Large>) -> Vec<String> {
    let s = &runner.s;
    // `Assertion` has no `PartialEq`; its `Debug` text holds every field.
    let mut facts: Vec<String> = snapshot
        .iter()
        .filter(|fact| {
            !matches!(
                fact,
                Assertion::PermanentState { .. } | Assertion::Counters { .. }
            )
        })
        .map(|fact| format!("{fact:?}"))
        .collect();
    for &slot in s.battlefield() {
        let mut state = runner.permanent_state(slot);
        if let Some(host) = &mut state.attached_to {
            host.index = 0;
        }
        let counters: Vec<_> = s.counters(slot).iter().collect();
        let fact = format!(
            "{} of {:?}: tapped {}, counters {counters:?}, {state:?}",
            runner.name(slot),
            s.controller(slot),
            s.object(slot).flags().has(Flag::Tapped),
        );
        for _ in 0..s.multiplicity(slot) {
            facts.push(fact.clone());
        }
    }
    facts.sort_unstable();
    facts
}

fn play_actions<L: Layout>(runner: &mut Runner<L>, scenario: &Scenario) -> Result<(), Failure> {
    let fail = |action, message| Failure {
        scenario: scenario.name,
        action,
        message,
    };
    runner.fix_chance(scenario);
    for (i, &action) in scenario.actions.iter().enumerate() {
        runner.upcoming = upcoming(&scenario.actions[i..]);
        runner
            .act(action)
            .map_err(|message| fail(Some(i), message))?;
    }
    // Play on to the next decision. What the last action put on the stack, such as the ability
    // of a land that enters, resolves on the way there when no player has anything to do first.
    runner.upcoming = None;
    runner
        .position()
        .map_err(|message| fail(scenario.actions.len().checked_sub(1), message))?;
    if let Some(comparison) = &runner.comparison {
        comparison
            .check_state(&runner.s)
            .map_err(|message| fail(scenario.actions.len().checked_sub(1), message))?;
    }
    Ok(())
}

/// A shadow game in Large, for tests that drive a Small game and compare the layouts at
/// each decision. The caller advances Small first and gives both games the same choices.
///
/// The shadow game makes each token and each spell copy in a slot of its own, as Small does
/// ([`GameTable::without_batches`]), rather than keeping identical tokens as one token stack
/// and identical copies as one batched stack entry: a stack of two Map tokens fills one slot
/// where Small fills two, so the states would differ slot by slot though they hold the same
/// permanents. Whether batching plays the same game is tested apart, by what a player can see
/// ([`plays_alike_with_batches`]).
pub struct LayoutComparison {
    table: GameTable,
    large: State<Large>,
    scratch: Scratch<Large>,
    decisions: usize,
}

impl LayoutComparison {
    /// Starts the shadow game from `small`, the game `table` plays.
    pub fn new(small: &State, table: &GameTable) -> Self {
        Self {
            table: table.without_batches(),
            large: small.widen(),
            scratch: Scratch::new(),
            decisions: 0,
        }
    }

    // Each game consumes the same fixed rolls independently. A resolution
    // that pauses replays its own outcomes before it draws the next roll.
    pub(super) fn set_chance(&mut self, chance: vellum_engine::chance::Chance) {
        self.scratch.events.set_chance(Some(chance));
    }

    pub(super) fn set_profile(&mut self, profile: Profile) {
        self.large.set_profile(profile);
    }

    pub(super) fn concede(&mut self, player: Seat) {
        concede(&mut self.large, &self.table, &mut self.scratch, player);
    }

    pub fn apply(&mut self, choice: Choice) {
        apply(
            &mut self.large,
            &self.table,
            &mut self.scratch,
            &mut Replay,
            choice,
        );
    }

    /// Advances Large and compares the resulting steps and states. A mismatch names the
    /// decision, its position in the game, and the first differing field.
    pub fn check_next<L: Layout>(
        &mut self,
        small: &State<L>,
        step: &Step<L>,
    ) -> Result<(), String> {
        let large = next(&mut self.large, &self.table, &mut self.scratch, &mut Replay);
        let widened = step.relayout();
        if widened != large {
            let difference = match (&widened, &large) {
                (Step::Decide(left), Step::Decide(right)) => {
                    format!("decision.{}", decision_difference(left, right))
                }
                (Step::Over(_), Step::Over(_)) => "outcome".to_string(),
                _ => "step".to_string(),
            };
            return Err(format!(
                "{} differs in {difference}: Small reached {widened:?}, Large reached {large:?}",
                self.position(small),
            ));
        }
        self.check_state(small)?;
        self.decisions += usize::from(matches!(step, Step::Decide(_)));
        Ok(())
    }

    fn check_state<L: Layout>(&self, small: &State<L>) -> Result<(), String> {
        if let Some(field) = small.relayout().first_difference(&self.large) {
            return Err(format!(
                "{} differs in state.{field} between Small and Large",
                self.position(small),
            ));
        }
        Ok(())
    }

    fn position<L: Layout>(&self, small: &State<L>) -> String {
        let turn = small.turn();
        format!(
            "decision {} in turn {} {:?}",
            self.decisions + 1,
            turn.number(),
            turn.step(),
        )
    }
}

fn decision_difference(left: &Decision<Large>, right: &Decision<Large>) -> &'static str {
    let Decision {
        player,
        decider,
        kind,
        candidates,
        prompt,
        about,
        filter,
    } = left;
    [
        (player != &right.player, "player"),
        (decider != &right.decider, "decider"),
        (kind != &right.kind, "kind"),
        (candidates != &right.candidates, "candidates"),
        (prompt != &right.prompt, "prompt"),
        (about != &right.about, "about"),
        (filter != &right.filter, "filter"),
    ]
    .into_iter()
    .find_map(|(differs, field)| differs.then_some(field))
    .expect("the decisions differ")
}
