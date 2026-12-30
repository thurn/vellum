//! Passages that several instructions say as one sentence: the cards one instruction drew,
//! the linked cards returned and the rest put away, and an Equipment put onto the battlefield.

use super::Ctx;
use super::words::number;
use crate::effect::{Amount, Effect, LibraryPosition, Objects, Players};
use crate::phrases::creature_you_control;
use crate::{Filter, Purpose, Subtype};

impl Ctx {
    /// "Each opponent draws a card. You draw a card for each card drawn this way."
    pub(super) fn draws_as_many(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            others @ Effect::Draw {
                player: Players::EachOpponent,
                ..
            },
            Effect::Draw {
                player: Players::You,
                count: Amount::ThatMany,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(others);
        clauses.push("you draw a card for each card drawn this way".to_owned());
        Some(clauses)
    }

    /// "Return two cards exiled with this Saga to the battlefield under their owners' control and
    /// put the rest on the bottom of their owners' libraries."
    pub(super) fn returns_linked_then_bottoms(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::ChooseCards {
                player: Players::You,
                among: Objects::ExiledWithThis,
                count: Amount::Fixed(count),
                ..
            },
            Effect::PutIntoLibrary {
                objects: Objects::ExceptThose(&Objects::ExiledWithThis),
                position: LibraryPosition::Bottom,
            },
            Effect::ReturnToBattlefield(Objects::ExiledWithThis),
        ] = effects
        else {
            return None;
        };
        (count > 1).then(|| {
            vec![format!(
                "return {} cards exiled with {} to the battlefield under their owners' control and \
             put the rest on the bottom of their owners' libraries",
                number(count),
                self.this
            )]
        })
    }

    /// "If an Equipment is put onto the battlefield this way, you may attach it to a creature you
    /// control."
    pub(super) fn attaches_equipment_put(objects: Objects, effect: &Effect) -> Option<String> {
        let Objects::Matching(&Objects::Those, moved) = objects else {
            return None;
        };
        if moved != Filter::Subtype(Subtype::Equipment) {
            return None;
        }
        let &Effect::Sequence(
            [
                Effect::Choose {
                    player: Players::You,
                    among: Objects::All { filter, .. },
                    prompt,
                    optional: true,
                    ..
                },
                Effect::Attach {
                    objects: Objects::Each,
                    to: Objects::Those,
                },
            ],
        ) = effect
        else {
            return None;
        };
        (prompt.purpose == Purpose::AttachTo && *filter == creature_you_control()).then(|| {
            "if an Equipment is put onto the battlefield this way, you may attach it to a \
             creature you control"
                .to_owned()
        })
    }
}
