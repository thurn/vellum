// Generated from the card store by `just card header`: notes go below the end marker.
//! Valley Questcaller {1}{W}
//! Creature — Rabbit Warrior, 2/3
//!
//! Whenever one or more other Rabbits, Bats, Birds, and/or Mice you control enter, scry 1.
//! Other Rabbits, Bats, Birds, and Mice you control get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ValleyQuestcaller
    .abilities(&[
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Enters,
                Subject::Another(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Rabbit),
                        Filter::Subtype(Subtype::Bat),
                        Filter::Subtype(Subtype::Bird),
                        Filter::Subtype(Subtype::Mouse),
                    ]),
                    yours(),
                ])),
            )
            .batched(),
        )
        .effect(&scry(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Rabbit),
                    Filter::Subtype(Subtype::Bat),
                    Filter::Subtype(Subtype::Bird),
                    Filter::Subtype(Subtype::Mouse),
                ]),
                yours(),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
