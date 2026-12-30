//! The last openings of the generator: those a card needs when no other opening shows what it
//! does, when nothing else could play it at all, or when a script could name no answer to a
//! question.

use std::collections::BTreeSet;

use vellum_card::{Behavior, CardDef, Effect, Stop};
use vellum_scenario::{Action, Scenario};

use super::position::Place;
use super::position::apart::names_apart;
use super::position::targets::without_targets;
use super::{Generator, play, recipe, witness};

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
        // Every card with splice, whatever else it played: no other opening splices it.
        if let Some(opening) = recipe::spliced_opening(self.def) {
            self.play_recipe(&opening);
        }
        self.names_apart_openings();
        for opening in witness::bystander_openings(self.def) {
            self.play_recipe(&opening);
        }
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
                let left_out = [
                    ("to a Target decision", takes_a_variable_number(self.def)),
                    (
                        "to a ChooseObject decision",
                        repeats_a_number_of_times(self.def),
                    ),
                ];
                let alike_again = left_out.iter().any(|&(asked, may)| {
                    may && alike.failure.contains(asked)
                        && (self.generated.failures[failed..].iter()).all(|f| f.contains(asked))
                });
                self.generated.failures.truncate(failed);
                self.generated.scenarios.truncate(played);
                // "Any number of target permanents you control" can offer two Plains and two
                // Islands, and so can the later targets of a large X, which no script can tell
                // apart. Such a run is left out, as one among candidates that all share a name
                // is. So is one that populates X times, whose later choices are among tokens and
                // the copies it has just made of them.
                if alike_again {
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
        if !self.may_lack_scenarios() {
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
            let list = self.discover(def, place, &start, &[], &[]);
            for (label, stimuli) in list {
                let label = format!("{label} {} with what it needs", place.words());
                self.opening(place, &start, &[], &label, &stimuli, &mut seen);
            }
            self.base = None;
            if let Some(bare) = without_targets(def, place, &start) {
                self.push_unavailable(place, &start, &bare);
            }
        }
        self.generated.failures.truncate(failures);
    }
    /// Play a card that counts permanents with its own name beside copies of itself.
    /// A tapped source alone does not show what happens with a second copy.
    pub(super) fn named_copies(&mut self) {
        let name = self.def.name;
        let beside_a_copy = self.plan.is_none()
            && self.generated.scenarios.iter().any(|scenario| {
                let players = &scenario.setup.players;
                players.iter().any(|player| {
                    let board = player.permanents;
                    board.iter().any(|p| p.card == name && p.tapped)
                        && (players[0].hand.contains(&name)
                            || board.iter().any(|p| p.card == name && !p.tapped))
                })
            });
        if !beside_a_copy {
            for opening in recipe::named_copies(self.def) {
                self.play_recipe(&opening);
            }
        }
    }

    /// Play the openings added after every other one, so the numbers of the scenarios before
    /// them stay the same.
    pub(super) fn last_openings(&mut self) {
        for opening in witness::expiry::openings(self.def)
            .into_iter()
            .chain(witness::standing::openings(self.def))
            .chain(witness::crews::openings(self.def))
        {
            self.play_recipe(&opening);
        }
    }

    /// Play the openings that show each part of a cost and what the mana of a card's tokens and
    /// of its counted or chosen abilities pays for. As in `target_positions`, a run that the
    /// added objects make unplayable says nothing about the card.
    pub(super) fn cost_openings(&mut self) {
        let failures = self.generated.failures.len();
        for opening in recipe::whole_cost_openings(self.def)
            .into_iter()
            .chain(recipe::last_mana_openings(self.cards, self.def))
            .chain(recipe::counted_counter_openings(self.def))
        {
            self.play_recipe(&opening);
        }
        self.token_mana();
        let number = self.generated.scenarios.len() + 1;
        (self.generated.scenarios).extend(recipe::commander_mana(self.def, number));
        self.generated.failures.truncate(failures);
    }

    /// Play the openings that tell a recipient or an amount apart ([`witness::apart_openings`]).
    /// As in `target_positions`, a run that the added objects make unplayable says nothing
    /// about the card.
    pub(super) fn apart_openings(&mut self) {
        let failures = self.generated.failures.len();
        for opening in witness::apart_openings(self.def) {
            self.play_recipe(&opening);
        }
        self.generated.failures.truncate(failures);
    }

    /// Play the openings that tell a trigger, a copy of a spell or an alternative cost from its
    /// nearest neighbour. They come after every other one, so no scenario's number changes.
    pub(super) fn variant_openings(&mut self) {
        for opening in witness::variant_openings(self.def)
            .into_iter()
            .chain(witness::copy_openings(self.def))
            .chain(recipe::exact_alternative_openings(self.def))
        {
            self.play_recipe(&opening);
        }
    }

    /// Play the openings for static abilities and combat bans ([`witness::standing`]) after all
    /// others. As in `target_positions`, a run that the added objects make unplayable says
    /// nothing about the card.
    pub(super) fn standing_openings(&mut self) {
        let failures = self.generated.failures.len();
        for opening in witness::standing::last_openings(self.def) {
            self.play_recipe(&opening);
        }
        self.generated.failures.truncate(failures);
    }
}

/// Whether `def` does an instruction again and again, a counted number of times.
fn repeats_a_number_of_times(def: &CardDef) -> bool {
    (def.faces.iter())
        .flat_map(|face| face.abilities.iter())
        .any(|ability| {
            matches!(ability.body(), Behavior::Data(effect) if effect.any(&|part| {
                matches!(part, Effect::Repeat { stop: Stop::Times(_), .. })
            }))
        })
}

/// Whether an ability of `def` takes any number of targets, or X of them.
fn takes_a_variable_number(def: &CardDef) -> bool {
    (def.faces.iter())
        .flat_map(|face| face.abilities.iter())
        .any(|ability| {
            (ability.targets().iter())
                .any(|spec| spec.count == u8::MAX || spec.exactly_x || spec.up_to_amount.is_some())
        })
}
