//! Wording for the mana symbols of a color in the mana costs of objects
//! ([`Amount::ManaSymbols`]), and for the instructions that reveal cards to count them.

use super::Ctx;
use super::words::{colors_in_pair_order, list};
use crate::effect::{Amount, Effect, LibraryPosition, Objects, PickLimit, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::Subject;

impl Ctx {
    /// "The number of red mana symbols in the mana costs of permanents you control", "the number
    /// of red mana symbols in the sacrificed creature's mana cost".
    pub(super) fn mana_symbols(&mut self, objects: Objects, colors: crate::Colors) -> String {
        let colors = list(&colors_in_pair_order(colors), "or");
        let costs = self.mana_costs(objects);
        format!("the number of {colors} mana symbols in {costs}")
    }

    /// "The amount of generic mana in that spell's mana cost".
    pub(super) fn generic_mana(&mut self, objects: Objects) -> String {
        format!("the amount of generic mana in {}", self.mana_costs(objects))
    }

    /// One of those symbols, after "for each": "white mana symbol in its mana cost".
    pub(super) fn one_mana_symbol(&mut self, objects: Objects, colors: crate::Colors) -> String {
        let colors = list(&colors_in_pair_order(colors), "or");
        format!("{colors} mana symbol in {}", self.mana_costs(objects))
    }

    /// Whether the ability triggers on a spell "with one or more [color] mana symbols in its mana
    /// cost", whose symbols of `colors` are then "that many".
    pub(super) fn triggered_on_symbols_of(&self, colors: crate::Colors) -> bool {
        let words = &self.words;
        let says = |filter: &Filter| match filter {
            Filter::ManaCostHasColor(set) => set.read(words) == colors,
            _ => false,
        };
        self.trigger.is_some_and(|trigger| match &trigger.subject {
            Subject::A(Filter::All(parts)) => parts.iter().any(says),
            Subject::A(filter) => says(filter),
            _ => false,
        })
    }

    /// The mana costs of a set of objects, or the mana cost of one: "the mana costs of cards in
    /// your graveyard", "those cards' mana costs", "its mana cost".
    fn mana_costs(&mut self, objects: Objects) -> String {
        if matches!(
            objects,
            Objects::All { .. }
                | Objects::InZoneOf { .. }
                | Objects::Other(_)
                | Objects::ExceptThose(_)
                | Objects::DrawnThisTurn(_)
        ) {
            return format!("the mana costs of {}", self.counted_objects(objects));
        }
        if matches!(objects, Objects::RevealedBy(_)) {
            return "the mana costs of the revealed cards".to_owned();
        }
        if objects == Objects::Those && self.plural {
            return "those cards' mana costs".to_owned();
        }
        format!("{} mana cost", self.objects_possessive(objects))
    }

    /// The clauses of a sequence that reveals cards and then acts once for each mana symbol of a
    /// color in their mana costs, or `None` for any other sequence. "Reveal any number of cards in
    /// your hand. You gain 2 life for each green mana symbol in those cards' mana costs." "Reveal
    /// the top ten cards of your library. For each blue mana symbol in the mana costs of the
    /// revealed cards, target opponent mills a card. Then put the cards you revealed this way on
    /// the bottom of your library in any order."
    pub(super) fn revealed_for_their_symbols(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        match effects {
            [
                Effect::ChooseCards {
                    player: Players::You,
                    among:
                        Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: Players::You,
                            filter: Filter::Any,
                        },
                    count: Amount::Fixed(u8::MAX),
                    limit: PickLimit::UpTo,
                    ..
                },
                Effect::Reveal(Objects::Those),
                gain @ Effect::GainLife {
                    amount:
                        Amount::Times(
                            _,
                            Amount::ManaSymbols {
                                objects: Objects::Those,
                                ..
                            },
                        ),
                    ..
                },
            ] => {
                self.plural = true;
                let mut clauses = vec!["reveal any number of cards in your hand".to_owned()];
                clauses.extend(self.effect(gain));
                Some(clauses)
            }
            [
                reveal @ Effect::Reveal(Objects::LibraryTop {
                    players: Players::You,
                    ..
                }),
                Effect::Mill {
                    player,
                    count:
                        Amount::ManaSymbols {
                            objects: objects @ Objects::RevealedBy(Players::You),
                            colors,
                        },
                },
                Effect::PutIntoLibrary {
                    objects: Objects::RevealedBy(Players::You),
                    position: LibraryPosition::BottomAnyOrder,
                },
            ] => {
                let mut clauses = self.effect(reveal);
                let each = self.one_mana_symbol(*objects, *colors);
                let mills = self.clause(*player, ("mill", "mills"), |_| "a card".to_owned());
                clauses.push(format!("for each {each}, {mills}"));
                clauses.push(
                    "then put the cards you revealed this way on the bottom of your library in any \
                     order"
                        .to_owned(),
                );
                Some(clauses)
            }
            _ => None,
        }
    }
}
