// Generated from the card store by `just card header`: notes go below the end marker.
//! Secret Plans {G}{U}
//! Enchantment
//!
//! Face-down creatures you control get +0/+1.
//! Whenever a permanent you control is turned face up, draw a card.
// End of the generated card header.
// Provisional (unread 193b72a83df9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecretPlans
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::FaceDown,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::TurnedFaceUp,
                    vellum_card::Subject::A(Filter::Whose(&Players::You)),
                )
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
