// Generated from the card store by `just card header`: notes go below the end marker.
//! Diregraf Captain {1}{U}{B}
//! Creature — Zombie Soldier, 2/2
//!
//! Deathtouch
//! Other Zombie creatures you control get +1/+1.
//! Whenever another Zombie you control dies, target opponent loses 1 life.
// End of the generated card header.
// Provisional (unread 99b5bf4e042b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DiregrafCaptain
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::opponent())
            .effect(&lose_life(target_player(), 1)),
    ])
    .card();
