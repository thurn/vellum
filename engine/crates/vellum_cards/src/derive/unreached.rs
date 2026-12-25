//! The last openings of the generator: those a card needs when no other opening shows what it
//! does, when nothing else could play it at all, or when a script could name no answer to a
//! question.

use std::collections::BTreeSet;

use vellum_card::CardDef;
use vellum_scenario::{Action, Scenario};

use super::position::Place;
use super::position::apart::names_apart;
use super::{Generator, openings, play, recipe, without_targets, witness};

/// An opening of [`Generator::names_apart_openings`].
pub(super) struct Alike {
    pub(super) failure: String,
    pub(super) place: Place,
    pub(super) start: Scenario,
    pub(super) prelude: Vec<Action>,
    pub(super) label: String,
    pub(super) stimuli: Vec<play::Stimulus>,
}

impl Generator<'_> {
    /// Play the openings that come after every other one, so no scenario's number changes.
    pub(super) fn final_openings(&mut self) {
        for opening in recipe::tapped_sacrifice_openings(self.cards, self.def) {
            self.play_recipe(&opening);
        }
        self.names_apart_openings();
    }

    /// Play each opening that failed because a question's candidates share their names once more
    /// from a position with one of its own name for each player ([`names_apart`]). Where that
    /// plays, it stands in for the opening that failed. They come last, so no scenario's number
    /// changes.
    fn names_apart_openings(&mut self) {
        for alike in std::mem::take(&mut self.alike) {
            let failures = &self.generated.failures;
            let Some(at) = failures.iter().position(|f| *f == alike.failure) else {
                continue;
            };
            let (failed, played) = (failures.len(), self.generated.scenarios.len());
            self.play_opening(
                alike.place,
                &names_apart(self.def, &alike.start),
                &alike.prelude,
                &format!("{} with names apart", alike.label),
                &alike.stimuli,
                &mut BTreeSet::new(),
            );
            if self.generated.failures.len() == failed && self.generated.scenarios.len() > played {
                self.generated.failures.remove(at);
            } else {
                let alike_again = (self.generated.failures[failed..].iter())
                    .all(|f| f.contains("to a Target decision"));
                self.generated.failures.truncate(failed);
                self.generated.scenarios.truncate(played);
                // "Any number of target permanents you control" can offer two Plains and two
                // Islands, which no script can tell apart. Such a run is left out, as one
                // among candidates that all share a name is.
                if alike_again
                    && takes_any_number(self.def)
                    && alike.failure.contains("to a Target decision")
                {
                    self.generated.failures.remove(at);
                }
            }
        }
    }

    /// The openings for abilities that show only while a creature attacks, is face down or has
    /// protection from a class ([`witness::granted`]), and those of [`Generator::unreached`].
    pub(super) fn unreached_openings(&mut self) {
        for opening in witness::granted::openings(self.def) {
            self.play_recipe(&opening);
        }
        self.unreached();
    }

    /// For a card that nothing above could play: the openings and positions of
    /// [`recipe::unreached_openings`] and [`recipe::unreached_position`]. Where a graveyard card
    /// is the target it lacked, a scenario also shows that the card can't be cast without it.
    fn unreached(&mut self) {
        if !self.generated.scenarios.is_empty() {
            return;
        }
        let def = self.def;
        let failures = self.generated.failures.len();
        for opening in recipe::unreached_openings(def) {
            self.play_recipe(&opening);
        }
        for place in Place::of(def) {
            let Some(start) = recipe::unreached_position(def, place) else {
                continue;
            };
            let mut seen = BTreeSet::new();
            for (label, stimuli) in openings(self.cards, def, place, &start, &[], &[]) {
                let label = format!("{label} {} with what it needs", place.words());
                self.opening(place, &start, &[], &label, &stimuli, &mut seen);
            }
            if let Some(bare) = without_targets(def, place, &start) {
                self.push_unavailable(place, &start, &bare);
            }
        }
        self.generated.failures.truncate(failures);
    }
}

/// Whether an ability of `def` takes any number of targets.
fn takes_any_number(def: &CardDef) -> bool {
    (def.faces.iter())
        .flat_map(|face| face.abilities.iter())
        .any(|ability| (ability.targets().iter()).any(|spec| spec.count == u8::MAX))
}
