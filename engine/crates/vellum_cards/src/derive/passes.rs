//! Passes over a card's places that play its openings again from other positions: a
//! dungeon's rooms, and positions that change what the card can target or pay with.

use std::collections::BTreeSet;

use vellum_scenario::Scenario;

use super::position::targets::{
    has_optional_target, unavailable, with_exclusive_partners, without_targets,
};
use super::position::{Place, early, preamble, start, with_filter_partners};
use super::{Generator, PREFIX, has_custom_body, play, recipe, witness};

impl Generator<'_> {
    /// Play a dungeon's rooms from the cards that venture into it. A dungeon is never in a
    /// hand or on the stack: a player brings it into the command zone from outside the game
    /// by venturing into it (CR 309.2a), so no scenario can cast or play it.
    /// Each card that lists the dungeon among the cards it creates is played instead, from
    /// each of its own places and openings, with the dungeon in its owner's sideboard as a
    /// real game has it. A run is kept only where one of the dungeon's rooms went on the
    /// stack.
    pub(super) fn dungeon(&mut self) {
        let dungeon = self.def;
        let venturers = self.cards.cards().iter().copied().filter(|card| {
            card.tokens.iter().any(|&t| std::ptr::eq(t, dungeon)) && !has_custom_body(card)
        });
        for venturer in venturers {
            for place in Place::of(venturer) {
                if matches!(place, Place::Mana(..)) {
                    continue;
                }
                let mut start = start(venturer, place, None);
                start.setup.players[0].sideboard = Vec::leak(vec![dungeon.name]);
                let start = start.interaction(Vec::leak(
                    start
                        .interaction
                        .iter()
                        .copied()
                        .chain([venturer.name])
                        .collect(),
                ));
                let mut seen = BTreeSet::new();
                let preamble = preamble(venturer, place);
                let list = self.discover(venturer, place, &start, &[], &preamble);
                for (label, stimuli) in list {
                    let label = format!("{label} {} by {}", place.words(), venturer.name);
                    self.opening(place, &start, &[], &label, &stimuli, &mut seen);
                }
                self.base = None;
            }
        }
    }

    /// Play each place's openings again from positions that tell a target filter of the card
    /// apart: one with a candidate for each of its alternatives alone, and one with no
    /// candidate at all. Where nothing can be targeted, a scenario shows that a card with a
    /// required target can't be cast or activated, and the openings cast a card whose target
    /// is optional with no target.
    pub(super) fn target_positions(&mut self) {
        let def = self.def;
        for place in Place::of(def) {
            let base = start(def, place, None);
            let mut starts = Vec::new();
            if let Some(start) = with_exclusive_partners(def, place, &base) {
                starts.push((start, "exclusive partners"));
            }
            if let Some(bare) = without_targets(def, place, &base) {
                self.push_unavailable(place, &base, &bare);
                if has_optional_target(def) {
                    starts.push((bare, "no targets"));
                }
            }
            for (start, detail) in starts {
                // An opening written for the ordinary positions may find what it plays first,
                // such as a lead sorcery's target, gone from these. Such a run is left out:
                // it says nothing about the card.
                let failures = self.generated.failures.len();
                let mut seen = BTreeSet::new();
                let pre = preamble(def, place);
                self.play_openings(
                    place,
                    &start,
                    &[],
                    &pre,
                    false,
                    |l| format!("{l} {} with {detail}", place.words()),
                    &mut seen,
                );
                self.generated.failures.truncate(failures);
            }
        }
    }

    /// Add the scenario that the card can't be cast or activated from `bare`, when it can be from
    /// `start` ([`unavailable`]).
    pub(super) fn push_unavailable(&mut self, place: Place, start: &Scenario, bare: &Scenario) {
        if let Some(plan) = &mut self.plan {
            plan.opening("available", place, start, &[], &[]);
            plan.opening("unavailable", place, bare, &[], &[]);
            return;
        }
        if let Some(action) = unavailable(self.cards, self.def, place, start, bare) {
            let name = String::leak(format!(
                "{PREFIX} {}: unavailable {} without targets",
                self.generated.scenarios.len() + 1,
                place.words(),
            ));
            self.generated.scenarios.push(Scenario {
                name,
                actions: Vec::leak(vec![action]),
                ..*bare
            });
        }
    }

    /// Play openings again from each position of [`witness::followed`] with filter partners:
    /// those it names, or every one, each followed by what it says player 0 does next.
    pub(super) fn followed_positions(&mut self) {
        self.play_followed(witness::followed(self.def));
    }

    pub(super) fn play_followed(&mut self, list: Vec<witness::followed::Followed>) {
        let def = self.def;
        for followed in list {
            let witness = followed.witness;
            if witness.cards().any(|card| card == def.name) {
                continue;
            }
            for place in Place::of(def) {
                if matches!(place, Place::Mana(..)) || early(def, place) {
                    continue;
                }
                // The filter partners pay a cost such as "Sacrifice a Goblin" and give a target
                // filter candidates the witness lacks.
                let start = start(def, place, Some(witness));
                let start = with_filter_partners(def, place, &start).unwrap_or(start);
                // As in `target_positions`, a run that the added objects make unplayable says
                // nothing about the card.
                let failures = self.generated.failures.len();
                let mut seen = BTreeSet::new();
                let preamble = preamble(def, place);
                if let Some(plan) = &mut self.plan {
                    plan.note(&(&followed.only, followed.then));
                }
                let list = self.discover(def, place, &start, witness.prelude, &preamble);
                for (label, mut stimuli) in list {
                    if (followed.only.as_ref()).is_some_and(|only| !only.contains(&label)) {
                        continue;
                    }
                    stimuli.extend(followed.then.map(play::Stimulus::Try));
                    let label = format!("{label} {} {}", place.words(), witness.words);
                    self.opening(place, &start, witness.prelude, &label, &stimuli, &mut seen);
                }
                self.base = None;
                self.generated.failures.truncate(failures);
            }
        }
    }

    /// For a card that nothing above could play, such as a spell that sacrifices a creature to
    /// return another from a graveyard: play the openings from a position with both a target
    /// of each alternative and an object for each cost. Only such a card gets these, so no
    /// other card's scenario numbers move.
    /// The openings for costs come after these.
    pub(super) fn paid_target_positions(&mut self) {
        if self.may_lack_scenarios() {
            self.play_paid_targets();
        }
        self.cost_openings();
    }

    pub(super) fn play_paid_targets(&mut self) {
        let def = self.def;
        for place in Place::of(def) {
            let base = start(def, place, None);
            let Some(targets) = with_exclusive_partners(def, place, &base) else {
                continue;
            };
            let Some(start) = with_filter_partners(def, place, &targets) else {
                continue;
            };
            // As in `target_positions`, a run that the added objects make unplayable says
            // nothing about the card.
            let failures = self.generated.failures.len();
            let mut seen = BTreeSet::new();
            let pre = preamble(def, place);
            self.play_openings(
                place,
                &start,
                &[],
                &pre,
                false,
                |l| format!("{l} {} with paid targets", place.words()),
                &mut seen,
            );
            self.generated.failures.truncate(failures);
        }
    }

    /// Only where nothing else played the card, so no other card's scenarios change.
    pub(super) fn last_resort_openings(&mut self) {
        if self.may_lack_scenarios() {
            for opening in recipe::timed_openings(self.def)
                .into_iter()
                .chain(recipe::discard_opening(self.def))
                .chain(recipe::unplayed_openings(self.def))
                .chain(recipe::situation_openings(self.def))
            {
                self.play_recipe(&opening);
            }
        }
        if self.may_lack_scenarios() {
            self.own_name_positions();
        }
    }

    /// Play the openings with no permanent of the opponent's sharing a name with one of the
    /// caster's. Where the caster chooses which object is next, as in "For each land, destroy
    /// that land unless any player pays 1 life", a script names a card, which can't say whose
    /// Island is meant, and every run is left out.
    fn own_name_positions(&mut self) {
        let def = self.def;
        for place in Place::of(def) {
            let mut start = start(def, place, None);
            let own = start.setup.players[0].permanents;
            let theirs = start.setup.players[1].permanents;
            start.setup.players[1].permanents = Vec::leak(
                theirs
                    .iter()
                    .copied()
                    .filter(|theirs| own.iter().all(|own| own.card != theirs.card))
                    .collect(),
            );
            let failures = self.generated.failures.len();
            let mut seen = BTreeSet::new();
            let pre = preamble(def, place);
            self.play_openings(
                place,
                &start,
                &[],
                &pre,
                false,
                |l| format!("{l} {} with no shared names", place.words()),
                &mut seen,
            );
            self.generated.failures.truncate(failures);
        }
    }

    /// Play the openings again with a card in a graveyard for each triggered ability that
    /// targets one there ([`recipe::with_trigger_graveyard_targets`]), so the ability has a
    /// target, and the walk answers its choices both ways.
    pub(super) fn graveyard_target_positions(&mut self) {
        let def = self.def;
        for place in Place::of(def) {
            let base = start(def, place, None);
            let Some(start) = recipe::with_trigger_graveyard_targets(def, place, &base) else {
                continue;
            };
            // As in `target_positions`, a run that the added card makes unplayable says
            // nothing about the card.
            let failures = self.generated.failures.len();
            let mut seen = BTreeSet::new();
            let pre = preamble(def, place);
            self.play_openings(
                place,
                &start,
                &[],
                &pre,
                false,
                |l| format!("{l} {} with a graveyard target", place.words()),
                &mut seen,
            );
            self.generated.failures.truncate(failures);
        }
    }

    /// Play the openings for numbers, players, targets and filters that nothing above tells
    /// apart ([`witness::told_apart_openings`]). As in `apart_openings`, a run that the added
    /// objects make unplayable is left out.
    pub(super) fn told_apart_openings(&mut self) {
        let failures = self.generated.failures.len();
        for opening in witness::told_apart_openings(self.def) {
            self.play_recipe(&opening);
        }
        self.generated.failures.truncate(failures);
        let next = self.generated.scenarios.len() + 1;
        let unavailable = witness::told_apart_unavailable(self.def, next);
        self.generated.scenarios.extend(unavailable);
    }

    /// Play the openings that show what a temporary change gives and which object an instruction
    /// is about ([`witness::temporary_openings`]), leaving out unplayable runs as
    /// `apart_openings` does.
    pub(super) fn temporary_openings(&mut self) {
        let failures = self.generated.failures.len();
        for opening in witness::temporary_openings(self.def) {
            self.play_recipe(&opening);
        }
        self.generated.failures.truncate(failures);
    }
}
