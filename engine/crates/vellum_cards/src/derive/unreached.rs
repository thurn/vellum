//! The last openings of the generator: those a card needs when no other opening shows what it
//! does, or when nothing else could play it at all.

use std::collections::BTreeSet;

use super::position::Place;
use super::{Generator, openings, recipe, without_targets, witness};

impl Generator<'_> {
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
