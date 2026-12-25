// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashenmoor Liege {1}{B/R}{B/R}{B/R}
//! Creature — Elemental Knight, 4/1
//!
//! Other black creatures you control get +1/+1.
//! Other red creatures you control get +1/+1.
//! Whenever this creature becomes the target of a spell or ability an opponent controls, that
//! player loses 4 life.
// End of the generated card header.
// Provisional (unread 7b5ed1008b29, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshenmoorLiege
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLACK),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::RED),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::This,
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&lose_life(that_player(), 4)),
    ])
    .card();
