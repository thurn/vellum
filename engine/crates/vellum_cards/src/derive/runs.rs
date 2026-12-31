//! Playing an opening: its runs, and the scenarios kept from them.

use std::collections::{BTreeSet, VecDeque};

use vellum_engine::{DecisionKind, Large, Layout, Small};
use vellum_scenario::{Action, Scenario};

use super::plan::is_dealt_in_large;
use super::play::{Answers, Walk, walk};
use super::position::Place;
use super::unreached::Alike;
use super::{Generator, MOST_RUNS, PREFIX, play, recipe};

impl Generator<'_> {
    pub(super) fn play_recipe(&mut self, opening: &recipe::Opening) {
        self.opening(
            opening.place,
            &opening.start,
            &[],
            &opening.label,
            &opening.stimuli,
            &mut BTreeSet::new(),
        );
    }

    /// Discover and play every opening from `start`, reusing the starting walk built for
    /// discovery across all openings.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn play_openings(
        &mut self,
        place: Place,
        start: &Scenario,
        prelude: &[Action],
        preamble: &[play::Stimulus],
        stop_early: bool,
        mut make_label: impl FnMut(String) -> String,
        seen: &mut BTreeSet<String>,
    ) {
        let list = self.discover(self.def, place, start, prelude, preamble);
        for (label, stimuli) in list {
            let label = make_label(label);
            if self.opening(place, start, prelude, &label, &stimuli, seen) && stop_early {
                break;
            }
        }
        self.base = None;
    }

    /// Play one opening and its alternate answers. Return whether a mana opening has
    /// already shown the source paying for a spell.
    pub(super) fn opening(
        &mut self,
        place: Place,
        start: &Scenario,
        prelude: &[Action],
        label: &str,
        stimuli: &[play::Stimulus],
        seen: &mut BTreeSet<String>,
    ) -> bool {
        if let Some(plan) = &mut self.plan {
            // The player counters of the second play below come from the definition alone.
            plan.opening(label, place, start, prelude, stimuli);
            return false;
        }
        if self.play_opening(place, start, prelude, label, stimuli, seen) {
            return true;
        }
        if matches!(place, Place::Mana(..)) || self.counters.iter().all(|c| c.is_empty()) {
            return false;
        }
        let mut start = *start;
        for (setup, counters) in start.setup.players.iter_mut().zip(self.counters) {
            setup.counters = counters;
        }
        let saved = self.base.take();
        let shown = self.play_opening(
            place,
            &start,
            prelude,
            &format!("{label} with player counters"),
            stimuli,
            seen,
        );
        self.base = saved;
        shown
    }

    pub(super) fn play_opening(
        &mut self,
        place: Place,
        start: &Scenario,
        prelude: &[Action],
        label: &str,
        stimuli: &[play::Stimulus],
        seen: &mut BTreeSet<String>,
    ) -> bool {
        if is_dealt_in_large(self.cards, start) {
            let from = Walk::<Large>::new(self.cards, start, prelude);
            return self.play_from(from, place, start, prelude, label, stimuli, seen);
        }
        let from = match &self.base {
            Some(walk) => Ok(walk.clone()),
            None => Walk::<Small>::new(self.cards, start, prelude),
        };
        self.play_from(from, place, start, prelude, label, stimuli, seen)
    }

    /// [`Generator::play_opening`] from the walk `initial`, in its layout.
    #[allow(clippy::too_many_arguments)]
    fn play_from<L: Layout>(
        &mut self,
        initial: Result<Walk<L>, String>,
        place: Place,
        start: &Scenario,
        prelude: &[Action],
        label: &str,
        stimuli: &[play::Stimulus],
        seen: &mut BTreeSet<String>,
    ) -> bool {
        // The runs still to play, each a walk to go on with and the answer it is to give
        // the question it stopped at, and the answers some run gave or will give.
        let mut pending: VecDeque<(Walk<L>, Option<usize>)> = VecDeque::new();
        match initial {
            Ok(first) => pending.push_back((first, None)),
            // The card's own question leaves the witness unset, which says nothing against the card.
            Err(e) if e.starts_with(play::silent::INTERRUPTED) => {}
            Err(e) => self.generated.failures.push(format!("{label}: {e}")),
        }
        let mut taken = Answers::new();
        let mut runs = 0;
        while let Some((from, answer)) = pending.pop_front() {
            if runs == MOST_RUNS {
                self.generated.cut += pending.len() + 1;
                break;
            }
            runs += 1;
            let mut branches = Vec::new();
            let run = match walk(self.def, stimuli, from, answer, &mut taken, &mut branches) {
                Ok(walked) => walked.finish(self.def, place),
                Err(e) => {
                    let failure = format!("{label}: {e}");
                    if e.starts_with(play::NO_ANSWER) {
                        self.alike.push(Alike {
                            failure: failure.clone(),
                            place,
                            start: *start,
                            prelude: prelude.to_vec(),
                            label: label.to_owned(),
                            stimuli: stimuli.to_vec(),
                        });
                    }
                    self.generated.failures.push(failure);
                    break;
                }
            };
            if !matches!(place, Place::Mana(..)) {
                pending.extend(branches.into_iter().map(|(w, answer)| (w, Some(answer))));
            }
            // A block among several attackers, which neither oracle's exporter can say,
            // leaves the run out, as does a question after indistinguishable triggers.
            let block = |a: &Action| matches!(a, Action::Answer { kind, .. } if *kind == DecisionKind::BlockTarget);
            if run.unavailable || run.unordered || run.actions.iter().any(block) {
                continue;
            }
            if !run.touched || !seen.insert(format!("{:?}", run.actions)) {
                continue;
            }
            let name = String::leak(format!(
                "{PREFIX} {}: {label}",
                self.generated.scenarios.len() + 1,
            ));
            let scenario = Scenario {
                name,
                actions: Vec::leak(run.actions),
                ..*start
            };
            self.generated.scenarios.push(scenario);
            if let Place::Mana(..) = place {
                // As mana, the card's part is the same whatever the spell asks: one run
                // of the first spell it pays for is enough.
                return true;
            }
        }
        false
    }
}
